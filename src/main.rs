use std::{
    io::{BufReader, BufWriter, prelude::*},
    net::{TcpListener, TcpStream},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    resp_parser(stream);
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn resp_parser(stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let mut buf_writer = BufWriter::new(&stream);
    let mut echo = false;

    for line in buf_reader.lines() {
        if let Ok(line) = line {
            if line.starts_with("*") || line.starts_with("$") {
                continue;
            };

            if echo {
                let response = format!("${}\r\n{}\r\n", line.len(), line).into_bytes();
                buf_writer.write(&response).unwrap();
                buf_writer.flush().unwrap();
                echo = false;
            } else if line == "ECHO" {
                echo = true;
            } else {
                buf_writer.write(b"+PONG\r\n").unwrap();
                buf_writer.flush().unwrap();
            }
        }
    }
}
