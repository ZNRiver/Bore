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

If the client configuration is missing, Bore creates it from
[bore.example.toml](bore.example.toml) and exits. Edit the generated file and run
the same command again to connect. Each tunnel defines a description, a local
port on the client, and a remote port on the VPS.

```sh
bore 203.0.113.10 YOUR_SECRET
bore 203.0.113.10 YOUR_SECRET --config /path/to/bore.toml
```

Use the IP address or DNS name of your VPS and the secret printed by its current
server process. Each remote port forwards to the configured port on
`127.0.0.1`. The client logs each description and keeps available tunnels
running if a different port is already occupied. Remote ports range from 1024
through 65535, excluding control port 7835.

## GitHub Actions

On branch pushes and pull requests, CI checks formatting, runs the test suite
on Linux, and compiles release binaries for all 11 Linux, macOS, and Windows
targets. The **Artifacts** section of each CI run contains one `bore-<target>.zip`
per target. Extract it once to get `bore` (Linux and macOS) or `bore.exe`
(Windows) alongside the MIT license.

To publish a release, open **Actions → Release → Run workflow**, select a branch,
and enter a version such as `0.6.0` or `v0.6.0`. Both inputs use the tag `v0.6.0`.
If the tag exists, the workflow builds its commit. Otherwise, GitHub creates the
tag at the commit selected when the workflow was started.

The release workflow runs CI for the 11 targets in the
[official Bore release](https://github.com/ekzhang/bore/releases/tag/v0.6.0).
Once all builds succeed, the workflow publishes the archives to the tagged
GitHub Release. Archive names follow `bore-<tag>-<target>.zip`. GitHub reports
a SHA-256 digest for each uploaded archive.

Based on [ekzhang/bore](https://github.com/ekzhang/bore), under the [MIT license](LICENSE).
