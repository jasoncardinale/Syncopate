use std::{io, net::UdpSocket};

pub fn sender(peer: &str) -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect(peer)?;
    Ok(socket)
}

pub fn receiver(address: &str) -> io::Result<UdpSocket> {
    UdpSocket::bind(address)
}
