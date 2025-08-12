mod server_datagram;

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::fs;
use std::path::Path;

fn handle_client(mut stream: UnixStream) {
    let mut buffer = [0u8; 1024];
    match stream.read(&mut buffer) {
        Ok(size) => {
            println!("Server received: {}", String::from_utf8_lossy(&buffer[..size]));
            stream.write_all(b"Hello from server").unwrap();
        }
        Err(e) => {
            eprintln!("Error reading stream: {}", e);
        }
    }
}

fn main() -> std::io::Result<()> {
    let socket_path = "/tmp/uds_stream.sock";

    if Path::new(socket_path).exists() {
        fs::remove_file(socket_path)?;
    }

    let listener = UnixListener::bind(socket_path)?;
    println!("Server listening on {}", socket_path);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("Client connected");
                handle_client(stream);
            }
            Err(e) => { eprintln!("Connection failed: {}", e); }
        }
    }

    Ok(())
}
