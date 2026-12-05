mod request;
mod response;
mod router;
mod server;

use std::env;
use std::process;

use server::Server;

fn main() {
    let port = env::args().nth(1).unwrap_or_else(|| "8080".to_string());

    let server = Server::new(&port);
    if let Err(e) = server.run() {
        eprintln!("Server error: {e}");
        process::exit(1);
    }
}
