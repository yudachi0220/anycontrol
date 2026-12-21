//! B1 print redirection: minimal IPP codec + host/controller primitives.
//!
//! Controller side exposes a virtual printer queue (built-in "Microsoft IPP
//! Class Driver" on a Standard TCP/IP port to 127.0.0.1); this module's IPP
//! server accepts the driver's Print-Job stream and forwards the document
//! bytes over a dedicated ALPN connection to the host, which spools them
//! RAW into the real printer (USB or network alike).

use anyhow::{Result, anyhow, bail, ensure};
use bytes::{Buf, BufMut, Bytes, BytesMut};

pub const PRINTREDIR_ALPN: &[u8] = b"rc/printredir/1";

// IPP operation ids (RFC 8010 / IPP Everywhere subset).
pub const OP_PRINT_JOB: u16 = 0x0002;
pub const OP_VALIDATE_JOB: u16 = 0x0004;
pub const OP_GET_PRINTER_ATTRS: u16 = 0x000B;
pub const OP_GET_JOB_ATTRS: u16 = 0x0009;

// Delimiter / value tags used by the minimal implementation.
pub const TAG_BEGIN_OPERATION: u8 = 0x00;
pub const TAG_BEGIN_JOB: u8 = 0x01;
pub const TAG_BEGIN_PRINTER: u8 = 0x02;
pub const TAG_END_OF_ATTRIBUTES: u8 = 0x03;
pub const TAG_END_OF_TRANSACTION: u8 = 0x04;
pub const TAG_INTEGER: u8 = 0x21;
pub const TAG_BOOLEAN: u8 = 0x22;
pub const TAG_ENUM: u8 = 0x23;
pub const TAG_OCTET_STRING: u8 = 0x41;
pub const TAG_NAME_WITHOUT_LANGUAGE: u8 = 0x44;
pub const TAG_TEXT_WITHOUT_LANGUAGE: u8 = 0x49;
pub const TAG_KEYWORD: u8 = 0x50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IppAttr {
    pub tag: u8,
    pub name: String,
    pub value: Bytes,
}

#[derive(Clone, Debug)]
pub struct IppMessage {
    pub operation: u16,
    pub request_id: u32,
    pub attrs: Vec<IppAttr>,
}

impl IppMessage {
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.attrs
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_ref())
    }
}

/// Decode one IPP message from a buffer. Returns None when more bytes are needed.
pub fn decode(input: &mut BytesMut) -> Result<Option<IppMessage>> {
    if input.remaining() < 8 {
        return Ok(None);
    }
    let mut p = input.clone();
    let total = input.remaining();
    let version_major = p.get_u8();
    let version_minor = p.get_u8();
    ensure!(version_major == 1 || version_major == 2, "bad IPP version {version_major}.{version_minor}");
    let operation = p.get_u16();
    let request_id = p.get_u32();
    let mut attrs = Vec::new();
    loop {
        if p.remaining() < 1 {
            return Ok(None);
        }
        let tag = p.get_u8();
        match tag {
            TAG_END_OF_ATTRIBUTES | TAG_END_OF_TRANSACTION => {
                input.advance(total - p.remaining());
                // 吞掉紧随的 end-of-transaction（若有），流式解析不留残字节。
                if input.remaining() > 0 && input[0] == TAG_END_OF_TRANSACTION {
                    input.advance(1);
                }
                return Ok(Some(IppMessage { operation, request_id, attrs }));
            }
            TAG_BEGIN_OPERATION | TAG_BEGIN_JOB | TAG_BEGIN_PRINTER | 0x01 => {
                // group start; no payload
            }
            0x0a..=0x0f => {
                // reserved / value-tag ranges that start a value: handled below
            }
            _ => {}
        }
        if tag == TAG_BEGIN_OPERATION || tag == TAG_BEGIN_JOB || tag == TAG_BEGIN_PRINTER {
            continue;
        }
        // A value tag: name-len + name + value-len + value.
        if p.remaining() < 4 {
            return Ok(None);
        }
        let name_len = p.get_u16() as usize;
        if name_len > 1024 || p.remaining() < name_len {
            bail!("bad IPP attribute name length {name_len}");
        }
        let name = String::from_utf8(p.split_to(name_len).to_vec())?;
        if p.remaining() < 2 {
            return Ok(None);
        }
        let value_len = p.get_u16() as usize;
        if value_len > 16 * 1024 * 1024 || p.remaining() < value_len {
            bail!("bad IPP attribute value length {value_len}");
        }
        let value = p.split_to(value_len).freeze();
        attrs.push(IppAttr { tag, name, value });
    }
}

/// Encode a minimal status-ok response message (no attribute groups beyond end).
pub fn encode_ok(operation: u16, request_id: u32, attrs: &[IppAttr]) -> Bytes {
    let mut out = BytesMut::new();
    out.put_u8(2);
    out.put_u8(0);
    out.put_u16(operation);
    out.put_u32(request_id);
    out.put_u8(TAG_BEGIN_OPERATION);
    for a in attrs {
        put_attr(&mut out, a);
    }
    out.put_u8(TAG_END_OF_ATTRIBUTES);
    out.put_u8(TAG_END_OF_TRANSACTION);
    out.freeze()
}

fn put_attr(out: &mut BytesMut, a: &IppAttr) {
    out.put_u8(a.tag);
    out.put_u16(a.name.len() as u16);
    out.put_slice(a.name.as_bytes());
    out.put_u16(a.value.len() as u16);
    out.put_slice(&a.value);
}

pub fn int_attr(name: &str, value: i32) -> IppAttr {
    IppAttr { tag: TAG_INTEGER, name: name.into(), value: value.to_be_bytes().to_vec().into() }
}

pub fn keyword_attr(name: &str, value: &str) -> IppAttr {
    IppAttr { tag: TAG_KEYWORD, name: name.into(), value: Bytes::from(value.to_owned()) }
}

pub fn name_attr(name: &str, value: &str) -> IppAttr {
    IppAttr { tag: TAG_NAME_WITHOUT_LANGUAGE, name: name.into(), value: Bytes::from(value.to_owned()) }
}

/// Response for Get-Printer-Attributes: just enough for Windows to treat the
/// virtual queue as a ready printer.
pub fn printer_attrs_response(request: &IppMessage, printer_name: &str) -> Bytes {
    let attrs = vec![
        keyword_attr("attributes-charset", "utf-8"),
        keyword_attr("attributes-natural-language", "en"),
        name_attr("printer-name", printer_name),
        keyword_attr("printer-state", "idle"),
        keyword_attr("printer-state-reasons", "none"),
        int_attr("printer-up-time", 60),
        int_attr("charset-configured", 0x2100),
        int_attr("compression-supported", 0),
        int_attr("copies-supported", 1),
        int_attr("media-ready", 0),
        int_attr("multiple-operation-time-out", 0),
        int_attr("number-of-intervening-jobs", 0),
        int_attr("op-support", 0),
    ];
    encode_ok(OP_GET_PRINTER_ATTRS, request.request_id, &attrs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_print_job_header_and_attrs() {
        let mut buf = BytesMut::new();
        buf.put_u8(2);
        buf.put_u8(0);
        buf.put_u16(OP_PRINT_JOB);
        buf.put_u32(7);
        buf.put_u8(TAG_BEGIN_OPERATION);
        put_attr(&mut buf, &name_attr("printer-uri", "ipp://127.0.0.1:9100/"));
        buf.put_u8(TAG_END_OF_ATTRIBUTES);
        buf.put_u8(TAG_END_OF_TRANSACTION);
        let msg = decode(&mut buf).unwrap().unwrap();
        assert_eq!(msg.operation, OP_PRINT_JOB);
        assert_eq!(msg.request_id, 7);
        assert_eq!(msg.get("printer-uri").unwrap(), b"ipp://127.0.0.1:9100/");
        assert!(buf.is_empty());
    }

    #[test]
    fn waits_for_complete_buffer() {
        let mut buf = BytesMut::new();
        buf.put_u8(2);
        buf.put_u8(0);
        assert!(decode(&mut buf).unwrap().is_none());
    }

    #[test]
    fn ok_response_round_trips() {
        let resp = printer_attrs_response(
            &IppMessage { operation: OP_GET_PRINTER_ATTRS, request_id: 3, attrs: vec![] },
            "AnyControlRemote",
        );
        let mut buf = BytesMut::from(&resp[..]);
        let msg = decode(&mut buf).unwrap().unwrap();
        assert_eq!(msg.operation, OP_GET_PRINTER_ATTRS);
        assert_eq!(msg.get("printer-name").unwrap(), b"AnyControlRemote");
        assert_eq!(msg.get("printer-state").unwrap(), b"idle");
    }
}