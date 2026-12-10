use std::{io, net::UdpSocket};

// Create a UDP socket for sending data to a peer
// peer is the receiver's address
pub fn sender(address: &str) -> io::Result<UdpSocket> {
    // 0.0.0.0:0 is the local address and 0 means any port
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect(address)?;
    Ok(socket)
}

// Bind a UDP socket to a known address for receiving data
pub fn receiver(address: &str) -> io::Result<UdpSocket> {
    UdpSocket::bind(address)
}
