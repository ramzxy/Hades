mod vm;

use std::{
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
};

use hades_proto::{Frame, GuestMessage, ProtocolError};

fn main() {
    let socket = Path::new("/tmp/hades.sock");
    let _ = std::fs::remove_file(socket);
    let listener = UnixListener::bind(socket).unwrap();

    println!("Connected on socket: {:?}", socket);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(err) = handle_client(stream) {
                    if err.is_protocol_violation() {
                        eprintln!("protocol violation (disconnecting hostile peer): {err}");
                    } else {
                        eprintln!("client connection failed: {err}");
                    }
                }
            }
            Err(err) => {
                eprintln!("accept failed: {err}");
                break;
            }
        }
    }

    let _ = std::fs::remove_file(socket);
}

fn handle_client(mut stream: UnixStream) -> Result<(), ProtocolError> {
    while let Some(frame) = Frame::read_from(&mut stream)? {
        let msg: GuestMessage = frame.decode()?;
        match msg {
            GuestMessage::Ready => println!("guest agent ready"),
            GuestMessage::Event(event) => println!("{event:#?}"),
        }
    }
    Ok(())
}
