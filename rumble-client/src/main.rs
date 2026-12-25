use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};

use clap::{Parser, Subcommand};
use rumble_proto::{Error as ProtocolError, udp};
use thiserror::Error;
use tokio::{
    net::{UdpSocket, lookup_host},
    time::{Instant, timeout},
};

#[derive(Parser)]
#[command(name = "rumble-client", about = "Async Rust Mumble client tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send a Mumble UDP ping and request extended server information.
    Ping {
        /// Server address in host:port form.
        address: String,
        /// Maximum time to wait for a response, in milliseconds.
        #[arg(long, default_value = "3000")]
        timeout_ms: u64,
    },
}

#[derive(Debug, Error)]
enum ClientError {
    #[error("could not resolve {address}: {source}")]
    Resolve {
        address: String,
        #[source]
        source: io::Error,
    },

    #[error("address {address} resolved to no socket addresses")]
    NoAddresses { address: String },

    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("protocol error: {0}")]
    Protocol(#[from] ProtocolError),

    #[error("ping timed out after {0:?}")]
    Timeout(Duration),

    #[error("UDP send wrote {sent} of {expected} bytes")]
    ShortWrite { sent: usize, expected: usize },
}

#[derive(Debug)]
struct PingOutcome {
    rtt: Duration,
    response: udp::PingResponse,
}

#[tokio::main]
async fn main() -> Result<(), ClientError> {
    let cli = Cli::parse();

    match cli.command {
        Command::Ping {
            address,
            timeout_ms,
        } => {
            let wait = Duration::from_millis(timeout_ms);
            let outcome = ping(&address, wait).await?;
            print_ping_outcome(outcome);
            Ok(())
        }
    }
}

fn print_ping_outcome(outcome: PingOutcome) {
    println!("round-trip: {:.3} ms", outcome.rtt.as_secs_f64() * 1000.0);

    let response = outcome.response;
    let Some(info) = response.server_info() else {
        println!("server extended information: not provided");
        return;
    };

    println!("server version: {}", info.version());
    println!("users: {} / {}", info.user_count(), info.max_user_count());

    println!(
        "max bandwidth per user: {} bit/s",
        info.max_bandwidth_per_user()
    );
}

async fn ping(address: &str, wait: Duration) -> Result<PingOutcome, ClientError> {
    match timeout(wait, ping_inner(address)).await {
        Ok(result) => result,
        Err(_) => Err(ClientError::Timeout(wait)),
    }
}

async fn ping_inner(address: &str) -> Result<PingOutcome, ClientError> {
    let mut addresses = lookup_host(address)
        .await
        .map_err(|source| ClientError::Resolve {
            address: address.to_owned(),
            source,
        })?;
    let server = addresses.next().ok_or_else(|| ClientError::NoAddresses {
        address: address.to_owned(),
    })?;

    let bind_address = match server {
        SocketAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
        SocketAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
    };
    let socket = UdpSocket::bind(bind_address).await?;
    socket.connect(server).await?;

    // MumbleUDP.Ping allows an arbitrary client timestamp and requires the
    // server to echo it; see https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleUDP.proto#L60-L64.
    let timestamp = rand::random::<u64>();
    let request = udp::PingRequest::new(timestamp, true);
    let packet = request.encode()?;

    let started = Instant::now();
    let sent = socket.send(&packet).await?;
    if sent != packet.len() {
        return Err(ClientError::ShortWrite {
            sent,
            expected: packet.len(),
        });
    }

    // One extra byte lets us reject oversized datagrams instead of silently
    // accepting a datagram truncated to the protocol's maximum size.
    let mut buffer = vec![0; udp::MAX_PACKET_SIZE + 1];
    loop {
        let size = socket.recv(&mut buffer).await?;
        let response = udp::PingResponse::decode(&buffer[..size])?;
        if response.timestamp() != timestamp {
            // Ignore stale or unrelated ping responses and keep waiting until
            // the caller's deadline.
            continue;
        }

        return Ok(PingOutcome {
            rtt: started.elapsed(),
            response,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rumble_proto::Version;

    #[tokio::test]
    async fn ping_receives_extended_response() {
        let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let mut buffer = [0; udp::MAX_PACKET_SIZE + 1];
            let (size, peer) = server.recv_from(&mut buffer).await.unwrap();
            let request = udp::PingRequest::decode(&buffer[..size]).unwrap();
            assert!(request.request_extended_information());

            let server_info =
                udp::ServerInfo::new(Version::new(1, 5, 735), 2, 10, 128_000).unwrap();
            let response = udp::PingResponse::new(request.timestamp(), Some(server_info));
            let packet = response.encode().unwrap();
            server.send_to(&packet, peer).await.unwrap();
        });

        let outcome = ping(&address.to_string(), Duration::from_secs(1))
            .await
            .unwrap();
        let info = outcome.response.server_info().unwrap();
        assert_eq!(info.version(), Version::new(1, 5, 735));
        assert_eq!(info.user_count(), 2);
        assert_eq!(info.max_user_count(), 10);
        assert_eq!(info.max_bandwidth_per_user(), 128_000);
        server_task.await.unwrap();
    }

    #[tokio::test]
    async fn ping_times_out_when_no_response_arrives() {
        let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let mut buffer = [0; udp::MAX_PACKET_SIZE + 1];
            server.recv_from(&mut buffer).await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        });

        let error = ping(&address.to_string(), Duration::from_millis(10))
            .await
            .unwrap_err();
        assert!(matches!(error, ClientError::Timeout(_)));
        server_task.await.unwrap();
    }
}
