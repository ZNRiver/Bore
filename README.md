# Bore self-hosted

Bore forwards TCP ports on your VPS to services on the client machine. The
client defines its tunnels in TOML and the VPS listens for authenticated
requests.

## Build

```sh
cargo build --release --locked
```

The binary is available at `target/release/bore` (`bore.exe` on Windows).

## VPS

```sh
bore
```

Bore prints a newly generated client secret each time the server starts. The
control listener uses TCP port 7835. Allow that port and the desired remote TCP
ports through the VPS firewall. The server binds a remote port when an
authenticated client requests it.

## Client

Copy [bore.example.toml](bore.example.toml) to `bore.toml`. Each tunnel defines
a description, a local port on the client, and a remote port on the VPS.

```sh
bore 203.0.113.10 YOUR_SECRET
bore 203.0.113.10 YOUR_SECRET --config /path/to/bore.toml
```

Use the IP address or DNS name of your VPS and the secret printed by its current
server process. Each remote port forwards to the configured port on
`127.0.0.1`. The client logs each description and keeps available tunnels
running if a different port is already occupied. Remote ports range from 1024
through 65535, excluding control port 7835.

Based on [ekzhang/bore](https://github.com/ekzhang/bore), under the [MIT license](LICENSE).
