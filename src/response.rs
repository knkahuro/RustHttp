// HashMap stores header key/value pairs.
use std::collections::HashMap;

// Represents an HTTP response to send back to the client.
#[derive(Debug)]
pub struct Response {
    pub status_code: u16,           // e.g. 200, 201, 204, 404, 405, 500
    pub status_text: &'static str,  // e.g. "OK", "Created", "No Content"
    pub headers: HashMap<String, String>,  // response headers
    pub body: Vec<u8>,              // response body bytes
}

impl Response {
    // Build a 200 OK response with the given body and content type.
    pub fn ok(body: Vec<u8>, content_type: &str) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), content_type.to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 200,
            status_text: "OK",
            headers,
            body,
        }
    }

    // Build a 201 Created response (used after POST creates a resource).
    pub fn created(body: Vec<u8>, content_type: &str) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), content_type.to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 201,
            status_text: "Created",
            headers,
            body,
        }
    }

    // Build a 204 No Content response (used after successful DELETE).
    pub fn no_content() -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Length".to_string(), "0".to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 204,
            status_text: "No Content",
            headers,
            body: Vec::new(),
        }
    }

    // Build a 404 Not Found response with an HTML error page.
    pub fn not_found() -> Self {
        let body = b"<html><body><h1>404 Not Found</h1></body></html>".to_vec();
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "text/html".to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 404,
            status_text: "Not Found",
            headers,
            body,
        }
    }

    // Build a 405 Method Not Allowed response (unsupported HTTP method).
    pub fn method_not_allowed() -> Self {
        let body = b"<html><body><h1>405 Method Not Allowed</h1></body></html>".to_vec();
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "text/html".to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 405,
            status_text: "Method Not Allowed",
            headers,
            body,
        }
    }

    // Build a 500 Internal Server Error response with an HTML error page.
    pub fn internal_error() -> Self {
        let body = b"<html><body><h1>500 Internal Server Error</h1></body></html>".to_vec();
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "text/html".to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        Self {
            status_code: 500,
            status_text: "Internal Server Error",
            headers,
            body,
        }
    }

    // Serialize the response into raw bytes ready to send over TCP.
    // Format: status line, headers, blank line, body.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut res = Vec::new();
        res.extend_from_slice(format!("HTTP/1.1 {} {}\r\n", self.status_code, self.status_text).as_bytes());
        for (k, v) in &self.headers {
            res.extend_from_slice(format!("{}: {}\r\n", k, v).as_bytes());
        }
        res.extend_from_slice(b"\r\n");   // blank line separates headers from body
        res.extend_from_slice(&self.body);
        res
    }
}
