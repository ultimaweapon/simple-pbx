use self::sip::Server;
use clap::Parser;
use erdp::ErrorDisplay;
use futures::poll;
use std::num::NonZero;
use std::pin::pin;
use std::process::ExitCode;
use std::rc::Rc;
use std::task::Poll;
use tokio::select;

mod sip;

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

    // Create proxy server.
    let sip = Rc::default();
    let mut server = match Server::new(&sip, args.port).await {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to create proxy server: {}.", e.display());
            return ExitCode::FAILURE;
        }
    };

    println!("SIP proxy server running on {}.", server.addr());

    // Dispatch SIP requests.
    loop {
        let r = select! {
            biased;
            v = exit.as_mut() => break v,
            v = server.recv() => match v {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Failed to receive SIP request: {}.", e.display());
                    continue;
                },
            }
        };
    }
}

#[derive(Parser)]
struct Args {
    /// Port to start SIP proxy server.
    #[arg(long, value_name = "PORT", default_value_t = NonZero::new(5060).unwrap())]
    port: NonZero<u16>,
}
