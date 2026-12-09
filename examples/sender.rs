use std::{net::UdpSocket, time::Instant};

fn main() -> std::io::Result<()> {
    // Bind to any available port on the sender's machine (port 0)
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    let mut buffer = [0u8; 1024];

    let start = Instant::now();

    // Send a UDP packet to the receiver's machine
    socket.send_to(b"Hello", "127.0.0.1:9000")?;
    let (size, sender) = socket.recv_from(&mut buffer)?;

    let elapsed = start.elapsed();

    println!("{sender}: {:?}", &buffer[..size]);
    println!("Round trip time: {:?}", elapsed);

    Ok(())
}
