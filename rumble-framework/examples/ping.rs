use std::time::Duration;

use clap::Parser;
use rumble_framework::{Error, PingOutcome, ping};

#[derive(Parser)]
#[command(name = "rumble-ping", about = "Mumble UDP ping client example")]
struct Cli {
    /// Server address in host:port form.
    address: String,

    /// Maximum time to wait for a response, in milliseconds.
    #[arg(long, default_value = "3000")]
    timeout_ms: u64,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cli = Cli::parse();
    let wait = Duration::from_millis(cli.timeout_ms);
    let outcome = ping(&cli.address, wait).await?;
    print_ping_outcome(outcome);
    Ok(())
}

fn print_ping_outcome(outcome: PingOutcome) {
    println!("round-trip: {:.3} ms", outcome.rtt().as_secs_f64() * 1000.0);

    let response = outcome.response();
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
