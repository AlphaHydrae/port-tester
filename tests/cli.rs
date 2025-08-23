use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;
use ureq;

#[test]
fn test_cli_response() {
    // Ask the system for a random open port
    let listener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("Failed to bind to random port");
    let port = listener.local_addr().unwrap().port();
    drop(listener); // Release the port for the test server

    // Start the compiled binary as a subprocess
    let response = "cli-integration-test-response";
    let mut child = Command::new(env!("CARGO_BIN_EXE_port-tester"))
        .arg(response)
        .arg("--port")
        .arg(port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Failed to start port-tester binary");

    // Wait for the server to start
    thread::sleep(Duration::from_millis(500));

    // Make a simple HTTP request using ureq
    let url = format!("http://localhost:{}", port);
    let resp = ureq::get(&url).call();
    match resp {
        Ok(r) => {
            let body = r.into_string().unwrap();
            assert_eq!(body, response);
        }
        Err(e) => {
            panic!("Could not connect to server on port {}: {}", port, e);
        }
    }

    // Kill the server process
    let _ = child.kill();
}
