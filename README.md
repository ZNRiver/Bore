# Bore self-hosted

Bore forwards TCP ports on your VPS to services on the client machine. The
client defines its tunnels in TOML and the VPS listens for authenticated
requests.

## Install

Download the ZIP for your operating system and CPU architecture from
[GitHub Releases](https://github.com/ZNRiver/Bore/releases) or the **Artifacts**
section of a successful [CI run](https://github.com/ZNRiver/Bore/actions).
Extract the ZIP to get `bore` on Linux and macOS or `bore.exe` on Windows.
The Bore executable supports both server and client mode. Choose the build
that matches each machine.

To build from source with Rust and Cargo installed, run:

```sh
cargo build --release --locked
```

The binary is available at `target/release/bore` (`target/release/bore.exe` on
Windows).

## Quick start

### 1. Start the server on your VPS

```sh
./bore
```

Bore listens on `0.0.0.0:7835` and prints a client secret in the server log.
Keep the server running and save the current secret for the client. Each
server restart generates a new secret, so reconnect your clients with the new
value after a restart.

Allow inbound TCP `7835` in the VPS firewall and any cloud firewall in front
of it. Also allow inbound TCP traffic on each `remote_port` you plan to expose.
For example, a dashboard forwarded through VPS port `8080` needs inbound TCP
`7835` and `8080`.

### 2. Configure and start the client

Run this command on the machine hosting your local services. Replace
`203.0.113.10` with your VPS public IP address or hostname, and `YOUR_SECRET`
with the secret printed by the current server process.

```sh
./bore 203.0.113.10 YOUR_SECRET
```

On Windows, run `.\bore.exe 203.0.113.10 YOUR_SECRET` in PowerShell from the
directory where you extracted the executable. If Bore is on your `PATH`, you
can call it as `bore` from any directory.

If `bore.toml` is missing from the current working directory, Bore creates it
from [bore.example.toml](bore.example.toml) and exits. Edit the generated file
to match your services, then run the same command again to start the tunnels.
Keep the client process running while you use the tunnels.

To select a TOML file in a different location, pass `--config` (or `-c`):

```sh
./bore 203.0.113.10 YOUR_SECRET --config /path/to/bore.toml
```

### 3. Connect to the forwarded service

With the dashboard example below, start your dashboard on the client at
`127.0.0.1:3000`. Once the tunnel is running, open `http://203.0.113.10:8080`
from another machine, using your VPS address in place of `203.0.113.10`.

## Ports and firewall rules

| Port | Where | Purpose |
| --- | --- | --- |
| TCP `7835` | VPS | Bore opens this port at startup for client authentication, tunnel registration, and relayed connections. |
| TCP `remote_port` | VPS | Bore opens this port on all IPv4 interfaces after an authenticated client registers the tunnel. It closes when the tunnel disconnects. |
| TCP `local_port` | Client | Your service listens here. Bore connects to it through `127.0.0.1`. |

Choose a unique `remote_port` from `1024` through `65535`, excluding `7835`.
Allow just the ports you use. Bore forwards TCP and uses outbound connections
from the client to the VPS, so the client machine needs no inbound firewall rule
or router port forwarding for Bore.

The shared secret authorizes Bore clients to register and maintain tunnels.
Anyone who can reach a forwarded port can connect to the service behind it.
Bore forwards the service's TCP stream as-is, so use the service's own
authentication and TLS where applicable.

## Example `bore.toml`

```toml
[[tunnels]]
description = "Minecraft Java Server"
local_port = 25565
remote_port = 25565

[[tunnels]]
description = "Development Dashboard"
local_port = 3000
remote_port = 8080

[[tunnels]]
description = "Test API"
local_port = 5000
remote_port = 9000
```

Each `[[tunnels]]` block defines one tunnel. `description` is the label shown
in client logs, `local_port` is the port of your service on the client, and
`remote_port` is the port people connect to on the VPS. Keep at least one
tunnel and remove examples you do not intend to expose.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| The first command created a file and exited | Edit `bore.toml`, then start the client again. |
| The client cannot reach the VPS | Confirm the address and check that the server is running and inbound TCP `7835` is allowed. |
| Authentication fails | Use the secret from the current server process, especially after a restart. |
| A remote port is already in use | Pick an unused `remote_port` on the VPS. Other tunnels can keep running. |
| The tunnel is registered but the service is unreachable | Verify that the VPS firewall allows the chosen `remote_port` and the local service accepts connections on `127.0.0.1:local_port`. |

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
