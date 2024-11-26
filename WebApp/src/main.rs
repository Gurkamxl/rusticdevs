use std::error::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut stream = match TcpStream::connect("127.0.0.1:8080").await {
        Ok(stream) => stream,
        Err(e) => {
            eprintln!("Failed to connect: {}", e);
            return Err(e.into());
        }
    };

    // Write a GET request
    stream.write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1:8080\r\n\r\n").await?;

    // Read the response
    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer).await?;

    // Print the response
    println!("Response: {}", String::from_utf8_lossy(&buffer[..bytes_read]));

    Ok(())
}
