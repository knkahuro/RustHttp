use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::request::Request;
use crate::router::Router;

pub struct Server {
    port: String,
}

impl Server {
    pub fn new(port: &str) -> Self {
        Self {
            port: port.to_string(),
        }
    }

    pub fn run(&self) -> std::io::Result<()> {
        let addr = format!("0.0.0.0:{}", self.port);
        let listener = TcpListener::bind(&addr)?;
        println!("Listening on http://{}", addr);

        for stream in listener.incoming() {
            let mut stream = stream?;
            thread::spawn(move || {
                if let Err(e) = handle_connection(&mut stream) {
                    eprintln!("Connection error: {e}");
                }
            });
        }

        Ok(())
    }
}

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let request = Request::parse(stream)?;
    let response = Router::route(&request);
    let bytes = response.to_bytes();
    stream.write_all(&bytes)?;
    stream.flush()?;
    Ok(())
}
