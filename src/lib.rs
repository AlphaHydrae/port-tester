use anstream::eprintln;
use anstyle::{AnsiColor, Style};
use axum::{Router, routing::any};
use clap::Parser;
use tokio::net::TcpListener;
use tokio::time::{Duration, sleep};

/// Simple HTTP responder
#[derive(Parser, Debug, PartialEq)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// The response text to return for any HTTP request
    #[arg(default_value = "Hello, World!")]
    pub response: String,

    /// The port to run the server on
    #[arg(short, long, default_value_t = 3000)]
    pub port: u16,

    /// Exit after this many seconds (optional, max: 86400)
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=86400))]
    pub exit_after: Option<u32>,
}

pub fn parse_args<I, T>(args: I) -> Args
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    Args::parse_from(args)
}

pub async fn get_tcp_listener(port: u16) -> (TcpListener, u16) {
    let addr = format!("0.0.0.0:{}", port);
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            let style = Style::new().fg_color(Some(AnsiColor::Red.into())).bold();
            let error_prefix = format!("{style}error:{style:#}");
            if e.kind() == std::io::ErrorKind::AddrInUse {
                eprintln!("{error_prefix} port {port} is already in use.");
                std::process::exit(100);
            } else {
                eprintln!("{error_prefix} failed to bind TCP listener: {e}");
                std::process::exit(101);
            }
        }
    };
    let actual_port = listener
        .local_addr()
        .expect("Failed to get local address")
        .port();
    (listener, actual_port)
}

pub async fn run_server(args: Args) {
    let response_text = args.response.clone();
    let app = Router::new().route(
        "/",
        any({
            let response_text = response_text.clone();
            move || async move { response_text.clone() }
        }),
    );

    let (listener, actual_port) = get_tcp_listener(args.port).await;
    println!("Listening on http://0.0.0.0:{}", actual_port);

    if let Some(secs) = args.exit_after {
        println!("Will shut down in {} seconds", secs);
        let server = axum::serve(listener, app);
        tokio::select! {
            _ = server => {},
            _ = sleep(Duration::from_secs(secs as u64)) => {
                println!("Exiting after {} seconds", secs);
            }
        }
        std::process::exit(0);
    } else {
        axum::serve(listener, app).await.unwrap();
    }
}
