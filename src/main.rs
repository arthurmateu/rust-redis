use std::{
    collections::HashMap,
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
    let mut lines = buf_reader.lines().into_iter();
    let mut memory: HashMap<String, String> = HashMap::new();

    while let Some(line) = lines.next() {
        if let Ok(line) = line {
            if line.starts_with("*") || line.starts_with("$") {
                continue;
            };

            if line == "PING" {
                buf_writer.write(b"+PONG\r\n").unwrap();
                buf_writer.flush().unwrap();
            } else if line == "ECHO" {
                lines.next();
                let arg = lines.next().unwrap().unwrap();
                let response = format!("${}\r\n{}\r\n", arg.len(), arg).into_bytes();

                buf_writer.write(&response).unwrap();
                buf_writer.flush().unwrap();
            } else if line == "SET" {
                lines.next();
                let key = lines.next().unwrap().unwrap();
                lines.next();
                let value = lines.next().unwrap().unwrap();
                memory.insert(key, value);

                buf_writer.write(b"+OK\r\n").unwrap();
                buf_writer.flush().unwrap();
            } else if line == "GET" {
                lines.next();
                let key = lines.next().unwrap().unwrap();
                println!("{:?}", memory);

                if let Some(value) = memory.get(&key) {
                    println!("{:?} -> {:?}", key, value);
                    let response = format!("${}\r\n{}\r\n", value.len(), value).into_bytes();

                    buf_writer.write(&response).unwrap();
                    buf_writer.flush().unwrap();
                } else {
                    buf_writer.write(b"$-1\r\n").unwrap();
                    buf_writer.flush().unwrap();
                }
            }
        }
    }
}
