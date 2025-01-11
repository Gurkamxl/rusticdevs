// src/main.rs
// [Previous imports remain the same...]
use clap::Parser;
use colored::*;
use dns_lookup::lookup_addr;
use futures::stream::{self, StreamExt};
use ipnetwork::IpNetwork;
use pnet::datalink;
use std::net::{IpAddr, SocketAddr};
use std::time::Instant;
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

// [Previous struct definitions remain the same...]
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Network to scan (CIDR notation, e.g., 192.168.1.0/24)
    #[arg(short, long)]
    network: String,

    /// Port range to scan (e.g., 1-1024)
    #[arg(short, long, default_value = "1-100")]  // Reduced default port range
    ports: String,

    /// Timeout in milliseconds for each connection attempt
    #[arg(short, long, default_value = "200")]    // Reduced default timeout
    timeout_ms: u64,

    /// Number of concurrent scans
    #[arg(short, long, default_value = "50")]     // Adjusted concurrency
    concurrent: usize,
}

#[derive(Debug)]
struct ScanResult {
    ip: IpAddr,
    hostname: Option<String>,
    open_ports: Vec<(u16, Duration)>,
    mac_address: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Parse network
    let network: IpNetwork = args.network.parse().expect("Invalid network address");

    // Parse port range
    let (start_port, end_port) = parse_port_range(&args.ports);

    println!("{}", "\nNetwork Scanner".bright_green().bold());
    println!("Scanning network: {}", network.to_string().bright_blue());
    println!("Port range: {}-{}", start_port, end_port);
    println!("Timeout: {}ms", args.timeout_ms);
    println!("Concurrent scans: {}\n", args.concurrent);

    let start_time = Instant::now();

    // Create a vector of IP addresses
    let ips: Vec<IpAddr> = network.iter().collect();
    let total_ips = ips.len();
    println!("Total IPs to scan: {}", total_ips);

    // Scan IPs concurrently with progress tracking
    let mut completed = 0;
    let results = stream::iter(ips)
        .map(|ip| {
            let fut = scan_host(ip, start_port, end_port, args.timeout_ms);
            async move {
                let result = fut.await;
                completed += 1;
                print!("\rProgress: {}/{} IPs scanned ({:.1}%)          ", 
                    completed, total_ips, 
                    (completed as f64 / total_ips as f64) * 100.0);
                std::io::Write::flush(&mut std::io::stdout()).unwrap();
                result
            }
        })
        .buffer_unordered(args.concurrent)
        .collect::<Vec<ScanResult>>()
        .await;

    println!("\n"); // New line after progress bar

    // Display results
    let hosts_with_open_ports: Vec<&ScanResult> = results.iter()
        .filter(|r| !r.open_ports.is_empty())
        .collect();

    if hosts_with_open_ports.is_empty() {
        println!("No open ports found on any hosts.");
    } else {
        display_results(&hosts_with_open_ports);
    }

    println!(
        "\nScan completed in {:.2} seconds",
        start_time.elapsed().as_secs_f64()
    );
}

async fn scan_host(
    ip: IpAddr,
    start_port: u16,
    end_port: u16,
    timeout_ms: u64,
) -> ScanResult {
    let mut open_ports = Vec::new();
    let timeout_duration = Duration::from_millis(timeout_ms);

    // Try to get hostname with a simpler approach
    let hostname = tokio::task::spawn_blocking(move || {
        lookup_addr(&ip).ok()
    })
    .await
    .unwrap_or_else(|_| None);

    // Get MAC address (only works on local network)
    let mac_address = get_mac_address(&ip);

    // Scan ports concurrently in smaller batches
    let ports: Vec<u16> = (start_port..=end_port).collect();
    let batch_results = stream::iter(ports)  // Removed 'mut' here
        .map(|port| async move {
            let addr = SocketAddr::new(ip, port);
            let start = Instant::now();
            
            if let Ok(Ok(_)) = timeout(timeout_duration, TcpStream::connect(&addr)).await {
                Some((port, start.elapsed()))
            } else {
                None
            }
        })
        .buffer_unordered(10) // Scan 10 ports at a time
        .collect::<Vec<Option<(u16, Duration)>>>()
        .await;

    open_ports.extend(batch_results.into_iter().filter_map(|x| x));

    ScanResult {
        ip,
        hostname,
        open_ports,
        mac_address,
    }
}

fn get_mac_address(ip: &IpAddr) -> Option<String> {
    if ip.is_ipv4() {
        for interface in datalink::interfaces() {
            if let Some(mac) = interface.mac {
                return Some(mac.to_string());
            }
        }
    }
    None
}

fn parse_port_range(range: &str) -> (u16, u16) {
    let parts: Vec<&str> = range.split('-').collect();
    match parts.len() {
        1 => {
            let port = parts[0].parse().expect("Invalid port");
            (port, port)
        }
        2 => {
            let start = parts[0].parse().expect("Invalid start port");
            let end = parts[1].parse().expect("Invalid end port");
            (start, end)
        }
        _ => panic!("Invalid port range format"),
    }
}

fn display_results(results: &[&ScanResult]) {
    for result in results {
        println!("\n{}", "═".repeat(50));
        println!(
            "Host: {} ({})",
            result.ip.to_string().bright_yellow(),
            result
                .hostname
                .as_ref()
                .map(|h| h.as_str())
                .unwrap_or("Unknown")
                .bright_blue()
        );

        if let Some(mac) = &result.mac_address {
            println!("MAC Address: {}", mac.bright_green());
        }

        println!("\nOpen ports:");
        for (port, duration) in &result.open_ports {
            println!(
                "  Port {:5} - Response time: {:.2}ms",
                port.to_string().bright_green(),
                duration.as_secs_f64() * 1000.0
            );
        }
    }
}
