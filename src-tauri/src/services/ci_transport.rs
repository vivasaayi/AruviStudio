//! Shared bounded Aruvici socket and relay transport.
use directories::BaseDirs;
use serde_json::{json, Value};
use std::{
    io::{BufReader, Read, Write},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};
#[cfg(test)]
use {std::fs, uuid::Uuid};

fn socket_path() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("ARUVI_CI_SOCKET") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err("ARUVI_CI_SOCKET must be an absolute path".into());
        }
        return Ok(path);
    }
    let base = BaseDirs::new().ok_or("cannot determine user data directory")?;
    Ok(base.data_dir().join("aruvici").join("ci.sock"))
}

pub(crate) fn request(value: Value) -> Result<Value, String> {
    if let Some(address) = std::env::var("ARUVI_CI_RELAY_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    {
        let token = std::env::var("ARUVI_CI_RELAY_TOKEN")
            .map_err(|_| "CI relay token is not configured".to_string())?;
        return request_relay(&address, &token, value);
    }
    let socket = socket_path()?;
    request_at(&socket, value)
}

fn request_at(socket: &Path, value: Value) -> Result<Value, String> {
    let mut stream = UnixStream::connect(socket).map_err(|_| {
        format!(
            "Aruvici is offline. Start its local CI service first ({})",
            socket.display()
        )
    })?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    exchange(&mut stream, value)
}

fn request_relay(address: &str, token: &str, value: Value) -> Result<Value, String> {
    let url = reqwest::Url::parse(address).map_err(|_| "Invalid CI relay URL")?;
    let host = url.host_str().ok_or("Invalid CI relay URL")?;
    if url.scheme() != "http"
        || !matches!(
            host,
            "localhost" | "127.0.0.1" | "[::1]" | "host.docker.internal"
        )
        || url.port().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("CI relay URL must be a local HTTP address with an explicit port".into());
    }
    if token.len() < 32 || token.len() > 1024 || token.bytes().any(|b| b.is_ascii_control()) {
        return Err("Invalid CI relay token".into());
    }
    let addresses: Vec<_> = (host.trim_matches(['[', ']']), url.port().unwrap())
        .to_socket_addrs()
        .map_err(|_| "CI relay address is unavailable")?
        .collect();
    let mut stream = connect_relay(&addresses, |addr| {
        TcpStream::connect_timeout(addr, Duration::from_secs(3))
    })?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|_| "CI relay timeout setup failed")?;
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|_| "CI relay timeout setup failed")?;
    exchange(&mut stream, json!({"token":token,"request":value}))
}

fn connect_relay(
    addresses: &[SocketAddr],
    mut connect: impl FnMut(&SocketAddr) -> std::io::Result<TcpStream>,
) -> Result<TcpStream, String> {
    for attempt in 0..3 {
        for address in addresses {
            if let Ok(stream) = connect(address) {
                return Ok(stream);
            }
        }
        if attempt < 2 && !addresses.is_empty() {
            std::thread::sleep(Duration::from_millis(100 * (attempt + 1)));
        }
    }
    Err("CI relay is offline".into())
}

fn exchange(stream: &mut (impl Read + Write), value: Value) -> Result<Value, String> {
    serde_json::to_writer(&mut *stream, &value).map_err(|e| e.to_string())?;
    stream.write_all(b"\n").map_err(|e| e.to_string())?;
    let mut response = String::new();
    BufReader::new(stream)
        .take(4 * 1024 * 1024)
        .read_to_string(&mut response)
        .map_err(|e| e.to_string())?;
    let envelope: Value = serde_json::from_str(&response).map_err(|e| e.to_string())?;
    if envelope["ok"] == Value::Bool(true) {
        Ok(envelope["result"].clone())
    } else {
        Err(envelope["error"]
            .as_str()
            .unwrap_or("Aruvici request failed")
            .to_owned())
    }
}

#[cfg(test)]
mod socket_tests {
    use super::*;
    use std::io::BufRead;
    use std::os::unix::net::UnixListener;

    #[test]
    fn request_uses_json_protocol_and_reports_service_error() {
        // Unix socket paths are limited to 104 bytes on macOS; its default
        // temporary directory is long, so use a short unique directory name.
        let dir = std::env::temp_dir().join(format!("ci-{}", Uuid::new_v4().simple()));
        fs::create_dir(&dir).unwrap();
        let socket = dir.join("ci.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let server = std::thread::spawn(move || {
            for response in [
                "{\"ok\":true,\"result\":{\"status\":\"online\"}}\n",
                "{\"ok\":false,\"error\":\"synthetic failure\"}\n",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap();
                assert_eq!(
                    serde_json::from_str::<Value>(&line).unwrap()["method"],
                    "health"
                );
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        assert_eq!(
            request_at(&socket, json!({"method":"health"})).unwrap()["status"],
            "online"
        );
        assert_eq!(
            request_at(&socket, json!({"method":"health"})).unwrap_err(),
            "synthetic failure"
        );
        server.join().unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn relay_sends_authenticated_envelope_and_rejects_unsafe_configuration() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut line)
                .unwrap();
            let envelope: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(envelope["token"], "x".repeat(32));
            assert_eq!(envelope["request"]["method"], "health");
            stream
                .write_all(b"{\"ok\":true,\"result\":{\"status\":\"online\"}}\n")
                .unwrap();
        });
        assert_eq!(
            request_relay(
                &format!("http://{address}"),
                &"x".repeat(32),
                json!({"method":"health"})
            )
            .unwrap()["status"],
            "online"
        );
        server.join().unwrap();
        for url in [
            "http://evil.example:1234",
            "https://localhost:1234",
            "http://localhost:1234/path",
            "http://user@localhost:1234",
            "http://localhost:1234/?secret=x",
        ] {
            assert!(request_relay(url, &"x".repeat(32), json!({"method":"health"})).is_err());
        }
        assert!(
            request_relay("http://127.0.0.1:1234", "short", json!({"method":"health"})).is_err()
        );
    }

    #[test]
    fn relay_retries_failed_connections_before_sending_once() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut line)
                .unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(&line).unwrap()["method"],
                "enqueue"
            );
            stream
                .write_all(b"{\"ok\":true,\"result\":{\"accepted\":true}}\n")
                .unwrap();
        });
        let mut attempts = 0;
        let mut stream = connect_relay(&[address], |address| {
            attempts += 1;
            if attempts < 3 {
                Err(std::io::Error::from(std::io::ErrorKind::ConnectionRefused))
            } else {
                TcpStream::connect(address)
            }
        })
        .unwrap();
        assert_eq!(attempts, 3);
        assert_eq!(
            exchange(&mut stream, json!({"method":"enqueue"})).unwrap()["accepted"],
            true
        );
        server.join().unwrap();
    }

    #[test]
    fn relay_does_not_retry_after_request_is_sent() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let observer = listener.try_clone().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(stream).read_line(&mut line).unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(&line).unwrap()["request"]["method"],
                "enqueue"
            );
            // Drop the connection after reading the request, before replying.
        });
        assert!(request_relay(
            &format!("http://{address}"),
            &"x".repeat(32),
            json!({"method":"enqueue"})
        )
        .is_err());
        server.join().unwrap();
        observer.set_nonblocking(true).unwrap();
        assert_eq!(
            observer.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}
