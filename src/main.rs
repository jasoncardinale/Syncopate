use std::{env, io};

mod audio;
mod network;

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let mode = args.next();
    let action = args.next();

    let address = args.next().unwrap_or_else(|| "127.0.0.1:9001".into());

    match (mode.as_deref(), action.as_deref()) {
        (Some("audio"), Some("send")) => audio::send(&address),
        (Some("audio"), Some("receive")) => audio::receive(&address),
        (Some("audio"), Some("stream")) => audio::send_instrument(&address),
        _ => Err(io::Error::other(
            "Usage: cargo run -- audio <send|receive|stream> [ip:port]",
        )),
    }
}
