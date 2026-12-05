# RustHttp

Project Goal: Build a synchronous, multi-threaded HTTP/1.1 server from scratch in Rust.

Objectives:
1. Parse raw TCP streams to interpret HTTP requests (Method, URI, Headers).
2. Route requests to a simple handler system (e.g., /, /about, /status).
3. Serve static files (HTML, CSS, JS) from a 'public/' directory.
4. Return correct HTTP status codes (200, 404, 500) and Content-Type headers.
5. Run on a configurable port (default 8080) and handle one request at a time per thread.