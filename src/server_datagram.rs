use std::os::unix::net::UnixDatagram;
use std::fs;

fn main() -> std::io::Result<()> {
    let socket_path = "/tmp/uds_datagram.sock";
    let _ = fs::remove_file(socket_path);

    let socket = UnixDatagram::bind(socket_path)?;
    let mut buffer = [0u8; 1024];

    let (size, _) = socket.recv_from(&mut buffer)?;
    println!("Server got: {}", String::from_utf8_lossy(&buffer[..size]));
    socket.send_to(b"Reply from server", socket_path)?;

    Ok(())
}