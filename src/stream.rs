use std::io::{Read, Write};
use std::net::{TcpStream};
use crate::responses::response_ok;

pub fn handle_client(mut stream: TcpStream) {
    println!("Connection established! {stream:?}");
    let mut buffer = [0; 128];
    stream.read(&mut buffer).unwrap();
    println!("Request:\n{}", String::from_utf8_lossy(&buffer));

    let response = response_ok(r#"{"message": "API OK"}"#);
    stream.write_all(response.as_bytes()).unwrap();
}
