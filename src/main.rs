use clap::{CommandFactory, Parser};
use thiserror::Error;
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

#[derive(Debug, Error)]
enum AppError {
    #[error("Usage shown")]
    Usage,

    #[error("Couldn't read file")]
    FileReadError,
}

fn main() -> Result<(), AppError> {
    let args = Args::parse();
    init_log(&args);

    if args.mac_addresses.is_empty() && args.file.is_none() {
        return usage();
    }

    let dry_run = args.dry_run;
    let requests = build_requests(args)?;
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
            error!("{}", e);
            continue;
        };
        packets_sent += 1
    }
    info!("Magic packets: <sent={}>", packets_sent);
    Ok(())
}

fn build_requests(args: Args) -> Result<impl Iterator<Item = WolRequest>, AppError> {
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
                .map_err(|_| AppError::FileReadError)?
                .unwrap_or_default()
        );
    Ok(result)
}

fn usage() -> Result<(), AppError> {
    let mut cmd = Args::command();
    let help = cmd.render_long_help();
    println!("{help}");
    Err(AppError::Usage)
}

fn init_log(args: &Args) {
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
    }
