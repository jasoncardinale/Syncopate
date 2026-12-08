use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:9000")?;
    let mut buffer = [0u8; 1024];

    loop {
        let (size, sender) = socket.recv_from(&mut buffer)?;
        println!("{sender}: {:?}", &buffer[..size]);
    }
}
