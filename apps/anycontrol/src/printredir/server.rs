//! Controller-side IPP-over-HTTP server for the virtual printer queue.
//! Accepts the Windows IPP Class Driver's POSTs, answers attribute queries,
//! accepts Print-Job documents and hands the raw document bytes to a
//! callback (the AnyControl channel forwards them to the host, which
//! RAW-spools them into the real printer).

use super::http::{self, BodyKind};
use super::ipp::{self, IppMessage};
use anyhow::Result;
use bytes::{Bytes, BytesMut};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// (document bytes, is_final): the controller frames the bytes and, on the
/// final call, an end marker so the host knows the document is complete.
type DocCallback = Arc<dyn Fn(Bytes, bool) + Send + Sync>;

pub struct IppServer {
    printer_name: String,
    on_document: DocCallback,
}

impl IppServer {
    pub fn new(printer_name: &str, on_document: DocCallback) -> Self {
        Self { printer_name: printer_name.to_string(), on_document }
    }

    pub async fn run(self, port: u16) -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", port)).await?;
        crate::log!("printredir: ipp server listening on 127.0.0.1:{port}");
        loop {
            let (stream, _) = listener.accept().await?;
            let me = IppServer {
                printer_name: self.printer_name.clone(),
                on_document: self.on_document.clone(),
            };
            tokio::spawn(async move {
                if let Err(e) = me.serve(stream).await {
                    crate::log!("printredir: connection error: {e}");
                }
            });
        }
    }

    async fn serve(self, mut stream: TcpStream) -> Result<()> {
        let mut buf = BytesMut::new();
        let mut tmp = vec![0u8; 64 * 1024];
        // 1. Request head.
        let req = loop {
            let n = stream.read(&mut tmp).await?;
            if n == 0 {
                anyhow::bail!("client closed before head");
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(req) = http::parse_head(&mut buf)? {
                break req;
            }
        };
        if req.method != "POST" {
            stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n").await?;
            return Ok(());
        }
        // 2. First body bytes: may hold the whole IPP message (+ document tail).
        let chunked = matches!(req.body, BodyKind::Chunked);
        let mut pending = match req.body {
            BodyKind::Complete(b) => {
                let mut p = BytesMut::new();
                p.extend_from_slice(&b);
                p
            }
            BodyKind::Chunked => BytesMut::new(),
        };
        let mut msg: Option<IppMessage> = None;
        while msg.is_none() {
            if let Some(m) = ipp::decode(&mut pending)? {
                msg = Some(m);
                break;
            }
            if chunked {
                match http::next_chunk(&mut pending)? {
                    Some(Some(payload)) => pending.extend_from_slice(&payload),
                    Some(None) => break,
                    None => {
                        let n = stream.read(&mut tmp).await?;
                        if n == 0 {
                            break;
                        }
                        pending.extend_from_slice(&tmp[..n]);
                    }
                }
            } else {
                break;
            }
        }
        let msg = match msg {
            Some(m) => m,
            None => {
                stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n").await?;
                return Ok(());
            }
        };
        // 3. Respond before draining the document (driver waits for the reply).
        let resp_body = match msg.operation {
            ipp::OP_GET_PRINTER_ATTRS => ipp::printer_attrs_response(&msg, &self.printer_name),
            ipp::OP_PRINT_JOB | ipp::OP_VALIDATE_JOB => ipp::encode_ok(
                msg.operation,
                msg.request_id,
                &[
                    ipp::keyword_attr("attributes-charset", "utf-8"),
                    ipp::keyword_attr("attributes-natural-language", "en"),
                    ipp::int_attr("job-id", 1),
                    ipp::keyword_attr("job-state", "pending"),
                    ipp::keyword_attr("job-state-reasons", "none"),
                ],
            ),
            _ => ipp::encode_ok(msg.operation, msg.request_id, &[]),
        };
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/ipp\r\nContent-Length: {}\r\n\r\n",
            resp_body.len()
        );
        stream.write_all(head.as_bytes()).await?;
        stream.write_all(&resp_body).await?;
        // 4. Drain the document and forward.
        let mut doc = BytesMut::new();
        // Leftover after the IPP message in a Complete body.
        doc.extend_from_slice(&pending);
        pending.clear();
        if chunked {
            loop {
                match http::next_chunk(&mut pending)? {
                    Some(Some(payload)) => doc.extend_from_slice(&payload),
                    Some(None) => break,
                    None => {
                        let n = stream.read(&mut tmp).await?;
                        if n == 0 {
                            break;
                        }
                        pending.extend_from_slice(&tmp[..n]);
                    }
                }
            }
        } else {
            loop {
                let n = stream.read(&mut tmp).await?;
                if n == 0 {
                    break;
                }
                doc.extend_from_slice(&tmp[..n]);
            }
        }
        if !doc.is_empty() {
            crate::log!("printredir: document {} bytes", doc.len());
            (self.on_document)(doc.freeze(), true);
        }
        stream.shutdown().await.ok();
        Ok(())
    }
}
