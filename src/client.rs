use std::os::unix::net::UnixStream;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let socket_path = "/tmp/uds_stream.sock";
    let mut stream = UnixStream::connect(socket_path)?;

    stream.write_all(b"Hello from client")?;

    let mut buffer = [0u8; 1024];
    let size = stream.read(&mut buffer)?;
    println!("Client received: {}", String::from_utf8_lossy(&buffer[..size]));

    Ok(())
}