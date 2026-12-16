use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

fn get_input(message: &str) -> String {
    let mut input = String::new();

    print!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}
fn scan_port(ip: IpAddr, port: u16) -> bool {
    let address = SocketAddr::new(ip, port);

    match TcpStream::connect_timeout(
        &address,
        Duration::from_millis(700),
    ) {
        Ok(_) => true,
        Err(_) => false,
    }
}
fn port_name(port: u16) -> &'static str {
    match port {
        20 => "FTP Data",
        21 => "FTP",
        22 => "SSH",
        23 => "Telnet",
        25 => "SMTP",
        53 => "DNS",
        80 => "HTTP",
        110 => "POP3",
        143 => "IMAP",
        443 => "HTTPS",
        3306 => "MySQL",
        5432 => "PostgreSQL",
        8080 => "HTTP Alternate",
        _ => "Unknown Service",
    }
}
fn scan_range(ip: IpAddr, start: u16, end: u16) {
    println!("\nStarting network scan...");
    println!("Target: {}", ip);
    println!("Port range: {}-{}", start, end);

    let mut open_count = 0;

    for port in start..=end {
        if scan_port(ip, port) {
            println!(
                "[OPEN] Port: {} | Service: {}",
                port,
                port_name(port)
            );

            open_count += 1;
        }
    }

    println!("\n========== SCAN RESULT ==========");
    println!("Target IP: {}", ip);
    println!("Ports checked: {}", end - start + 1);
    println!("Open ports found: {}", open_count);
    println!("=================================");
}

fn main() {
    loop {
        println!("\n=================================");
        println!("      NETWORK SCANNER");
        println!("=================================");
        println!("1. Scan common ports");
        println!("2. Scan custom port range");
        println!("3. Exit");

        let choice = get_input("\nSelect option: ");

        match choice.as_str() {
            "1" | "2" => {
                let ip_input = get_input("Enter target IP address: ");

                let ip: IpAddr = match ip_input.parse() {
                    Ok(address) => address,
                    Err(_) => {
                        println!("Invalid IP address!");
                        continue;
                    }
                };

                let allowed = match ip {
                    IpAddr::V4(addr) => {
                        addr.is_loopback() || addr.is_private()
                    }
                    IpAddr::V6(addr) => addr.is_loopback(),
                };

                if !allowed {
                    println!(
                        "This lab scanner only permits loopback \
                         and private network addresses."
                    );
                    continue;
                }

                let (start, end): (u16, u16);

                if choice == "1" {
                    start = 1;
                    end = 1024;
                } else {
                    let start_input =
                        get_input("Starting port (1-65535): ");

                    let end_input =
                        get_input("Ending port (1-65535): ");

                    start = match start_input.parse() {
                        Ok(value) if value >= 1 => value,
                        _ => {
                            println!("Invalid starting port!");
                            continue;
                        }
                    };

                    end = match end_input.parse() {
                        Ok(value) if value >= start => value,
                        _ => {
                            println!("Invalid ending port or range!");
                            continue;
                        }
                    };
                }

                scan_range(ip, start, end);
            }

            "3" => {
                println!("Scanner closed. Goodbye!");
                break;
            }

            _ => println!("Invalid selection. Try again."),
        }
    }
}