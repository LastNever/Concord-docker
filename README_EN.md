<div align="center">
  <img src="docs/logo.svg" alt="concord-client" width="420" />
  <p><strong>Full-Stack Rust Headless Client for Concord — Built for Linux Servers, NAS &amp; Soft Routers</strong></p>
  <p>Rust Proxy Core <a href="https://github.com/concord-net/concord">concord-net/concord</a> · Rust Single-Binary Control Plane · FlClash-Inspired Web UI</p>

  <p>
    <a href="https://github.com/LastNever/concord-client/actions/workflows/ci.yml">
      <img src="https://github.com/LastNever/concord-client/actions/workflows/ci.yml/badge.svg" alt="CI" />
    </a>
    <a href="https://github.com/LastNever/concord-client/actions/workflows/docker-publish.yml">
      <img src="https://github.com/LastNever/concord-client/actions/workflows/docker-publish.yml/badge.svg" alt="Release & Docker Publish" />
    </a>
    <a href="https://hub.docker.com/r/lastnever/concord-client">
      <img src="https://img.shields.io/docker/v/lastnever/concord-client?sort=semver&label=Docker%20Hub&logo=docker&color=2496ED" alt="Docker Hub" />
    </a>
    <a href="https://github.com/LastNever/concord-client/pkgs/container/concord-client">
      <img src="https://img.shields.io/badge/GHCR-ghcr.io%2Flastnever%2Fconcord--client-4F6BED?logo=github" alt="GHCR" />
    </a>
    <img src="https://img.shields.io/badge/Arch-amd64%20%7C%20arm64-10B981" alt="Multi-Arch" />
    <a href="https://github.com/concord-net/concord/releases">
      <img src="https://img.shields.io/github/v/release/concord-net/concord?label=Concord%20Core&color=F97316" alt="Concord Core" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-blue.svg" alt="License GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="README.md">简体中文</a> · <strong>English</strong>
  </p>
</div>

---

> **Target Use Cases & Desktop Recommendation**
> - **Built for Headless Environments**: `concord-client` is tailored for **headless Linux servers, NAS appliances (ZSpace, Synology, Unraid, TrueNAS), soft routers, and homelabs**, available as both an **all-in-one Docker image** and a **native Linux systemd package** managed through a modern Web UI.
> - **Desktop & Mobile OS**: On Windows, macOS, desktop Linux, and Android, please use the official companion GUI client **[FlClash (`concord-net/FlClash`)](https://github.com/concord-net/FlClash)** for native desktop/mobile integration.

## Screenshots

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/dashboard-light.jpg" alt="Dashboard - Light Theme" />
      <p align="center"><sub>Dashboard (Light Theme — Live Throughput, Core Lifecycle & One-Click Presets)</sub></p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/dashboard-dark.jpg" alt="Dashboard - Dark Theme" />
      <p align="center"><sub>Dashboard (Dark Theme — Material You Surface Hierarchy)</sub></p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/proxies-light.jpg" alt="Proxies" />
      <p align="center"><sub>Proxies (Policy Groups, Per-Node & Group Latency Tests, Sorting)</sub></p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/mitm-dark.jpg" alt="MITM Modules" />
      <p align="center"><sub>MITM & Modules (Native Surge, Loon, Quantumult X & Stash Management)</sub></p>
    </td>
  </tr>
</table>

---

## Highlights

- **Full-Stack Rust · Ultra-Lightweight**: Pairs the official `concord-net/concord` Rust proxy core (strict `SHA256SUMS` verification, including `libconcord_tsnet.so`) with the single-binary Rust control plane `concord-webui` (embedded React SPA, zero external runtime dependencies, minimal memory footprint).
- **Pre-Bundled Geodata Out of the Box**: Ships official `MetaCubeX/meta-rules-dat` (`GeoSite.dat`, `Country.mmdb`, `ASN.mmdb`) provisioned automatically on boot (never overwriting user-updated databases), so `GEOSITE`/`GEOIP` subscriptions reload instantly even in restricted networks.
- **Resilient Lifecycle & `concord -t` Validation**: Supervises `concord` with start/stop/restart, synchronous Clash REST reload (surfacing real core errors), `SIGHUP` fallback, exponential crash backoff, scheduled subscription refreshes, and runtime TUN/`CAP_NET_ADMIN` detection. Runs `concord -t` before every apply and rolls back cleanly on validation errors.
- **FlClash-Inspired Web UI**: Responsive sidebar, frosted top status bar, Light/Dark/System themes, and Chinese/English i18n across Dashboard, Proxies, Profiles, Overrides, MITM, Connections, Rules (live per-rule toggles & hit counters), Logs, and Settings (backup/restore).
- **Secure Authentication & Isolated Core Secret**: Supports `CONCORD_WEB_SECRET` (or auto-generates a strong random secret on first boot), HttpOnly HMAC session cookies + Bearer tokens, and proxies `/api/clash/*` (HTTP + WebSocket) while injecting an internal core secret so core credentials never reach the browser.
- **Multi-Arch Docker & Native Linux Bundles**: Ready-to-use `linux/amd64` and `linux/arm64` images on Docker Hub and GHCR, plus one-line native Linux install and zero-residue uninstall scripts.

---

## Architecture

```mermaid
flowchart LR
    Browser["Browser / Mobile Web UI"] -->|HTTP & WS :8080<br/>Cookie / Bearer Auth| Control["Rust Control Plane<br/>concord-webui"]
    LAN["LAN Clients / Gateway Traffic"] -->|HTTP/SOCKS5 :7890<br/>or TUN + DNS :53| Core["Concord Rust Core<br/>concord run"]

    subgraph Runtime["concord-client (Docker Container or Linux systemd)"]
        Control -->|embedded SPA| UI["React FlClash UI"]
        Control -->|"/api/clash/* Reverse Proxy<br/>Injects Internal Secret"| Core
        Control -->|"concord -t Precheck<br/>REST / SIGHUP Reload"| Core
        Control <--> State[("state/<br/>profiles / overrides / mitm")]
        Core <--> Home[("concord/<br/>config.yaml / geodata / mitm")]
    end
```

---

## Quick Start (Docker)

### Docker Compose (Default LAN Shared Proxy Mode)

> ⚠️ **Important: Choose the right Docker compose template for your scenario**
>
> The root `docker-compose.yml` runs on a **standard bridge network (sharing the host IP)** and is intended for **Scenario 1 (LAN Shared HTTP/SOCKS5 Proxy)**.  
> To run **Scenario 2 (Transparent Gateway / Side-Router)**, deploy using [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) (`macvlan` dedicated LAN IP for NAS/hosts) or [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml) (`network_mode: host` for dedicated soft routers).

| Aspect | Scenario 1: LAN Shared Proxy (default `docker-compose.yml`) | Scenario 2: Transparent Gateway (`gateway.yml` / `gateway-host.yml`) |
| --- | --- | --- |
| **Container Network** | Default bridge, shares host IP | `macvlan` dedicated static IP (NAS/general hosts) or `network_mode: host` (soft routers) |
| **Privileges & Devices** | Unprivileged; no `/dev/net/tun` required | Requires `cap_add: [NET_ADMIN, NET_RAW, NET_BIND_SERVICE]`, `/dev/net/tun`, and `ip_forward` |
| **Client Setup** | Manually set HTTP/SOCKS5 proxy to `<HOST-IP>:7890` | Point client **Default Gateway** & **DNS** to gateway IP (no client app needed) |
| **Web UI Preset Effect** | Enables `allow-lan` + `:7890` and **force-disables TUN** (safe with desktop subscriptions) | Enables built-in Rust TUN + DNS `:53` + `fake-ip` + anti-loop routes (when TUN-capable) |

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# Edit CONCORD_WEB_SECRET in docker-compose.yml
docker compose up -d
```

Open `http://<HOST-IP>:8080` in your browser. On first boot without any profile, Concord starts immediately with a safe built-in default profile.

### Docker CLI

```bash
docker run -d \
  --name concord \
  --restart unless-stopped \
  -p 8080:8080 \
  -p 7890:7890/tcp \
  -p 7890:7890/udp \
  -e TZ=UTC \
  -e CONCORD_WEB_SECRET=change-me-strong-secret \
  -v $(pwd)/data:/data \
  lastnever/concord-client:latest
```

> **Multi-Arch Images (`linux/amd64` & `linux/arm64`):**
> - Docker Hub: `lastnever/concord-client:latest`
> - GHCR: `ghcr.io/lastnever/concord-client:latest`

---

## Environment Variables, Ports & Persistence

| Variable | Default | Description |
| --- | --- | --- |
| `CONCORD_WEB_PORT` | `8080` | Web UI & control plane HTTP port |
| `CONCORD_WEB_SECRET` | *(auto-generated)* | Web UI password; if omitted, generated once, saved to `<DATA_DIR>/state/web_secret`, and printed in startup logs |
| `CONCORD_NO_AUTH` | `false` | Set `true` to disable Web UI login (**trusted isolated LAN only**) |
| `CONCORD_DATA_DIR` | Docker `/data` · Native `/var/lib/concord-client` | Persistent root directory (`concord/` for core home, `state/` for control plane metadata) |
| `CONCORD_CORE_ADDR` | `127.0.0.1:9090` | Internal Concord Clash controller address (proxied by Rust control plane) |
| `TZ` | `Asia/Shanghai` | Timezone |

| Port | Protocol | Purpose |
| --- | --- | --- |
| `8080` | TCP | Web UI & Control Plane API (`/healthz` for health checks) |
| `7890` | TCP / UDP | Concord Mixed HTTP + SOCKS5 proxy listener |
| `53` | UDP / TCP | Optional DNS listener in Transparent Gateway mode |

---

## Scenario 1: LAN Shared HTTP / SOCKS5 Proxy

Ideal for NAS devices, homelabs, or Linux servers where LAN clients explicitly configure an HTTP/SOCKS5 proxy without modifying router routes.

### 1. Deploy

See [`examples/docker-compose.lan-proxy.yml`](examples/docker-compose.lan-proxy.yml):

```yaml
services:
  concord:
    image: lastnever/concord-client:latest
    container_name: concord-lan-proxy
    restart: unless-stopped
    ports:
      - "8080:8080"
      - "7890:7890/tcp"
      - "7890:7890/udp"
    environment:
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

> **SOCKS5 UDP Note**: Concord allocates a dedicated ephemeral UDP relay socket per `UDP ASSOCIATE` session. For heavy SOCKS5 UDP workloads, prefer `network_mode: host`.

### 2. Enable One-Click Preset & Configure Clients

1. Log in at `http://<HOST-IP>:8080`, import your subscription in **Profiles**, then click **LAN Shared Proxy** on **Dashboard** or **Overrides** (`allow-lan: true`, `bind-address: "*"`, `mixed-port: 7890`, TUN forced off).
2. Configure clients (assuming host IP `192.168.1.10`):
   - **Windows / macOS / iOS / Android**: Set manual HTTP/HTTPS/SOCKS5 proxy to `192.168.1.10`, port `7890`.
   - **Linux / Shell**: `export http_proxy=http://192.168.1.10:7890 https_proxy=http://192.168.1.10:7890 all_proxy=socks5://192.168.1.10:7890`
   - **Docker Containers**: Pass `HTTP_PROXY=http://192.168.1.10:7890`, `HTTPS_PROXY=http://192.168.1.10:7890`, and `NO_PROXY=localhost,127.0.0.1,192.168.0.0/16`.
   - **Security**: Never expose port `7890` directly to the public internet. Configure `authentication` (`user:pass`) or `lan-allowed-ips` under **Overrides → Network & Ports** when sharing across untrusted networks.

---

## Scenario 2: Transparent Side-Router Gateway

Ideal for transparent routing of smart TVs, game consoles, phones, and IoT devices using Concord's native Rust TUN stack. Choose the mode that matches your host:

### Option A: NAS / General LAN Host (`macvlan` Dedicated IP, Isolated from Host)

Best for NAS appliances or multi-purpose Linux hosts running other services (Tailscale, reverse proxies, media servers): the container gets its own static LAN IP and network namespace without touching the host's port 53 or routing table.

See [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml). Adjust the 3 marked LAN parameters (`ipv4_address`, `parent` NIC, `subnet`/`gateway`) and run `docker compose up -d`:

```yaml
services:
  concord:
    image: lastnever/concord-client:latest
    container_name: concord-gateway
    restart: unless-stopped
    cap_add:
      - NET_ADMIN
      - NET_RAW
      - NET_BIND_SERVICE
    devices:
      - /dev/net/tun:/dev/net/tun
    sysctls:
      net.ipv4.ip_forward: 1
      net.ipv4.conf.all.forwarding: 1
      net.ipv4.conf.all.rp_filter: 0
      net.ipv4.conf.default.rp_filter: 0
      net.ipv4.conf.all.send_redirects: 0
      net.ipv4.conf.default.send_redirects: 0
    environment:
      TZ: Asia/Shanghai
      CONCORD_WEB_SECRET: change-me-strong-secret
      CONCORD_WEB_PORT: "${CONCORD_WEB_PORT:-8080}"
    volumes:
      - ./data:/data
    networks:
      a_concord_lan:
        ipv4_address: 192.168.1.2     # (1) Unused static IP on your LAN
      concord_mgmt: {}

  # Optional (~3 MB RAM): exposes Web UI (:3030) and Mixed Proxy (:7890) on the host IP
  # so the host itself and Tailscale clients bypass Linux macvlan host isolation.
  concord-proxy:
    image: alpine/socat:latest
    container_name: concord-proxy
    restart: unless-stopped
    entrypoint: ["/bin/sh", "-c"]
    command:
      - |
        socat TCP-LISTEN:7890,fork,reuseaddr TCP:concord:7890 &
        socat UDP-LISTEN:7890,fork,reuseaddr UDP:concord:7890 &
        exec socat TCP-LISTEN:${CONCORD_WEB_PORT:-8080},fork,reuseaddr TCP:concord:${CONCORD_WEB_PORT:-8080}
    ports:
      - "3030:${CONCORD_WEB_PORT:-8080}"
      - "7890:7890/tcp"
      - "7890:7890/udp"
    depends_on:
      - concord
    networks:
      - concord_mgmt

networks:
  a_concord_lan:
    driver: macvlan                   # Switch to ipvlan (ipvlan_mode: l2) if promiscuous mode is blocked
    driver_opts:
      parent: eth0                    # (2) Host physical NIC (e.g. eth0 / kvmbr0)
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) LAN subnet & router gateway
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
```

> **Port Changes & IPv6 Outbound**: To change the host Web UI port, edit only the left side of `ports:` (e.g. `"9099:8080"`). For permanent IPv6 outbound (fixed ULA + Docker NAT66), uncomment the IPv6 IPAM section under `concord_mgmt` in [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml).

### Option B: Dedicated Soft Router / Side-Router Host (`network_mode: host`)

If your Linux machine is **already your LAN gateway or a dedicated side-router box**, use `network_mode: host` directly — no `macvlan` virtual IP and no `concord-proxy` needed.

See [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml):

```yaml
services:
  concord:
    image: lastnever/concord-client:latest
    container_name: concord-gateway-host
    restart: unless-stopped
    network_mode: host
    cap_add:
      - NET_ADMIN
      - NET_RAW
      - NET_BIND_SERVICE
    devices:
      - /dev/net/tun:/dev/net/tun
    environment:
      TZ: Asia/Shanghai
      CONCORD_WEB_PORT: "8080"
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

Before starting on the soft router host:
1. **Enable IPv4 forwarding on the host** (`sysctls` cannot be set on `host`-network containers):
   ```bash
   sudo sysctl -w net.ipv4.ip_forward=1
   echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
   ```
2. **Avoid port 53 conflicts**: Transparent Gateway binds `0.0.0.0:53`. Check `sudo ss -tulnp | grep ':53 '` and free port 53 if occupied (e.g. set `DNSStubListener=no` in `/etc/systemd/resolved.conf` and restart `systemd-resolved`).

### Apply the Transparent Gateway Preset & Route Clients

1. Open Web UI (Option A: `http://<HOST-IP>:3030` or `http://192.168.1.2:8080`; Option B: `http://<ROUTER-IP>:8080`) and import a profile.
2. Click **Transparent Gateway** in **Dashboard** or **Overrides** to enable Rust TUN (`concord0`), anti-loop private/CGNAT `route-exclude-address`, port 53 `fake-ip` DNS (`append-system: false` + `fake-ip-filter`), and protocol sniffing.
3. Point individual clients' **Default Gateway** and **DNS** to the gateway IP, or distribute it via your main router's LAN DHCP (keeping the gateway IP outside the DHCP pool).

### Troubleshooting

- **Host cannot reach macvlan IP**: Expected Linux macvlan isolation; access via `concord-proxy` (`http://<HOST-IP>:3030`) or from another LAN device.
- **DNS resolves but no external traffic**: Verify `/dev/net/tun`, `NET_ADMIN`, and `net.ipv4.ip_forward=1`, and inspect **Logs → Core Process Output**.
- **LAN traffic broken**: Ensure your LAN CIDR is included in **Overrides → TUN → `route-exclude-address`** and (for Option A) `rp_filter=0` is set.
- **IPv6 LAN + IPv6 proxy nodes**: In Option A, enable fixed ULA + Docker NAT66 on `concord_mgmt` with `network.ipv6: true`, while keeping `dns.ipv6: false` and disabling router LAN RDNSS so clients route cleanly over IPv4 Fake-IP while Concord can still dial IPv6 proxy nodes.

---

## Scenario 3: Native Linux Deployment (systemd, No Docker)

Ideal for lightweight Linux servers, Raspberry Pi, or soft routers without Docker (`x86_64/amd64` and `aarch64/arm64`, `systemd`, glibc ≥ 2.39). Each release tarball bundles `concord-webui`, `concord`, `libconcord_tsnet.so`, and MetaCubeX geodata in a single SHA256-verified archive.

### 1. One-Line Install / Upgrade

```bash
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | sudo bash
```

Optional flags let you customize port, secret, data directory, or download proxy (re-running upgrades binaries while preserving `/etc/concord-client/env` and `/var/lib/concord-client/`):

```bash
# Custom port and Web UI secret
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | \
  sudo bash -s -- --port 8080 --secret "your-strong-secret"

# Download through an HTTP/SOCKS5 proxy
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | \
  sudo bash -s -- --proxy http://127.0.0.1:7890
```

Installed layout (clean & self-contained):
- Binaries & assets: `/usr/local/bin/concord-webui`, `/usr/local/bin/concord`, `/usr/local/lib/concord-client/`, `/usr/local/share/concord-client/geodata/`
- Environment config: `/etc/concord-client/env` (mode `600`)
- Persistent data: `/var/lib/concord-client/` (`state/` and `concord/`)
- systemd unit: `/etc/systemd/system/concord-client.service`

### 2. Service Management

```bash
# Check status
sudo systemctl status concord-client

# Restart / stop
sudo systemctl restart concord-client
sudo systemctl stop concord-client

# Follow live logs
sudo journalctl -u concord-client -f

# Read auto-generated secret (when --secret was not specified)
sudo cat /var/lib/concord-client/state/web_secret

# Edit configuration and reload
sudo nano /etc/concord-client/env
sudo systemctl restart concord-client
```

### 3. Clean Zero-Residue Uninstall

Stops the service and child processes, removes the systemd unit, binaries, libraries, shared geodata, config, and data directory, then verifies zero leftovers:

```bash
# Option 1: Installed local command
sudo concord-client-uninstall

# Keep config & data (/etc/concord-client and /var/lib/concord-client)
sudo concord-client-uninstall --keep-data

# Option 2: Remote one-liner
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/uninstall.sh | sudo bash
```

---

## Acknowledgements & License

- Core engine: [concord-net/concord](https://github.com/concord-net/concord)
- UI inspiration: [concord-net/FlClash](https://github.com/concord-net/FlClash)

Licensed under **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)**.
