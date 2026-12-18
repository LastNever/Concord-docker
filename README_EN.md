<div align="center">
  <img src="docs/logo.svg" alt="concord-client" width="420" />
  <p><strong>Headless Docker &amp; Web UI Client for Concord — Built for Servers, NAS &amp; Soft Routers</strong></p>
  <p>High-performance Rust Clash-compatible core <a href="https://github.com/concord-net/concord">concord-net/concord</a> · Go Control Plane · FlClash-Inspired Web UI</p>

  <p>
    <a href="https://github.com/LastNever/concord-client/actions/workflows/ci.yml">
      <img src="https://github.com/LastNever/concord-client/actions/workflows/ci.yml/badge.svg" alt="CI" />
    </a>
    <a href="https://github.com/LastNever/concord-client/actions/workflows/docker-publish.yml">
      <img src="https://github.com/LastNever/concord-client/actions/workflows/docker-publish.yml/badge.svg" alt="Docker Publish" />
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
> - **Built for Headless Environments**: `concord-client` is tailored for **headless Linux servers, NAS appliances (ZSpace, Synology, Unraid, TrueNAS), soft routers, and homelabs**, delivering a single-container proxy and transparent gateway managed via a modern Web UI.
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

- **Ultra-Efficient Rust Proxy Core + Bundled Geodata**: Ships the latest official `concord-net/concord` Linux release (strict `SHA256SUMS` verification, including `libconcord_tsnet.so`) plus pre-bundled `MetaCubeX/meta-rules-dat` (`GeoSite.dat`, `Country.mmdb`, `ASN.mmdb`) provisioned automatically into `/data/concord/` on boot (never overwriting user-updated files), so `GEOSITE`/`GEOIP` subscriptions reload instantly even in restricted networks.
- **Single-Binary Go Control Plane (`concord-webui`)**: Zero-CGO binary embedding the entire React frontend via `//go:embed`. Supervises `concord` with start/stop/restart, synchronous Clash REST reload (surfacing real core errors instead of swallowing them), `SIGHUP` fallback, exponential crash backoff, scheduled subscription auto-updates, and runtime container TUN/`CAP_NET_ADMIN` detection.
- **Safe Config Synthesis & `concord -t` Validation**: Merges upstream profiles with network/port, DNS, TUN, Sniffer, prepend/append custom rules, and MITM overrides without mutating the source subscription. Automatically runs `concord -t` before every apply, rolling back cleanly on validation errors and surfacing structured warnings in the UI.
- **FlClash-Inspired Web UI**: Responsive collapsible sidebar, frosted top status bar, Light/Dark/System themes, and Chinese/English i18n across 9 views: Dashboard, Proxies, Profiles, Overrides, MITM, Connections, Rules (including live `PATCH /rules/disable` toggles & hit counters), Logs, and Settings (backup/restore).
- **Secure Authentication & Isolated Core Secret**: Supports `CONCORD_WEB_SECRET` (or auto-generates a strong random secret on first boot at `/data/state/web_secret`), HttpOnly HMAC session cookies + Bearer tokens, and proxies `/api/clash/*` (HTTP + WebSocket) while injecting an internal core secret so core credentials never reach the browser.
- **Automated Multi-Arch Builds**: GitHub Actions builds and publishes `linux/amd64` and `linux/arm64` images to both Docker Hub and GHCR, with a daily upstream release check.

---

## Architecture

```mermaid
flowchart LR
    Browser["Browser / Mobile Web UI"] -->|HTTP & WS :8080<br/>Cookie / Bearer Auth| Control["Go Control Plane<br/>concord-webui"]
    LAN["LAN Clients / Gateway Traffic"] -->|HTTP/SOCKS5 :7890<br/>or TUN + DNS :53| Core["Concord Rust Core<br/>concord run"]

    subgraph Container["All-in-One concord-client Container (debian:trixie-slim)"]
        Control -->|embedded SPA| UI["React FlClash UI"]
        Control -->|"/api/clash/* Reverse Proxy<br/>Injects Internal Secret"| Core
        Control -->|"concord -t Precheck<br/>SIGHUP Hot Reload"| Core
        Control <--> State[("/data/state/<br/>profiles / overrides / mitm")]
        Core <--> Home[("/data/concord/<br/>config.yaml / geodata / mitm")]
    end
```

---

## Quick Start

### Docker Compose (Recommended — Default LAN Shared Proxy Mode)

> ⚠️ **Important: The two deployment modes require DIFFERENT Docker launch configurations!**
>
> The root `docker-compose.yml` uses a **standard bridge network (sharing the host IP)** and is intended **only for Scenario 1 (LAN Shared HTTP/SOCKS5 Proxy)**.  
> To run **Scenario 2 (Transparent Side-Router Gateway)** where LAN devices point their Gateway/DNS to Concord, you **cannot** simply click a preset inside a default bridge container — you must launch the container with [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) (`macvlan` static LAN IP + `NET_ADMIN` + `/dev/net/tun` + `ip_forward`).

| Aspect | Scenario 1: LAN Shared Proxy (default `docker-compose.yml`) | Scenario 2: Transparent Gateway (`examples/docker-compose.gateway.yml`) |
| --- | --- | --- |
| **Container Network** | Default bridge (or `host`), shares host IP | `macvlan` dedicated static LAN IP (optionally plus a management bridge for host/reverse-proxy UI access) |
| **Privileges & Devices** | Unprivileged; no `/dev/net/tun` required | Requires `cap_add: [NET_ADMIN, NET_BIND_SERVICE]`, `/dev/net/tun`, and `ip_forward`/`rp_filter` sysctls |
| **Client Setup** | Manually set HTTP/SOCKS5 proxy to `<HOST-IP>:7890` | Point client **Default Gateway** & **DNS** to `<CONTAINER-IP>` (no client app needed) |
| **Web UI Preset Effect** | Enables `allow-lan` + `:7890` and **force-disables TUN** (safe with desktop profiles shipping `tun.enable: true`) | Enables built-in Rust TUN + DNS `:53` + `fake-ip` + anti-loop routes (only available in TUN-capable containers) |

> 💡 Web UI presets **only edit Concord's YAML overrides**; they cannot dynamically grant `CAP_NET_ADMIN`, `/dev/net/tun`, or a dedicated LAN IP. When running in a default bridge container, the Web UI automatically detects missing TUN capabilities and disables the Transparent Gateway preset with an explanation.

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# Edit CONCORD_WEB_SECRET in docker-compose.yml
docker compose up -d
```

Open `http://<HOST-IP>:8080` in your browser. On first boot without any profile, Concord starts immediately with a safe built-in default profile so you can configure everything from the Web UI.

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

> **Container Registries:**
> - Docker Hub: `lastnever/concord-client:latest`
> - GHCR: `ghcr.io/lastnever/concord-client:latest`

---

## Environment Variables, Ports & Persistence

| Variable | Default | Description |
| --- | --- | --- |
| `CONCORD_WEB_PORT` | `8080` | Web UI & control plane HTTP port |
| `CONCORD_WEB_SECRET` | *(auto-generated)* | Web UI password; if omitted, generated once, saved to `/data/state/web_secret`, and printed in container logs |
| `CONCORD_NO_AUTH` | `false` | Set `true` to disable Web UI login (**trusted isolated LAN only**) |
| `CONCORD_DATA_DIR` | `/data` | Persistent root directory (`/data/concord` for core home, `/data/state` for control plane metadata) |
| `CONCORD_CORE_ADDR` | `127.0.0.1:9090` | Internal Concord Clash controller address (proxied by Go control plane) |
| `TZ` | `Asia/Shanghai` | Container timezone |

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

### 2. Enable One-Click Preset

Log in at `http://<HOST-IP>:8080`, import your subscription in **Profiles**, then click **LAN Shared Proxy** on **Dashboard** or **Overrides** (`allow-lan: true`, `bind-address: "*"`, `mixed-port: 7890`, TUN off).

### 3. Client Setup (assuming host IP `192.168.1.10`)

- **Windows / macOS / iOS / Android**: Set manual HTTP/HTTPS/SOCKS5 proxy to `192.168.1.10`, port `7890`.
- **Linux / Shell**: `export http_proxy=http://192.168.1.10:7890 https_proxy=http://192.168.1.10:7890 all_proxy=socks5://192.168.1.10:7890`
- **Docker Containers**: Pass `HTTP_PROXY=http://192.168.1.10:7890`, `HTTPS_PROXY=http://192.168.1.10:7890`, and `NO_PROXY=localhost,127.0.0.1,192.168.0.0/16`.
- **Security**: Never expose port `7890` directly to the public internet. Configure `authentication` (`user:pass`) or `lan-allowed-ips` under **Overrides → Network & Ports** when sharing across untrusted networks.

---

## Scenario 2: Transparent Side-Router Gateway (macvlan + TUN)

Ideal for transparent routing of smart TVs, game consoles, phones, and IoT devices using Concord's native Rust TUN stack.

### 1. Deploy with a Single Compose File (Auto-creates macvlan)

See [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml). No manual `docker network create` is needed — adjust the 3 marked LAN parameters (`ipv4_address`, `parent` NIC, `subnet`/`gateway`) and run `docker compose up -d`:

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
      - "3030:${CONCORD_WEB_PORT:-8080}"   # Change left side freely to change host port
      - "7890:7890/tcp"
      - "7890:7890/udp"
    depends_on:
      - concord
    networks:
      - concord_mgmt

networks:
  # Prefixed with `a_` so Docker assigns it as eth0 (default route).
  # Reuse an existing macvlan with `external: true`, or switch to `driver: ipvlan` (ipvlan_mode: l2) if promiscuous mode is unavailable.
  a_concord_lan:
    driver: macvlan
    driver_opts:
      parent: eth0                    # (2) Host physical NIC (e.g. eth0 / kvmbr0)
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) LAN subnet & router gateway
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
    # Optional: Permanent IPv6 outbound via fixed ULA + Docker NAT66 (survives ISP dynamic
    # IPv6 prefix rotation so Concord can always reach IPv6-only / IPv4-blocked proxy nodes;
    # requires Docker `"ipv6": true, "ip6tables": true` + `network.ipv6: true` in Overrides):
    # enable_ipv6: true
    # ipam:
    #   config:
    #     - subnet: 172.16.86.0/24
    #       gateway: 172.16.86.1
    #     - subnet: fd00:16:86::/64
    #       gateway: fd00:16:86::1
```

> **Port Changes**: To change the host port, edit only the left side of `ports:` (e.g. `"9099:8080"`) — `concord-proxy` continues working untouched. If you change `CONCORD_WEB_PORT` (via `.env`) or `mixed-port` (`7890`) in Web UI Overrides, keep the target port in `concord-proxy` in sync.

### 2. Apply the Transparent Gateway Preset

1. Open `http://<HOST-IP>:3030` (or `http://192.168.1.2:8080` from another LAN device) and import a profile.
2. Click **Transparent Gateway** in **Dashboard** or **Overrides**. This automatically configures:
   - Built-in Rust TUN (`concord0`, `auto-route`, `auto-detect-interface`, `strict-route`, `dns-hijack: ["any:53", "tcp://any:53"]`)
   - Anti-loop `route-exclude-address` for all private, CGNAT, and link-local subnets (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `169.254.0.0/16`, `100.64.0.0/10`, `fc00::/7`, `fe80::/10`)
   - DNS listener on `0.0.0.0:53` with `fake-ip`, `append-system: false` (prevents Docker's `127.0.0.11` from looping back into Concord's own fake-ip listener), and built-in `fake-ip-filter`
   - Protocol Sniffer (HTTP / TLS / QUIC)
3. Point individual client devices' **Gateway** and **DNS** to `192.168.1.2`, or configure your main router's DHCP server to hand out `192.168.1.2` as Gateway & DNS (keeping `192.168.1.2` outside the DHCP pool).

### 3. Troubleshooting

- **Host cannot reach `192.168.1.2:8080`**: Standard Linux macvlan host isolation; access the UI from another LAN device or add a host macvlan shim interface.
- **No external connectivity**: Verify `/dev/net/tun` exists on the host, `NET_ADMIN` + `ip_forward=1` are active, and inspect **Logs → Core Process Output**.
- **LAN traffic broken**: Ensure your LAN CIDR is listed under **Overrides → TUN → `route-exclude-address`** and `rp_filter=0` is applied.
- **Home LAN has IPv6 (dialing IPv6 proxy nodes without LAN bypass)**: Decouple outbound from inbound using the **fixed ULA + Docker NAT66** option in `concord_mgmt` above (`enable_ipv6: true`, `fd00:16:86::/64` with Docker `"ipv6": true, "ip6tables": true`) and set `network.ipv6: true` in Overrides — Concord gets permanent IPv6 outbound that automatically tracks your host's dynamic ISP prefix. Meanwhile, keep `dns.ipv6: false` and disable router LAN IPv6 DNS (RDNSS) (or IPv6 on gateway-routed devices) so LAN clients route cleanly via IPv4 Fake-IP while your NAS host keeps native public IPv6.

---

## GitHub Actions CI/CD & Docker Hub Secrets

- **GHCR** (`ghcr.io/lastnever/concord-client`) publishes automatically using `GITHUB_TOKEN`.
- **Docker Hub** (`<DOCKERHUB_USERNAME>/concord-client`) activates automatically when both Repository Secrets are configured under **Settings → Secrets and variables → Actions**:
  - `DOCKERHUB_USERNAME`: Your Docker Hub username
  - `DOCKERHUB_TOKEN`: Docker Hub Access Token (Read & Write)

---

## Local Development & Building

```bash
# Backend tests
cd backend && go test -v -race ./...

# Frontend typecheck & build
cd web && pnpm install && pnpm run build

# Build Docker image locally
docker build -t concord:dev .
```

---

## Acknowledgements & License

- Core engine: [concord-net/concord](https://github.com/concord-net/concord)
- UI inspiration: [concord-net/FlClash](https://github.com/concord-net/FlClash)

Licensed under **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)**.
