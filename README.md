# Port Tester

A minimal HTTP server that responds to any request with a user-provided string.
Useful for testing port accessibility.

[![build](https://github.com/AlphaHydrae/port-tester/actions/workflows/build.yml/badge.svg)](https://github.com/AlphaHydrae/port-tester/actions/workflows/build.yml)
[![MIT License](https://img.shields.io/static/v1?label=license&message=MIT&color=informational)](https://opensource.org/licenses/MIT)

## Usage

```sh
# Start server on default port 3000
port-tester

# Test from another terminal
curl http://localhost:3000 # Hello, World!
```

With options:

```sh
# Start server on port 8081, exit after 60 seconds
port-tester "Test response" --port 8081 --exit-after 60

# Test from another terminal
curl http://localhost:8081 # Test response
```

## Installation

Download the [latest release
here](https://github.com/AlphaHydrae/port-tester/releases).

## Configuration

| Option                   | Description                       | Default  | Properties         |
| ------------------------ | --------------------------------- | -------- | ------------------ |
| `--port, -p <port>`      | Port to listen on                 | `3000`   | `1–65535`          |
| `--exit-after <seconds>` | Seconds before automatic shutdown | _(none)_ | `1–86400` (24 hrs) |

## Credits

GitHub Copilot did ~~pretty much all~~ most of the work.
