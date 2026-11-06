use macaddr::MacAddr6;
use std::net::{IpAddr, UdpSocket};
use thiserror::Error;
use zerocopy::{Immutable, IntoBytes};

const MAC_ADDR_LENGTH: usize = 6;
const MAC_ADDR_REPETITIONS: usize = 16;
const PADDING: [u8; 6] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

#[repr(C)]
#[derive(Debug, Immutable, IntoBytes)]
struct WolPacket {
    padding: [u8; MAC_ADDR_LENGTH],
    mac_addresses: [u8; MAC_ADDR_REPETITIONS * MAC_ADDR_LENGTH],
}

impl WolPacket {
    pub fn new(mac_addr: MacAddr6) -> Self {
        WolPacket {
            padding: PADDING,
            mac_addresses: mac_addr
                .as_bytes()
                .repeat(MAC_ADDR_REPETITIONS)
                .try_into()
                .unwrap(),
        }
    }
}

#[derive(Debug, Error)]
pub enum WolError {
    #[error("Bind failed")]
    Bind,

    #[error("Broadcast option couldn't be set")]
    Broadcast,

    #[error("Connect failed")]
    Connect,

    #[error("Send failed")]
    Send,
}

// send a wake on LAN packet to destination
// doesn't implement password feature yet
pub fn send_wol(ip: IpAddr, port: u16, mac_addr: MacAddr6) -> Result<(), WolError> {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|_| WolError::Bind)?;
    socket
        .set_broadcast(true)
        .map_err(|_| WolError::Broadcast)?;
    socket.connect((ip, port)).map_err(|_| WolError::Connect)?;
    let packet = WolPacket::new(mac_addr);
    socket.send(packet.as_bytes()).map_err(|_| WolError::Send)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wol_packet_is_correct() {
        let mac_addr = MacAddr6::new(1, 2, 3, 4, 5, 6);
        let macbytes = mac_addr.as_bytes();
        let packet = WolPacket::new(mac_addr);
        let bytes = packet.as_bytes();
        assert_eq!(bytes.len(), 102, "packet length is wrong!");
        assert_eq!(bytes[..6], PADDING, "padding is wrong!");
        for (i, chunk) in bytes[6..].chunks_exact(6).enumerate() {
            assert_eq!(
                chunk, macbytes,
                "MAC address chunk mismatch for chunk #{}!",
                i
            );
        }
    }
}
