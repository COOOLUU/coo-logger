# coo-logger

A standard asynchronous logging library for COO Agent projects.

## Features
- Asynchronous logging (non-blocking).
- Dual output: Human-readable (stdout) and JSON (file).
- Rolling daily log files.

## Usage
```rust
let _guard = coo_logger::init_logger("logs", "app-prefix");
tracing::info!("Hello World");
```

## Installation
Currently managed via local path or git.
To install system-wide (headers/libs):
`make install` (Placeholder for C-binding or binary tools)
