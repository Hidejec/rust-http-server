use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn response_ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{}",
        body
    )
}

fn handle_client(mut stream: TcpStream) {
    println!("Connection established! {stream:?}");
    let mut buffer = [0; 128];
    stream.read(&mut buffer).unwrap();
    println!("Request:\n{}", String::from_utf8_lossy(&buffer));

    let response = response_ok(r#"{"message": "API OK"}"#);
    stream.write_all(response.as_bytes()).unwrap();
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    for stream in listener.incoming() {
        handle_client(stream?);
    }

    Ok(())
}
