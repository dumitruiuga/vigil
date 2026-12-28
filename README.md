![Vigil dashboard](docs/screenshots/desktop.png)

# Vigil

Vigil is a real-time system and container monitor for Linux. It reads `/proc`, `/sys` and the Docker API, and shows CPU, memory, GPU, network, disks, temperatures, top processes and containers in one dark dashboard — live, every second, in any browser.

No agents, no database, no JavaScript build step. One Rust binary serves the UI and the API.

## See it work

| Desktop | Mobile |
| --- | --- |
| ![Desktop dashboard](docs/screenshots/desktop.png) | ![Mobile dashboard](docs/screenshots/mobile.png) |

The dashboard updates live over Server-Sent Events. Host metrics refresh every second; Docker stats refresh every 15 seconds; GPU data refreshes every 5 seconds. Switch between English and Romanian with the EN / RO switch in the top bar.

## What Vigil does

- **CPU** — total and per-core load, frequencies, model, load averages.
- **Memory** — used, available, cached, buffers, swap.
- **GPU** — `nvidia-smi` run inside a container that has the GPU mounted: temperature, utilisation, memory, power, clocks, fan. Percentage bars for utilisation, memory, temperature and power, session min/max, and sound alerts at 90°C (hysteresis + cooldown).
- **Network** — per-interface rates and totals.
- **Disks** — mount points, usage, read/write throughput and IOPS.
- **Temperatures** — thermal zones from `/sys/class/thermal`.
- **Processes** — top processes by CPU, with memory usage.
- **Containers** — Docker version, running/total containers, images, per-container CPU, memory, ports, and start/stop/restart actions.
- **Files** — a read-only browser for the host filesystem, with breadcrumbs and navigation. Sensitive paths (`/proc`, `/sys`, `/dev`, `/run`) are blocked.
- **History** — CPU, memory, GPU and network charts over the last 360 samples.

## Installation

### Docker (recommended)

```bash
git clone https://github.com/dumitruiuga/doker-monitor.git
cd doker-monitor
docker compose up -d --build
```

Open `http://localhost:8888`. The compose file mounts `/var/run/docker.sock`, `/proc` and `/sys` (read-only) and runs with `pid: host`, so Vigil sees the host's processes and disks, not the container's.

### Authentication

Set `VIGIL_TOKEN` to protect the UI and API:

```bash
VIGIL_TOKEN=change-me docker compose up -d --build
```

With a token set, every request (UI, `/api/*`, SSE) requires a cookie set by `POST /api/login` with `{"token": "..."}`, or a `Authorization: Bearer <token>` header. Without `VIGIL_TOKEN`, authentication is disabled (a warning is printed at startup).

### Build from source

```bash
cargo build --release
PORT=8888 ./target/release/vigil
```

Requires Rust 1.88+ and a Linux host. The binary embeds the frontend (`static/`) at compile time, so the release binary is self-contained.

### Production (versioned image from GHCR)

Release images are built by GitHub Actions on version tags (`v*`) and published
to `ghcr.io/dumitruiuga/vigil`. Use a pinned version tag — never `latest` in
production — so deploys are reproducible:

```yaml
services:
  vigil:
    image: ghcr.io/dumitruiuga/vigil:v0.1.0
    container_name: vigil
    network_mode: host
    environment:
      - PORT=8888
      - VIGIL_TOKEN=change-me
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - /proc:/proc:ro
      - /sys:/sys:ro
    restart: unless-stopped
    pid: host
```

Run it:

```bash
docker compose up -d
```

To upgrade, change the tag to the next release (e.g. `v0.2.0`) and run
`docker compose up -d` again — Compose pulls the new image and recreates the
container. The `docker-compose.yml` in this repo builds locally instead; use
the YAML above (or a copy of it) for production deployments.

## Usage

1. Open `http://localhost:8888` in any browser.
2. Watch the live dashboard — CPU, memory, GPU, network, disks, temperatures, processes and containers update automatically.
3. Use the **Files** section to browse the host filesystem (read-only).
4. Use **Start / Stop / Restart** on a container to control it through the Docker API.
5. Toggle **EN / RO** in the top bar to switch language.

## How it works

- A background loop collects host metrics every second and publishes them over a broadcast channel.
- A second loop collects Docker info and container stats every 15 seconds and caches the result.
- A third loop collects GPU data every 5 seconds and tracks session min/max.
- `/api/stream` streams snapshots as Server-Sent Events; `/api/snapshot` returns the latest cached snapshot.
- `/api/files` lists directories safely, canonicalising paths and rejecting sensitive mounts.
- `/api/containers/{id}/{action}` starts, stops or restarts a container via the Docker socket.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `8888` | Port the server listens on. |
| `HOST_INTERVAL_SECS` | `1` | Host metrics refresh interval (seconds). |
| `DOCKER_INTERVAL_SECS` | `15` | Docker stats refresh interval (seconds). |
| `GPU_INTERVAL_SECS` | `5` | GPU refresh interval (seconds). |
| `VIGIL_TOKEN` | *(empty)* | Access token. Empty disables authentication. |

## API

| Endpoint | Description |
| --- | --- |
| `GET /` | Dashboard |
| `GET /healthz` | Health check (`ok` once the first snapshot is collected) |
| `POST /api/login` | Set the auth cookie (`{"token": "..."}`) |
| `POST /api/logout` | Clear the auth cookie |
| `GET /api/snapshot` | Latest snapshot (JSON) |
| `GET /api/stream` | Live snapshot stream (SSE) |
| `GET /api/files?path=/` | Directory listing |
| `POST /api/containers/{id}/{action}` | `start`, `stop` or `restart` a container |

## License

Vigil is source-available, free for personal use.
