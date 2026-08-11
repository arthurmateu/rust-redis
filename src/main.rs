mod commands;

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
    let mut lines = buf_reader.lines().into_iter().peekable();
    let mut memory: HashMap<String, commands::RedisVal> = HashMap::new();
    let mut list_keys: HashMap<String, Vec<String>> = HashMap::new();
    let mut arg_cnt = 0;

    while let Some(line) = lines.next() {
        if let Ok(line) = line {
            if line.starts_with("*") {
                arg_cnt = line.strip_prefix("*").unwrap().parse::<i32>().unwrap();
            }

            if line.to_uppercase() == "PING" {
                commands::ping(&mut buf_writer);
            } else if line.to_uppercase() == "ECHO" {
                commands::echo(&mut buf_writer, &mut lines);
            } else if line.to_uppercase() == "SET" {
                let optional = arg_cnt == 5;
                commands::set(&mut buf_writer, &mut lines, &mut memory, optional);
            } else if line.to_uppercase() == "GET" {
                commands::get(&mut buf_writer, &mut lines, &memory);
            } else if line.to_uppercase() == "RPUSH" {
                arg_cnt -= 2;
                commands::rpush(&mut buf_writer, &mut lines, &mut list_keys, arg_cnt);
            } else if line.to_uppercase() == "LRANGE" {
                commands::lrange(&mut buf_writer, &mut lines, &mut list_keys);
            } else if line.to_uppercase() == "LPUSH" {
                arg_cnt -= 2;
                commands::lpush(&mut buf_writer, &mut lines, &mut list_keys, arg_cnt);
            } else if line.to_uppercase() == "LLEN" {
                commands::llen(&mut buf_writer, &mut lines, &mut list_keys);
            } else if line.to_uppercase() == "LPOP" {
                commands::lpop(&mut buf_writer, &mut lines, &mut list_keys);
            }
        }
    }
}
