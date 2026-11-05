use core::net::{IpAddr, Ipv4Addr};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

use log::warn;
use macaddr::MacAddr6;

use crate::request::WolRequest;

pub fn read_requests(filename: PathBuf) -> std::io::Result<Vec<WolRequest>> {
    let mut requests = vec![];
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let default_broadcast = IpAddr::V4(Ipv4Addr::BROADCAST);
    for (i, line) in reader.lines().enumerate() {
        let line_number = i + 1;
        let str = line?;
        let trimmed = str.trim();

        // ignore comments
        if trimmed.starts_with('#') {
            continue;
        }

        let mut parts = trimmed.split_whitespace();
        let Some(str) = parts.next() else {
            continue;
        };
        let Ok(mac_addr) = str
            .parse::<MacAddr6>()
            .inspect_err(|_| warn!("Invalid MAC address on line {}", line_number))
        else {
            continue;
        };

        let Ok(ip) = parts
            .next()
            .map_or(Ok(default_broadcast), str::parse)
            .inspect_err(|_| warn!("invalid IP address"))
        else {
            continue;
        };

        let Ok(port) = parts
            .next()
            .map_or(Ok(9), str::parse)
            .inspect_err(|_| warn!("Invalid port number on line {}", line_number))
        else {
            continue;
        };

        requests.push(WolRequest { mac_addr, ip, port });
    }
    Ok(requests)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILENAME: &str = "example/example.wol";

    const REQUESTS: [[&str; 3]; 3] = [
        ["01:02:03:04:05:06", "192.168.1.255", "12345"],
        ["07:09:09:0A:0B:0C", "10.0.1.255", "9"],
        ["0D:0E:0F:00:10:11", "255.255.255.255", "9"],
    ];

    #[test]
    fn read_file() {
        let requests = read_requests(FILENAME.into()).unwrap();
        assert_eq!(requests.len(), 3);
        assert_eq!(
            requests,
            REQUESTS.map(|s| WolRequest {
                mac_addr: s[0].parse().unwrap(),
                ip: s[1].parse().unwrap(),
                port: s[2].parse().unwrap(),
            })
        );
    }
}
