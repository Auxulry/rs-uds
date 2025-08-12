use std::os::unix::net::UnixDatagram;

fn main() -> std::io::Result<()> {
    let socket_path = "/tmp/uds_datagram.sock";
    let mut stream = UnixDatagram::unbound()?;
    println!("Client sending to {}", socket_path);

    stream.send_to(b"Hello from client!", socket_path)?;
    println!("Client sent message.");
    
    Ok(())
}