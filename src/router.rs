use std::fs;

use crate::request::Request;
use crate::response::Response;

pub struct Router;

impl Router {
    pub fn route(req: &Request) -> Response {
        match req.method.as_str() {
            "GET" => Self::handle_get(&req.path),
            _ => Response::not_found(),
        }
    }

    fn handle_get(path: &str) -> Response {
        match path {
            "/" => Self::serve_file("public/index.html", "text/html"),
            "/about" => Self::serve_file("public/about.html", "text/html"),
            "/status" => {
                let body = b"<html><body><h1>Server Status</h1><p>OK</p></body></html>".to_vec();
                Response::ok(body, "text/html")
            }
            _ => Self::serve_file(&format!("public{}", path), Self::content_type(path)),
        }
    }

    fn serve_file(file_path: &str, content_type: &str) -> Response {
        match fs::read(file_path) {
            Ok(contents) => Response::ok(contents, content_type),
            Err(_) => Response::not_found(),
        }
    }

    fn content_type(path: &str) -> &str {
        if path.ends_with(".html") {
            return "text/html";
        }
        if path.ends_with(".css") {
            return "text/css";
        }
        if path.ends_with(".js") {
            return "application/javascript";
        }
        if path.ends_with(".png") {
            return "image/png";
        }
        if path.ends_with(".jpg") || path.ends_with(".jpeg") {
            return "image/jpeg";
        }
        if path.ends_with(".ico") {
            return "image/x-icon";
        }
        if path.ends_with(".txt") {
            return "text/plain";
        }
        "application/octet-stream"
    }
}
