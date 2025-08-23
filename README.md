# Port Tester

A minimal HTTP server that responds to any request with a user-provided string.
Useful for testing port accessibility.

## Usage

```sh
# Start server on default port 3000, respond with "Hello, World!"
port-tester

# Test from another terminal
curl http://localhost:3000 # Hello, World!
```

With options:

```sh
# Start server on port 8081, respond with "Test response", exit after 60 seconds
port-tester "Test response" --port 8081 --exit-after 60

# Test from another terminal
curl http://localhost:8081 # Test response
```

## Configuration

| Option       | Description                       | Default | Properties         |
| ------------ | --------------------------------- | ------- | ------------------ |
| --port, -p   | Port to listen on                 | 3000    | `1–65535`          |
| --exit-after | Seconds before automatic shutdown | (none)  | `1–86400` (24 hrs) |
