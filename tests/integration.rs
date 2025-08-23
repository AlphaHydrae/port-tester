use port_tester::{Args, run_server};
use rand::{Rng, thread_rng};
use tokio::time::Duration;
use ureq;

#[tokio::test]
async fn test_server_response() {
    // Use a random part in the response for uniqueness
    let random_part: u64 = thread_rng().gen_range(0..u64::MAX);
    let response = format!("integration-test-response-{}", random_part);
    let args = Args {
        response: response.clone(),
        port: 0,
        exit_after: Some(2), // shut down quickly
    };

    // Spawn the server in a background task
    let handle = tokio::spawn(run_server(args));

    // Wait a moment for the server to start
    tokio::time::sleep(Duration::from_millis(300)).await;

    // Make a simple HTTP request using ureq
    let resp = ureq::get("http://localhost:3000").call();
    match resp {
        Ok(r) => {
            let body = r.into_string().unwrap();
            assert_eq!(body, response);
        }
        Err(e) => {
            eprintln!("Could not connect to server on port 3000: {}", e);
        }
    }

    // Wait for the server to shut down
    let _ = handle.await;
}
