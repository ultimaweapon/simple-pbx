use clap::Parser;
use erdp::ErrorDisplay;
use futures::poll;
use std::net::{Ipv6Addr, SocketAddrV6};
use std::num::NonZero;
use std::pin::pin;
use std::process::ExitCode;
use std::task::Poll;
use tokio::net::TcpListener;
use tokio::select;

fn main() -> ExitCode {
    let args = Args::parse();
    let tokio = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build_local(Default::default())
    {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to build Tokio runtime: {}.", e.display());
            return ExitCode::FAILURE;
        }
    };

    tokio.block_on(run(args))
}

async fn run(args: Args) -> ExitCode {
    // Register SIGINT handler to prevent non-graceful shutdown after this.
    let mut exit = pin!(async move {
        let e = match tokio::signal::ctrl_c().await {
            Ok(_) => return ExitCode::SUCCESS,
            Err(e) => e,
        };

        eprintln!("Failed to wait for SIGINT: {}.", e.display());

        ExitCode::FAILURE
    });

    if let Poll::Ready(v) = poll!(exit.as_mut()) {
        return v;
    }

    // Create SIP server.
    let addr = SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, args.port.into(), 0, 0);
    let server = match TcpListener::bind(&addr).await {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to create SIP server on {}: {}.", addr, e.display());
            return ExitCode::FAILURE;
        }
    };

    println!("Listening for SIP connection on {addr}.");

    // Dispatch SIP connections.
    loop {
        let (sock, addr) = select! {
            biased;
            v = exit.as_mut() => break v,
            v = server.accept() => match v {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Failed to accept SIP connection: {}.", e.display());
                    continue;
                },
            }
        };

        println!("New connection from {addr}.");
    }
}

#[derive(Parser)]
struct Args {
    /// Port to listen for SIP.
    #[arg(long, value_name = "PORT", default_value_t = NonZero::new(5060).unwrap())]
    port: NonZero<u16>,
}
