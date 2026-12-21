//! Print-redirection channel: framed messages over a dedicated ALPN stream
//! (`rc/printredir/1`). Controller dials on mount and ships document bytes as
//! they stream in from the local IPP server; host RAW-spools them into the
//! real printer when the stream ends. Direct or relay — whatever the
//! underlying AnyControl connection negotiated.

use super::ipp::PRINTREDIR_ALPN;
use anyhow::{Result, bail, ensure};
use bytes::{BufMut, Bytes, BytesMut};
use iroh::{EndpointId, endpoint::Connection};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use std::sync::Arc;

pub const ALPN: &[u8] = PRINTREDIR_ALPN;
/// Local port of the virtual queue's IPP server (fixed v1).
pub const PORT: u16 = 3100;

const CTRL: u8 = 0;
const DATA: u8 = 1;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Ctrl {
    pub cmd: String,
    #[serde(default)]
    pub printer: Option<String>,
    #[serde(default)]
    pub printers: Vec<String>,
}

#[derive(Debug)]
pub enum Frame {
    Ctrl(Ctrl),
    Data(Bytes),
}

pub async fn write_frame<W: AsyncWrite + Unpin>(w: &mut W, kind: u8, payload: &[u8]) -> Result<()> {
    let mut buf = BytesMut::with_capacity(payload.len() + 5);
    buf.put_u8(kind);
    buf.put_u32(payload.len() as u32);
    buf.put_slice(payload);
    w.write_all(&buf).await?;
    Ok(())
}

pub async fn write_ctrl<W: AsyncWrite + Unpin>(w: &mut W, cmd: &str, printer: Option<&str>) -> Result<()> {
    let json = serde_json::json!({ "cmd": cmd, "printer": printer });
    write_frame(w, CTRL, json.to_string().as_bytes()).await
}

/// Read one framed message; None on clean EOF.
pub async fn read_frame<R: AsyncReadExt + Unpin>(r: &mut R) -> Result<Option<Frame>> {
    let mut head = [0u8; 5];
    let mut filled = 0;
    while filled < 5 {
        match r.read(&mut head[filled..]).await {
            Ok(0) => return Ok(None),
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        }
    }
    let len = u32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize;
    ensure!(len <= 64 * 1024 * 1024, "printredir frame too large");
    let mut body = vec![0u8; len];
    let mut filled = 0;
    while filled < len {
        match r.read(&mut body[filled..]).await {
            Ok(0) => bail!("printredir frame truncated"),
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(Some(match head[0] {
        CTRL => Frame::Ctrl(serde_json::from_slice(&body)?),
        DATA => Frame::Data(Bytes::from(body)),
        _ => bail!("unknown printredir frame kind {}", head[0]),
    }))
}

/// Host side: accept the stream, learn the target printer from the mount
/// control message, buffer document bytes, RAW-spool on stream end.
#[cfg(windows)]
pub async fn serve_host(conn: Connection) {
    crate::log!(
        "printredir host: conn from {} alpn={:?}",
        conn.remote_id(),
        String::from_utf8_lossy(conn.alpn())
    );
    let (mut send, mut recv) = match tokio::time::timeout(std::time::Duration::from_secs(10), conn.accept_bi()).await {
        Ok(Ok(pair)) => pair,
        Ok(Err(e)) => {
            crate::log!("printredir host: accept failed: {e}");
            return;
        }
        Err(_) => {
            crate::log!("printredir host: accept timed out");
            return;
        }
    };
    // 先把本机打印机列表推给控制端（UI 选择用），再等 mount。
    let list = super::spool::list_printers().unwrap_or_default();
    let json = serde_json::json!({ "cmd": "printers", "printers": list });
    if write_frame(&mut send, CTRL, json.to_string().as_bytes()).await.is_err() {
        return;
    }
    let printer = match recv_read_mount(&mut recv).await {
        Ok(p) => p,
        Err(e) => {
            crate::log!("printredir host: mount read failed: {e}");
            return;
        }
    };
    let tmp = std::env::temp_dir().join(format!(
        "anycontrol-print-{}-{}.bin",
        std::process::id(),
        chrono_stub_ms()
    ));
    let mut total: u64 = 0;
    loop {
        match read_frame(&mut recv).await {
            Ok(Some(Frame::Data(b))) => {
                total += b.len() as u64;
                let res = async {
                    use tokio::io::AsyncWriteExt;
                    let mut f = tokio::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&tmp)
                        .await?;
                    f.write_all(&b).await
                }
                .await;
                if let Err(e) = res {
                    crate::log!("printredir host: temp write failed: {e}");
                    break;
                }
            }
            Ok(Some(Frame::Ctrl(c))) if c.cmd == "end" => break,
            Ok(None) => break,
            Ok(Some(_)) => {}
            Err(e) => {
                crate::log!("printredir host: frame error: {e}");
                break;
            }
        }
    }
    let result = if total > 0 {
        super::spool::spool_raw_file(&printer, tmp.to_str().unwrap_or_default())
    } else {
        Ok(())
    };
    let _ = std::fs::remove_file(&tmp);
    let msg = match &result {
        Ok(()) => format!("done {total}"),
        Err(e) => format!("failed: {e}"),
    };
    let _ = write_ctrl(&mut send, &msg, Some(&printer)).await;
    let _ = send.shutdown().await;
    crate::log!("printredir host: {printer} <- {total} bytes: {msg}");
}

async fn recv_read_mount<R: AsyncReadExt + Unpin>(r: &mut R) -> Result<String> {
    match read_frame(r).await? {
        Some(Frame::Ctrl(c)) if c.cmd == "mount" => Ok(c.printer.unwrap_or_default()),
        other => bail!("expected mount ctrl, got {other:?}"),
    }
}

fn chrono_stub_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Controller side: an active mount.
pub struct Mount {
    pub peer: EndpointId,
    pub host_printer: String,
    pub printers: Vec<String>,
    pub port: u16,
    notify: Arc<tokio::sync::Notify>,
    writer: tokio::task::JoinHandle<()>,
    server: tokio::task::JoinHandle<()>,
}

static MOUNT: std::sync::Mutex<Option<Mount>> = std::sync::Mutex::new(None);

/// Latest printer-list fetch result, published to the lobby snap.
static LIST: std::sync::Mutex<(Vec<String>, String)> =
    std::sync::Mutex::new((Vec::new(), String::new()));

pub fn set_list(list: Vec<String>, err: String) {
    if let Ok(mut g) = LIST.lock() {
        *g = (list, err);
    }
}

pub fn list_state() -> (Vec<String>, String) {
    LIST.lock().map(|g| g.clone()).unwrap_or_default()
}

/// Currently mounted remote printer info, if any.
pub fn mounted() -> Option<(String, Vec<String>, u16)> {
    MOUNT
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref().map(|m| (m.host_printer.clone(), m.printers.clone(), m.port))
        })
}

/// Read the peer's printer list over an already-dialed connection.
#[cfg(windows)]
pub async fn list_on_conn(conn: Connection) -> Result<Vec<String>> {
    let (_send, mut recv) = conn.open_bi().await?;
    loop {
        match read_frame(&mut recv).await? {
            Some(Frame::Ctrl(c)) if c.cmd == "printers" => return Ok(c.printers),
            Some(Frame::Ctrl(_)) => continue,
            Some(Frame::Data(_)) => continue,
            None => bail!("peer closed before printer list"),
        }
    }
}

/// Dial the peer, take its printer list, send mount, start the local IPP
/// server; document bytes ride the stream to the host.
/// Mount over an already-dialed connection (node module dials).
pub async fn mount_stream(
    conn: Connection,
    peer: EndpointId,
    host_printer: String,
    port: u16,
) -> Result<Vec<String>> {
    unmount();
    crate::log!("printredir ctrl: dial ok, opening bi stream");
    let (mut send, mut recv) = conn.open_bi().await?;
    crate::log!("printredir ctrl: bi stream open");
    let printers = loop {
        match read_frame(&mut recv).await? {
            Some(Frame::Ctrl(c)) if c.cmd == "printers" => break c.printers,
            Some(Frame::Ctrl(_)) => continue,
            Some(Frame::Data(_)) => continue,
            None => bail!("peer closed before printer list"),
        }
    };
    write_ctrl(&mut send, "mount", Some(&host_printer)).await?;

    enum OutMsg {
        Data(Vec<u8>),
        End,
    }
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<OutMsg>();
    let notify = Arc::new(tokio::sync::Notify::new());
    let on_doc: Arc<dyn Fn(Bytes, bool) + Send + Sync> = {
        let tx = tx.clone();
        Arc::new(move |b, end| {
            let _ = tx.send(OutMsg::Data(b.to_vec()));
            if end {
                let _ = tx.send(OutMsg::End);
            }
        })
    };
    let server = super::server::IppServer::new(&format!("AnyControl {host_printer}"), on_doc);
    let server_task = tokio::spawn(async move {
        if let Err(e) = server.run(port).await {
            crate::log!("printredir: ipp server exited: {e}");
        }
    });
    let writer_task = {
        let notify = notify.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    maybe = rx.recv() => match maybe {
                        Some(OutMsg::Data(b)) => {
                            if write_frame(&mut send, DATA, &b).await.is_err() { break; }
                        }
                        Some(OutMsg::End) => {
                            if write_ctrl(&mut send, "end", None).await.is_err() { break; }
                        }
                        None => break,
                    },
                    _ = notify.notified() => break,
                }
            }
            let _ = send.shutdown().await;
        })
    };
    *MOUNT.lock().unwrap() = Some(Mount {
        peer,
        host_printer: host_printer.clone(),
        printers: printers.clone(),
        port,
        notify,
        writer: writer_task,
        server: server_task,
    });
    crate::log!("printredir: mounted {host_printer} on port {port}");
    Ok(printers)
}

/// Stop the local IPP server and close the channel (queue removal is separate).
pub fn unmount() {
    let old = MOUNT.lock().ok().and_then(|mut g| g.take());
    if let Some(m) = old {
        m.notify.notify_one();
        m.server.abort();
        m.writer.abort();
        crate::log!("printredir: unmounted {}", m.host_printer);
    }
}

/// Ops/test hook: watch `<data dir>\printredir-auto.txt` for "peerHex,printer";
/// on change, install the queue (if needed) and mount. Bypasses lobby IPC so
/// mounts can be triggered headlessly.
pub async fn watch_auto_mount(sh: Arc<crate::node::Shared>) {
    let mut last = String::new();
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        let path = crate::service::data_dir().join("printredir-auto.txt");
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        let content = content.trim().to_string();
        if content.is_empty() || content == last {
            continue;
        }
        last = content.clone();
        let (peer, printer) = match content.split_once(',') {
            Some((a, b)) => (a.trim().to_string(), b.trim().to_string()),
            None => {
                crate::log!("printredir auto: bad flag file content");
                continue;
            }
        };
        let peer_id: EndpointId = match peer.parse() {
            Ok(p) => p,
            Err(e) => {
                crate::log!("printredir auto: bad peer id: {e}");
                continue;
            }
        };
        let queue = format!("AnyControl {printer}");
        let q = queue.clone();
        let created = match tokio::task::spawn_blocking(move || {
            crate::printredir::queue::create_remote_queue(&q, PORT)
        })
        .await
        {
            Ok(inner) => inner,
            Err(e) => Err(anyhow::anyhow!("join: {e}")),
        };
        if let Err(e) = created {
            crate::log!("printredir auto: queue create failed: {e}");
            continue;
        }
        match crate::node::mount_remote_printer(&sh, peer_id, printer.clone(), PORT).await {
            Ok(_) => crate::log!("printredir auto: mounted {printer}"),
            Err(e) => crate::log!("printredir auto: mount failed: {e:#}"),
        }
    }
}
