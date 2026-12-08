use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    // Bind to any available port on the sender's machine (port 0)
    let socket = UdpSocket::bind("0.0.0.0:0")?;

    // Send a UDP packet to the receiver's machine
    socket.send_to(b"Hello", "127.0.0.1:9000")?;

    Ok(())
}
