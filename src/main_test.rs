#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_args_defaults() {
        // Simulate no arguments
        let args = Args::parse_from(["port-tester"]);
        assert_eq!(args.response, "Hello, World!");
        assert_eq!(args.port, 3000);
        assert_eq!(args.exit_after, None);
    }

    #[test]
    fn test_parse_args_custom() {
        let args = Args::parse_from([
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
        // Port 0 should result in a valid port assigned by OS
        assert!(port > 0 && port <= 65535);
        drop(listener); // Close listener
    }
}
