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

fn get_redis_element(
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
) -> (i32, String) {
    // NOTE: despite this operation being useless in non-PING functions, I've let this here.
    let len = lines
        .next()
        .unwrap()
        .unwrap()
        .strip_prefix("$")
        .unwrap()
        .parse::<i32>()
        .unwrap();

    let element = lines.next().unwrap().unwrap();

    (len, element)
}

pub fn ping(buf_writer: &mut BufWriter<&TcpStream>) {
    buf_writer.write(b"+PONG\r\n").unwrap();
    buf_writer.flush().unwrap();
}

pub fn echo(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
) {
    let (len, arg) = get_redis_element(lines);
    let response = format!("${}\r\n{}\r\n", len, arg).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}

pub fn set(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    memory: &mut HashMap<String, RedisVal>,
    optional: bool,
) {
    let (_, key) = get_redis_element(lines);
    let (_, value) = get_redis_element(lines);

    let expiration = if optional {
        let (_, _px) = get_redis_element(lines);
        let (_, expiry) = get_redis_element(lines);
        let expiry = expiry.parse::<u64>().unwrap();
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
    let (_, key) = get_redis_element(lines);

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
    let (_, list_key) = get_redis_element(lines);
    let (_, element) = get_redis_element(lines);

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
