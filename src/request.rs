// `Read` lets us call `.read_exact()` on the TCP stream.
// `TcpStream` is the raw TCP connection from the client.
use std::io::Read;
use std::net::TcpStream;

// Represents a parsed HTTP request.
#[derive(Debug)]
pub struct Request {
    pub method: String,      // e.g. "GET", "POST", "PUT", "DELETE"
    pub path: String,        // e.g. "/", "/about", "/test.txt"
    pub version: String,     // e.g. "HTTP/1.1"
    pub headers: Vec<(String, String)>,  // list of (name, value) header pairs
    pub body: Vec<u8>,       // raw request body bytes (used by POST/PUT)
}

impl Request {
    // Read bytes from the TCP stream until the end of headers, then parse them.
    pub fn parse(stream: &mut TcpStream) -> std::io::Result<Self> {
        let mut buf = Vec::new();
        let mut temp = [0u8; 1];  // one-byte scratch buffer for reading

        // Read byte-by-byte until we see "\r\n\r\n" which marks the end of headers.
        loop {
            stream.read_exact(&mut temp)?;
            buf.push(temp[0]);
            if buf.len() >= 4 && &buf[buf.len() - 4..] == b"\r\n\r\n" {
                break;
            }
        }

        // Convert raw header bytes to a lossy UTF-8 string.
        let header_str = String::from_utf8_lossy(&buf);
        let mut lines = header_str.split("\r\n");

        // First line is the request line: "METHOD PATH VERSION".
        let request_line = lines.next().unwrap_or("");
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let path = parts.next().unwrap_or("").to_string();
        let version = parts.next().unwrap_or("").to_string();

        // Parse remaining lines as "Key: Value" header pairs.
        let mut headers = Vec::new();
        let mut content_length: Option<usize> = None;

        for line in lines {
            if line.is_empty() {
                break;  // blank line means headers are done
            }
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim().to_string();
                let value = value.trim().to_string();
                // Track Content-Length so we know how many body bytes to read.
                if key.eq_ignore_ascii_case("content-length") {
                    content_length = value.parse::<usize>().ok();
                }
                headers.push((key, value));
            }
        }

        // Read the request body if Content-Length was specified.
        let mut body = Vec::new();
        if let Some(len) = content_length {
            body.resize(len, 0);
            stream.read_exact(&mut body)?;
        }

        Ok(Self {
            method,
            path,
            version,
            headers,
            body,
        })
    }
}
