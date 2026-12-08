# SysMon CLI

A lightweight terminal dashboard for monitoring system resources and processes, built with Rust, [Ratatui](https://ratatui.rs/), and [sysinfo](https://docs.rs/sysinfo/).

## Features

- Live overall and per-core CPU usage
- RAM and swap usage, plus usage for a detected disk
- CPU and RAM history chart covering the last 60 seconds
- Process list with CPU and memory usage
- Sort processes by CPU or memory
- Refreshes system data every 500 ms

## Requirements

- A terminal that supports a text-based user interface
- Rust and Cargo, with a toolchain that supports the Rust 2024 edition

## Run

From the repository directory:

```sh
cargo run --release
```

To build without running:

```sh
cargo build --release
```

The executable is created at `target/release/sysmon-cli`.

## Keyboard controls

| Key | Action |
| --- | --- |
| `q` or `Esc` | Quit |
| `j` or `↓` | Select the next process |
| `k` or `↑` | Select the previous process |
| `c` | Sort processes by CPU usage |
| `m` | Sort processes by memory usage |

## Credits

Inspired by and built with guidance from [this video tutorial](https://www.youtube.com/watch?v=U20S5pxTUhU&t=2509s).
