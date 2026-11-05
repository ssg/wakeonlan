use core::net::IpAddr;
use macaddr::MacAddr6;

#[derive(Debug, PartialEq)]
pub struct WolRequest {
    pub ip: IpAddr,
    pub port: u16,
    pub mac_addr: MacAddr6,
}
