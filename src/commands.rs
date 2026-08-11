use std::{
    cmp,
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
    arg_cnt: i32,
) {
    let (_, list_key) = get_redis_element(lines);
    let mut elements: Vec<String> = if list_keys.contains_key(&list_key) {
        list_keys.get(&list_key).unwrap().to_vec()
    } else {
        Vec::new()
    };
    for _ in 0..arg_cnt {
        let (_, element) = get_redis_element(lines);
        elements.push(element);
    }

    list_keys.insert(list_key, elements.to_vec());

    let response = format!(":{}\r\n", elements.len()).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}

pub fn lrange(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    list_keys: &mut HashMap<String, Vec<String>>,
) {
    let (_, list_key) = get_redis_element(lines);
    let (_, start) = get_redis_element(lines);
    let (_, end) = get_redis_element(lines);
    let mut start = start.parse::<i8>().unwrap();
    let mut end = end.parse::<i8>().unwrap();
    let mut valid = true;

    if list_keys.contains_key(&list_key) {
        let list_key_len = list_keys.get(&list_key).unwrap().len() as i8;

        if start < 0 {
            start += list_key_len
        }
        if end < 0 {
            end += list_key_len
        }

        if start < list_key_len && start <= end + 1 {
            start = cmp::max(start, 0);
            let mut elements = list_keys
                .get(&list_key)
                .unwrap()
                .iter()
                .skip(start as usize);
            end = cmp::min(end, list_key_len - 1);
            let element_count = format!("*{}\r\n", end - start + 1).into_bytes();

            buf_writer.write(&element_count).unwrap();
            buf_writer.flush().unwrap();
            for _ in start..=end {
                let element = elements.next().unwrap();
                let response = format!("${}\r\n{}\r\n", element.len(), element).into_bytes();

                buf_writer.write(&response).unwrap();
                buf_writer.flush().unwrap();
            }
            valid = false;
        }
    }
    if valid {
        buf_writer.write(b"*0\r\n").unwrap();
        buf_writer.flush().unwrap();
    }
}

pub fn lpush(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    list_keys: &mut HashMap<String, Vec<String>>,
    arg_cnt: i32,
) {
    let (_, list_key) = get_redis_element(lines);
    let mut elements: Vec<String> = Vec::new();
    for _ in 0..arg_cnt {
        let (_, element) = get_redis_element(lines);
        elements.push(element)
    }

    elements.reverse();
    if list_keys.contains_key(&list_key) {
        let mut prev = list_keys.get(&list_key).unwrap().to_vec();
        elements.append(&mut prev);
    }

    list_keys.insert(list_key, elements.to_vec());

    let response = format!(":{}\r\n", elements.len()).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}

pub fn llen(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    list_keys: &mut HashMap<String, Vec<String>>,
) {
    let (_, list_key) = get_redis_element(lines);
    let length = if list_keys.contains_key(&list_key) {
        list_keys.get(&list_key).unwrap().len()
    } else {
        0
    };

    let response = format!(":{}\r\n", length).into_bytes();

    buf_writer.write(&response).unwrap();
    buf_writer.flush().unwrap();
}

pub fn lpop(
    buf_writer: &mut BufWriter<&TcpStream>,
    lines: &mut std::iter::Peekable<std::io::Lines<BufReader<&TcpStream>>>,
    list_keys: &mut HashMap<String, Vec<String>>,
) {
    let (_, list_key) = get_redis_element(lines);

    if list_keys.contains_key(&list_key) && list_keys.get(&list_key).unwrap().first().is_some() {
        let elements = list_keys.get(&list_key).unwrap();
        let element = &elements[0].clone();
        let elements: &Vec<String> = &elements[1..].iter().map(|x| x.to_string()).collect();

        list_keys.insert(list_key, elements.to_vec());

        let response = format!("${}\r\n{}\r\n", element.len(), element).into_bytes();

        buf_writer.write(&response).unwrap();
        buf_writer.flush().unwrap();
    } else {
        buf_writer.write(b"*0\r\n").unwrap();
        buf_writer.flush().unwrap();
    };
}
