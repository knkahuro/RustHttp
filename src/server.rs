// Imports for writing to streams, TCP networking, and spawning threads.
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::thread;

// Bring in our own modules from the crate root.
use crate::request::Request;
use crate::router::Router;

// The server holds the port it listens on.
pub struct Server {
    port: String,
}

impl Server {
    // Create a new Server from a port string like "8080".
    pub fn new(port: &str) -> Self {
        Self {
            port: port.to_string(),
        }
    }

    // Bind to the TCP address and accept connections forever.
    // Returns an IO error if binding fails (e.g. port already in use).
    pub fn run(&self) -> std::io::Result<()> {
        // Listen on all interfaces (0.0.0.0) at the configured port.
        let addr = format!("0.0.0.0:{}", self.port);
        let listener = TcpListener::bind(&addr)?;
        println!("Listening on http://{}", addr);

        // `incoming()` yields a stream for each new client connection.
        for stream in listener.incoming() {
            let mut stream = stream?;

            // Spawn a new thread per connection so requests are handled concurrently.
            // `move` transfers ownership of `stream` into the thread.
            thread::spawn(move || {
                if let Err(e) = handle_connection(&mut stream) {
                    eprintln!("Connection error: {e}");
                }
            });
        }

        Ok(())
    }
}

// Handle a single connection: parse request, route it, write the response back.
fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let request = Request::parse(stream)?;      // Read and parse the HTTP request.
    let response = Router::route(&request);    // Decide what response to send.
    let bytes = response.to_bytes();           // Serialize response to raw bytes.
    stream.write_all(&bytes)?;                 // Send bytes to the client.
    stream.flush()?;                           // Ensure all bytes are written out.
    Ok(())
}
