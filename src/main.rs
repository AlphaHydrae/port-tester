use port_tester::{parse_args, run_server};

#[tokio::main]
async fn main() {
    let args = parse_args(std::env::args());
    run_server(args).await;
}
