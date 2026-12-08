use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    // Bind to the receiver's port
    let socket = UdpSocket::bind("0.0.0.0:9000")?;
    // Create a buffer to hold incoming data
    let mut buffer = [0u8; 1024];

    // Loop to continuously receive data
    loop {
        // Receive data from the sender
        let (size, sender) = socket.recv_from(&mut buffer)?;
        println!("{sender}: {:?}", &buffer[..size]);
    }
}
