// `fs` provides file system operations (read, write, remove).
use std::fs;
// `Path` lets us check if a file exists before deleting it.
use std::path::Path;

// Our own modules.
use crate::request::Request;
use crate::response::Response;

// The router is a stateless namespace for routing logic.
pub struct Router;

impl Router {
    // Entry point: inspect the HTTP method and dispatch to the right handler.
    pub fn route(req: &Request) -> Response {
        match req.method.as_str() {
            "GET" => Self::handle_get(&req.path),
            "POST" => Self::handle_post(&req.path, &req.body),
            "PUT" => Self::handle_put(&req.path, &req.body),
            "DELETE" => Self::handle_delete(&req.path),
            _ => Response::method_not_allowed(),  // unsupported method -> 405
        }
    }

    // Handle GET requests: serve static files or built-in routes.
    fn handle_get(path: &str) -> Response {
        match path {
            "/" => Self::serve_file("public/index.html", "text/html"),
            "/about" => Self::serve_file("public/about.html", "text/html"),
            "/status" => {
                let body = b"<html><body><h1>Server Status</h1><p>OK</p></body></html>".to_vec();
                Response::ok(body, "text/html")
            }
            // Anything else: try to read `public<path>` from disk (e.g. /style.css -> public/style.css).
            _ => Self::serve_file(&format!("public{}", path), Self::content_type(path)),
        }
    }

    // Handle POST: write the request body to a file under public/.
    fn handle_post(path: &str, body: &[u8]) -> Response {
        let file_path = format!("public{}", path);
        match fs::write(&file_path, body) {
            Ok(_) => Response::created(
                format!("Created: {}", path).into_bytes(),
                "text/plain",
            ),
            Err(_) => Response::internal_error(),
        }
    }

    // Handle PUT: overwrite (or create) a file under public/ with the request body.
    fn handle_put(path: &str, body: &[u8]) -> Response {
        let file_path = format!("public{}", path);
        match fs::write(&file_path, body) {
            Ok(_) => Response::ok(
                format!("Updated: {}", path).into_bytes(),
                "text/plain",
            ),
            Err(_) => Response::internal_error(),
        }
    }

    // Handle DELETE: remove a file under public/.
    fn handle_delete(path: &str) -> Response {
        let file_path = format!("public{}", path);
        // Return 404 if the file doesn't exist.
        if !Path::new(&file_path).exists() {
            return Response::not_found();
        }
        match fs::remove_file(&file_path) {
            Ok(_) => Response::no_content(),   // 204 No Content on success
            Err(_) => Response::internal_error(),
        }
    }

    // Read a file from disk and wrap it in a 200 OK response.
    fn serve_file(file_path: &str, content_type: &str) -> Response {
        match fs::read(file_path) {
            Ok(contents) => Response::ok(contents, content_type),
            Err(_) => Response::not_found(),   // file missing -> 404
        }
    }

    // Determine the MIME content type based on file extension.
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
        "application/octet-stream"  // default fallback for unknown types
    }
}
