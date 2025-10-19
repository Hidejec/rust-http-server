use std::fs;
use std::io::{Read, Write};
use std::net::{TcpStream};
use crate::responses::response_ok;

pub fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    println!("Connection established! {stream:?}");

    let mut buffer: [u8; 17] = [0; 17];
    stream.read(&mut buffer).unwrap();

    let request = String::from_utf8_lossy(&buffer);
    let request_origin = request.lines().next().unwrap();
    let request_lines: Vec<&str> = request_origin.split_whitespace().collect();

    let request_method = if request_lines.len() > 0 { request_lines[0] } else { "NONE" };
    let request_path = if request_lines.len() > 1 { request_lines[1] } else { "/" };
    let request_protocol = if request_lines.len() > 2 { request_lines[2] } else { "NONE" };

    println!("Method: {:?}", request_method);
    println!("Path: {}", request_path);
    println!("Protocol: {:?}", request_protocol);

    if request_path.starts_with("/api") {
        let response = response_ok(r#"{"message": "API OK"}"#);
        stream.write_all(response.as_bytes())?;
        Ok(())
    } else {
        let contents = fs::read_to_string("index.html").unwrap();
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            contents.len(),
            contents
        );

        stream.write_all(response.as_bytes())?;
        Ok(())
    }
}
