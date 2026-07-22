use std::{
    collections::HashMap,
    io::{BufReader, BufWriter, prelude::*},
    net::TcpStream,
    time::{Duration, Instant},
};

pub struct RedisVal {
    val: String,
    expiration: Option<Instant>,
}

pub fn ping(buf_writer: &mut BufWriter<&TcpStream>) {
    buf_writer.write(b"+PONG\r\n").unwrap();
    buf_writer.flush().unwrap();
}

pub fn echo(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
) {
    lines.next();
    let arg = lines.next().unwrap().unwrap();
    let response = format!("${}\r\n{}\r\n", arg.len(), arg).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}

pub fn set(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    memory: &mut HashMap<String, RedisVal>,
    optional: bool,
) {
    lines.next();
    let key = lines.next().unwrap().unwrap();
    lines.next();
    let value = lines.next().unwrap().unwrap();

    let expiration = if optional {
        lines.next(); // expiry arg length
        lines.next(); // PX
        lines.next(); // val length
        let expiry = lines.next().unwrap().unwrap().parse::<u64>().unwrap();
        Some(Instant::now() + Duration::from_millis(expiry))
    } else {
        None
    };

    memory.insert(
        key,
        RedisVal {
            val: value,
            expiration: expiration,
        },
    );

    buf_writer.write(b"+OK\r\n").unwrap();
    buf_writer.flush().unwrap();
}

pub fn get(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    memory: &HashMap<String, RedisVal>,
) {
    lines.next();
    let key = lines.next().unwrap().unwrap();

    if let Some(value) = memory.get(&key)
        && (value.expiration.is_none() || value.expiration.is_some_and(|exp| exp > Instant::now()))
    {
        let response = format!("${}\r\n{}\r\n", value.val.len(), value.val).into_bytes();

        buf_writer.write(&response).unwrap();
        buf_writer.flush().unwrap();
    } else {
        buf_writer.write(b"$-1\r\n").unwrap();
        buf_writer.flush().unwrap();
    }
}

pub fn rpush(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    list_keys: &mut HashMap<String, Vec<String>>,
) {
    lines.next();
    let list_key = lines.next().unwrap().unwrap();
    lines.next();
    let element = lines.next().unwrap().unwrap();

    let length = if list_keys.contains_key(&list_key) {
        let mut value = list_keys.get(&list_key).unwrap().clone();
        value.push(element);
        let len = value.len();
        list_keys.insert(list_key, value.to_vec());
        len
    } else {
        list_keys.insert(list_key, vec![element]);
        1
    };

    let response = format!(":{}\r\n", length).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}
