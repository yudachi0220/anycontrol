//! Minimal HTTP/1.1 request reader for the controller-side IPP server.
//! Windows' IPP Class Driver speaks IPP-over-HTTP: `POST /…` with the IPP
//! message plus document bytes in the body (Content-Length or chunked).
//! This module turns a TCP byte stream into (request line, headers, body
//! reader) without pulling in a full HTTP stack.

use anyhow::{Result, bail, ensure};
use bytes::{Buf, Bytes, BytesMut};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BodyKind {
    /// Body already fully buffered (small Content-Length bodies).
    Complete(Bytes),
    /// Chunked transfer: caller must keep pulling chunk payloads.
    Chunked,
}

#[derive(Clone, Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: BodyKind,
}

impl HttpRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Try to parse one HTTP request head from the buffer. Returns None when more
/// bytes are needed. Consumes the head; leaves body bytes in place.
pub fn parse_head(input: &mut BytesMut) -> Result<Option<HttpRequest>> {
    // Find end of head (CRLF CRLF).
    let mut head_end = None;
    let mut i = 0usize;
    while i + 3 < input.len() {
        if &input[i..i + 4] == b"\r\n\r\n" {
            head_end = Some(i + 4);
            break;
        }
        i += 1;
    }
    let head_end = match head_end {
        Some(e) => e,
        None => return Ok(None),
    };
    let head = std::str::from_utf8(&input[..head_end])?;
    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or_else(|| anyhow::anyhow!("empty head"))?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or_else(|| anyhow::anyhow!("bad request line"))?.to_string();
    let path = parts.next().unwrap_or("/").to_string();
    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let body = if let Some(cl) = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("content-length")) {
        let len: usize = cl.1.parse()?;
        if input.len() < head_end + len {
            return Ok(None);
        }
        // split_to 一次取走 head+body，剩余在 input 里为空，无需再 advance。
        let mut taken = input.split_to(head_end + len);
        BodyKind::Complete(taken.split_off(head_end).freeze())
    } else {
        let chunked = headers
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("transfer-encoding") && v.contains("chunked"));
        input.advance(head_end);
        if chunked {
            BodyKind::Chunked
        } else {
            BodyKind::Complete(Bytes::new())
        }
    };
    Ok(Some(HttpRequest { method, path, headers, body }))
}

/// Pull one chunk payload from a chunked body buffer. Returns None when more
/// bytes are needed; Some(None) when the terminal chunk (0-size) was read.
pub fn next_chunk(input: &mut BytesMut) -> Result<Option<Option<Bytes>>> {
    // Read chunk size line.
    let mut size_end = None;
    let mut i = 0usize;
    while i + 1 < input.len() {
        if &input[i..i + 2] == b"\r\n" {
            size_end = Some(i + 2);
            break;
        }
        i += 1;
    }
    let size_end = match size_end {
        Some(e) => e,
        None => return Ok(None),
    };
    let size_line = std::str::from_utf8(&input[..size_end])?;
    let size_txt = size_line.split(';').next().unwrap_or("").trim();
    let size = usize::from_str_radix(size_txt, 16)?;
    if size == 0 {
        input.advance(size_end);
        // Skip trailing CRLF/LF and optional trailer until blank line.
        while input.first().copied() == Some(b'\r') || input.first().copied() == Some(b'\n') {
            input.advance(1);
        }
        return Ok(Some(None));
    }
    if input.len() < size_end + size + 2 {
        return Ok(None);
    }
    let mut payload = input.split_to(size_end + size + 2).split_off(size_end);
    // Drop the trailing CRLF from the payload.
    payload.truncate(payload.len() - 2);
    Ok(Some(Some(payload.freeze())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_content_length_post() {
        let mut buf = BytesMut::from(
            &b"POST /printers/x/HTTP HTTP/1.1\r\nHost: h\r\nContent-Length: 5\r\n\r\nhello"[..],
        );
        let req = parse_head(&mut buf).unwrap().unwrap();
        assert_eq!(req.method, "POST");
        match req.body {
            BodyKind::Complete(b) => assert_eq!(&b[..], b"hello"),
            _ => panic!("expected complete body"),
        }
        assert!(buf.is_empty());
    }

    #[test]
    fn waits_for_complete_head() {
        let mut buf = BytesMut::from(&b"POST /x HTTP/1.1\r\nCont"[..]);
        assert!(parse_head(&mut buf).unwrap().is_none());
    }

    #[test]
    fn dechunks_payloads() {
        let mut buf = BytesMut::from(
            &b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nabcd\r\n3\r\nefg\r\n0\r\n\r\n"[..],
        );
        let req = parse_head(&mut buf).unwrap().unwrap();
        assert_eq!(req.body, BodyKind::Chunked);
        assert_eq!(next_chunk(&mut buf).unwrap(), Some(Some(Bytes::from_static(b"abcd"))));
        assert_eq!(next_chunk(&mut buf).unwrap(), Some(Some(Bytes::from_static(b"efg"))));
        assert_eq!(next_chunk(&mut buf).unwrap(), Some(None));
        assert!(buf.is_empty());
    }

    #[test]
    fn waits_for_chunk_bytes() {
        let mut buf = BytesMut::from(&b"4\r\nab"[..]);
        assert!(next_chunk(&mut buf).unwrap().is_none());
    }
}