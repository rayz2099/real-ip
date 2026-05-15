use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn main() {
    let host = env::var("HEALTH_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_owned());
    let addr = format!("{host}:{port}");

    let mut stream = TcpStream::connect(addr).expect("connect health endpoint");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("set read timeout");
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .expect("set write timeout");

    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write health request");

    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("read health response");

    if !response.starts_with("HTTP/1.1 200 OK") {
        panic!("health endpoint is not ok");
    }
}
