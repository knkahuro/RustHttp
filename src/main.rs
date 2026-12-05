// Import the other modules defined in this crate so `main` can use them.
mod request;
mod response;
mod router;
mod server;

use std::env;
use std::process;

use server::Server;

// Entry point of the program.
fn main() {
    // Read the first CLI argument as the port, defaulting to "8080" if none given.
    let port = env::args().nth(1).unwrap_or_else(|| "8080".to_string());

    // Create a new Server instance bound to that port.
    let server = Server::new(&port);

    // Run the server; if it returns an error, print it and exit with code 1.
    if let Err(e) = server.run() {
        eprintln!("Server error: {e}");
        process::exit(1);
    }
}
