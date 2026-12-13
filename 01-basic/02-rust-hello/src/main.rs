//! Web server super sederhana tanpa dependency (hanya std),
//! supaya build cepat dan fokus ke Docker-nya.
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let greeting = std::env::var("GREETING").unwrap_or_else(|_| "Halo dari Rust di Docker".into());

    // PENTING: bind ke 0.0.0.0, bukan 127.0.0.1, agar bisa diakses dari luar container
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("gagal bind port");
    println!("Server jalan di port {port}");

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        // baca baris request pertama saja, contoh: "GET / HTTP/1.1"
        let mut first_line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut first_line);
        println!("request: {}", first_line.trim());

        let body = format!("{{\"message\":\"{greeting}\"}}");
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
    }
}
