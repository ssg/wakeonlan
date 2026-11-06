use clap::{CommandFactory, Parser};
use core::net::IpAddr;
use env_logger::Builder;
use log::{LevelFilter, error, info};
use macaddr::MacAddr6;
use std::path::PathBuf;

use crate::request::WolRequest;
mod file;
mod request;
mod wol;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(
        short,
        long,
        default_value = "255.255.255.255",
        help = "Desination IP address. Should normally be a broadcast address."
    )]
    ip: IpAddr,

    #[arg(short, long, default_value = "9", help = "Destination port.")]
    port: u16,

    #[arg(
        short,
        long,
        help = "File with hardware addresses of wakeable computers. It's a regular text file with MAC addresses, optional IP addresses, and optional port numbers separated with spaces. Lines starting with '#' are comments."
    )]
    file: Option<PathBuf>,

    #[arg(short, long, help = "Quiet mode.")]
    quiet: bool,

    #[arg(
        short = 'n',
        long = "dry-run",
        help = "Print the commands that would be executed but do not execute them."
    )]
    dry_run: bool,

    #[arg(num_args(0..), name = "hardware_address", help = "Destination MAC address.")]
    mac_addresses: Vec<MacAddr6>,
}

fn main() -> Result<(), anyhow::Error> {
    let args = Args::parse();
    if args.mac_addresses.is_empty() && args.file.is_none() {
        let mut cmd = Args::command();
        let help = cmd.render_long_help();
        println!("{help}");
        return Ok(());
    }

    let log_level = if args.quiet {
        LevelFilter::Error
    } else {
        LevelFilter::Info
    };

    Builder::new()
        .filter_level(log_level)
        .format_timestamp(None)
        .format_level(false)
        .format_target(false)
        .init();

    let requests = match args.file {
        Some(filename) => file::read_requests(filename)
            .inspect_err(|_| error!("Couldn't read requests"))?,
        None => args
            .mac_addresses
            .into_iter()
            .map(|m| WolRequest {
                ip: args.ip,
                port: args.port,
                mac_addr: m,
            })
            .collect(),
    };

    let mut packets_sent: usize = 0;
    for req in requests {
        info!(
            "Sending magic packet to {}:{} with payload {}",
            req.ip, req.port, req.mac_addr
        );
        if args.dry_run {
            continue;
        }
        match wol::send_wol(req.ip, req.port, req.mac_addr) {
            Err(e) => { 
                error!("{}", e);
                continue;
            }
            Ok(_) => packets_sent += 1,
        }
    }
    info!("Magic packets: <sent={}>", packets_sent);
    Ok(())
}
