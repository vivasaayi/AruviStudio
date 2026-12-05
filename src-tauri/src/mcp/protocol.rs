use serde_json::Value;
use std::io::{self, BufRead, Read, Write};

// Keep stdio inputs bounded, including headers and peers that never send a newline.
const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 8 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framing {
    Line,
    ContentLength,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    let count = reader
        .take((limit + 1) as u64)
        .read_until(b'\n', &mut line)?;
    if count == 0 {
        return Ok(None);
    }
    if count > limit {
        return Err(invalid("MCP input exceeds size limit"));
    }
    if line.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "unterminated MCP input line",
        ));
    }
    line.pop();
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    Ok(Some(line))
}

fn header_name(line: &[u8]) -> Option<&str> {
    let separator = line.iter().position(|byte| *byte == b':')?;
    let name = &line[..separator];
    if name.is_empty()
        || !name
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
    {
        return None;
    }
    std::str::from_utf8(name).ok()
}

/// Accept standard newline-delimited JSON and the existing header-framed form.
/// Each response uses the framing of the request that produced it.
pub fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<(String, Framing)>> {
    let Some(first) = bounded_line(reader, MAX_MESSAGE_BYTES)? else {
        return Ok(None);
    };
    if header_name(&first).is_none() {
        let body = String::from_utf8(first).map_err(|error| invalid(&error.to_string()))?;
        return Ok(Some((body, Framing::Line)));
    }
    if first.len() > MAX_HEADER_BYTES {
        return Err(invalid("MCP headers exceed size limit"));
    }
    let mut headers = 0usize;
    let mut content_length = None;
    let mut line = first;
    loop {
        headers = headers
            .checked_add(line.len() + 1)
            .ok_or_else(|| invalid("MCP headers exceed size limit"))?;
        if headers > MAX_HEADER_BYTES {
            return Err(invalid("MCP headers exceed size limit"));
        }
        if line.is_empty() {
            break;
        }
        let name = header_name(&line).ok_or_else(|| invalid("invalid MCP header"))?;
        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return Err(invalid("duplicate MCP content length"));
            }
            let value = std::str::from_utf8(&line[name.len() + 1..])
                .map_err(|_| invalid("invalid MCP content length"))?;
            let length = value
                .trim()
                .parse::<usize>()
                .map_err(|_| invalid("invalid MCP content length"))?;
            if length > MAX_MESSAGE_BYTES {
                return Err(invalid("MCP input exceeds size limit"));
            }
            content_length = Some(length);
        }
        line = bounded_line(reader, MAX_HEADER_BYTES)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "unexpected EOF while reading MCP headers",
            )
        })?;
    }
    let length = content_length.ok_or_else(|| invalid("missing MCP content length"))?;
    let mut payload = vec![0_u8; length];
    reader.read_exact(&mut payload)?;
    let body = String::from_utf8(payload).map_err(|error| invalid(&error.to_string()))?;
    Ok(Some((body, Framing::ContentLength)))
}

pub fn write_message<W: Write>(writer: &mut W, value: &Value, framing: Framing) -> io::Result<()> {
    let payload = serde_json::to_vec(value).map_err(|error| invalid(&error.to_string()))?;
    match framing {
        Framing::Line => {
            writer.write_all(&payload)?;
            writer.write_all(b"\n")?;
        }
        Framing::ContentLength => {
            write!(writer, "Content-Length: {}\r\n\r\n", payload.len())?;
            writer.write_all(&payload)?;
        }
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn supports_standard_and_legacy_framing_on_one_stream() {
        let mut input = Cursor::new(b"{\"id\":1}\nContent-Type: application/json\r\nContent-Length: 8\r\n\r\n{\"id\":2}\r\n{\"id\":3}\r\n");
        assert_eq!(
            read_message(&mut input).unwrap(),
            Some(("{\"id\":1}".into(), Framing::Line))
        );
        assert_eq!(
            read_message(&mut input).unwrap(),
            Some(("{\"id\":2}".into(), Framing::ContentLength))
        );
        assert_eq!(
            read_message(&mut input).unwrap(),
            Some(("".into(), Framing::Line))
        );
        assert_eq!(
            read_message(&mut input).unwrap(),
            Some(("{\"id\":3}".into(), Framing::Line))
        );
        assert_eq!(read_message(&mut input).unwrap(), None);
        let mut out = Vec::new();
        write_message(&mut out, &serde_json::json!({"id":1}), Framing::Line).unwrap();
        write_message(
            &mut out,
            &serde_json::json!({"id":2}),
            Framing::ContentLength,
        )
        .unwrap();
        assert_eq!(out, b"{\"id\":1}\nContent-Length: 8\r\n\r\n{\"id\":2}");
    }

    #[test]
    fn rejects_oversized_truncated_and_ambiguous_input() {
        assert!(read_message(&mut Cursor::new(format!(
            "Content-Length: {}\r\n\r\n",
            MAX_MESSAGE_BYTES + 1
        )))
        .is_err());
        assert!(read_message(&mut Cursor::new(
            b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}"
        ))
        .is_err());
        assert!(read_message(&mut Cursor::new(b"Content-Length: 5\r\n\r\n{}")).is_err());
        assert!(read_message(&mut Cursor::new(b"{\"id\":1}")).is_err());
        assert!(read_message(&mut Cursor::new(vec![b'x'; MAX_MESSAGE_BYTES + 1])).is_err());
    }
}
