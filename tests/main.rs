use port_tester::{get_tcp_listener, parse_args};

#[test]
fn test_parse_args_defaults() {
    let args = parse_args(["port-tester"]);
    assert_eq!(args.response, "Hello, World!");
    assert_eq!(args.port, 3000);
    assert_eq!(args.exit_after, None);
}

#[test]
fn test_parse_args_custom() {
    let args = parse_args([
        "port-tester",
        "Custom response",
        "--port",
        "8080",
        "--exit-after",
        "42",
    ]);
    assert_eq!(args.response, "Custom response");
    assert_eq!(args.port, 8080);
    assert_eq!(args.exit_after, Some(42));
}

#[tokio::test]
async fn test_tcp_listener_binding() {
    let (listener, port) = get_tcp_listener(0).await;
    assert!(port > 0);
    drop(listener);
}

#[tokio::test]
async fn test_tcp_listener_specific_port() {
    // Use a port that is unlikely to be in use
    let test_port = 54321;
    let (listener, port) = get_tcp_listener(test_port).await;
    assert_eq!(port, test_port);
    drop(listener);
}
