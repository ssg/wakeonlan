use argh::{EarlyExit, FromArgs};
use core::net::IpAddr;
use env_logger::Builder;
use log::{LevelFilter, error, info};
use macaddr::MacAddr6;
use std::{path::PathBuf, process::ExitCode};

use crate::request::WolRequest;

mod file;
mod request;
mod wol;

#[derive(FromArgs, Debug)]
#[argh(description = "Send Wake on LAN (WoL) magic packets")] // version, about, long_about = None)]
struct Args {
    #[argh(
        option,      
        short = 'i',
        default = "core::net::IpAddr::V4(core::net::Ipv4Addr::BROADCAST)",
        description = "desination IP address. usually a broadcast address."
    )]
    ip: IpAddr,

    #[argh(option, short = 'p', default = "9", description = "destination port number.")]
    port: u16,

    #[argh(
        option,
        short = 'f',        
        description = "file with hardware addresses of wakeable computers. It's a regular text file with MAC addresses, optional IP addresses, and optional port numbers separated with spaces. Lines starting with '#' are comments."
    )]
    file: Option<PathBuf>,

    #[argh(switch, short = 'q', description = "quiet mode.")]
    quiet: bool,

    #[argh(
        switch,
        short = 'n',
        long = "dry-run",        
        description = "print the commands that would be executed but do not execute them."
    )]
    dry_run: bool,

    #[argh(positional, greedy, description = "destination MAC address.")]
    mac_addresses: Vec<MacAddr6>,
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(value) => value,
        Err(value) => return value,
    };
    init_log(&args);

    let dry_run = args.dry_run;
    let Ok(requests) = build_requests(args) else {
        return ExitCode::FAILURE;
    };
    let mut packets_sent: usize = 0;
    for req in requests {
        info!(
            "Sending magic packet to {}:{} with payload {}",
            req.ip, req.port, req.mac_addr
        );
        if dry_run {
            continue;
        }
        if let Err(e) = wol::send_wol(req.ip, req.port, req.mac_addr) { 
            error!("{e}");
            continue;
        }
        packets_sent += 1;
    }
    info!("Magic packets: <sent={packets_sent}>");
    ExitCode::SUCCESS
}

fn parse_args() -> Result<Args, ExitCode> {
    let raw_args : Vec<String> = std::env::args().collect();
    let cmd_name = &raw_args[0];
    let mut rest_args: Vec<&str> = raw_args[1..].iter().map(String::as_str).collect();
    if rest_args.is_empty() {
        rest_args.push("--help");
    }
    let result = Args::from_args(&[cmd_name], &rest_args);
    let Ok(args) = result else {
        return Err(usage(result.unwrap_err()));
    };
    Ok(args)
}

fn usage(e: EarlyExit) -> ExitCode {
    println!("{}", e.output);
    ExitCode::from(2)
}

fn build_requests(args: Args) -> Result<impl Iterator<Item = WolRequest>, ExitCode> {
    let ip = args.ip;
    let port = args.port;

    let result = args
        .mac_addresses
        .into_iter()
        .map(move |mac_addr| WolRequest {
            ip,
            port,
            mac_addr,
        })
        .chain(
            args.file
                .map(|f| file::read_requests(f)
                    .inspect_err(|_| error!("Couldn't read requests")))
                .transpose()
                .map_err(|_| ExitCode::FAILURE)?
                .unwrap_or_default()
        );
    Ok(result)
}

fn init_log(args: &Args) {
    let log_level = match args.quiet {
        true => LevelFilter::Error,
        false => LevelFilter::Info
    };
    
    Builder::new()
        .filter_level(log_level)
        .format_timestamp(None)
        .format_level(false)
        .format_target(false)
        .init();
}
