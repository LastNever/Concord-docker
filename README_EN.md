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

## Deployment Matrix: 3 Environments × 2 Install Methods × 2 Web UI Presets

Before deploying, keep this simple **3-layer model** in mind:

1. **The Web UI has only 2 configuration presets** (they only edit Concord YAML overrides and cannot dynamically grant OS or container network privileges):
   - **LAN Shared Proxy**: enables `allow-lan` + mixed port `7890` and forces TUN off; clients manually configure an HTTP/SOCKS5 proxy.
   - **Transparent Gateway**: enables built-in Rust TUN + `0.0.0.0:53` Fake-IP DNS + anti-loop private route exclusions; LAN devices simply point their Default Gateway & DNS to the gateway IP.
2. **There are 2 installation methods**: **Docker** and **Native Linux (`systemd`)**.
3. **Depending on your machine's role, there are 3 deployment environments** (with different launch parameters and host prerequisites):

| Environment | Target Machine | Method 1: Docker | Method 2: Native Linux (`systemd`) | Host Prerequisites | Web UI Preset |
| --- | --- | --- | --- | --- | --- |
| **Case 1: LAN Shared Proxy** | General NAS / server / VPS (no router changes) | Default bridge [`docker-compose.yml`](docker-compose.yml) (unprivileged, no `/dev/net/tun`) | One-line [`install.sh`](#1-one-line-install--upgrade) | None | **LAN Shared Proxy** |
| **Case 2: Dedicated Machine as Transparent Gateway**<br/>*(No virtual IP / macvlan needed)* | Dedicated soft router / side-router mini-PC / standalone Linux VM (already has its own LAN IP) | [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml) (`network_mode: host` + `NET_ADMIN` + `/dev/net/tun`) | One-line [`install.sh`](#1-one-line-install--upgrade) (`systemd` runs as root with `NET_ADMIN` & `/dev/net/tun`) | Enable host `net.ipv4.ip_forward=1` and ensure host **port 53 is free** | **Transparent Gateway** |
| **Case 3: Shared Host as Transparent Gateway via Virtual IP** | Multi-purpose NAS / Linux host running other services (no conflict with host network or port 53) | [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) (`macvlan` dedicated IP + `NET_ADMIN` + `/dev/net/tun` + isolated in-container `sysctls`) | Not recommended natively (use Docker `macvlan` isolation instead) | Reserve 1 unused static LAN IP and identify host physical NIC | **Transparent Gateway** |

---

## Method 1: Docker Deployment

> **Multi-Arch Images (`linux/amd64` & `linux/arm64`):**
> - Docker Hub: `lastnever/concord-client:latest`
> - GitHub Container Registry: `ghcr.io/lastnever/concord-client:latest`

Pick the Compose template matching your machine's role from the matrix above:

### Case 1: General Machine — LAN Shared Proxy (Default Bridge)

Best for **NAS appliances (ZSpace, Synology, Unraid, TrueNAS), homelab servers, or VPS hosts**: shares the host IP with no privileges and no `/dev/net/tun` required.

**Docker Compose** (see [`docker-compose.yml`](docker-compose.yml) or [`examples/docker-compose.lan-proxy.yml`](examples/docker-compose.lan-proxy.yml)):

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# Edit CONCORD_WEB_SECRET in docker-compose.yml
docker compose up -d
```

```yaml
services:
  concord:
    image: lastnever/concord-client:latest
    container_name: concord
    restart: unless-stopped
    ports:
      - "8080:8080"
      - "7890:7890/tcp"
      - "7890:7890/udp"
    environment:
      TZ: UTC
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

**Or start with Docker CLI**:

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

> **SOCKS5 UDP Note**: Concord allocates a dedicated ephemeral UDP relay socket per RFC 1928 `UDP ASSOCIATE` session. For heavy SOCKS5 UDP workloads (gaming / QUIC), prefer `network_mode: host`.

Open `http://<HOST-IP>:8080`, import a profile, and click **LAN Shared Proxy** (see [Web UI Presets & Client Setup](#web-ui-presets--client-setup)).

### Case 2: Dedicated Soft Router / Side-Router Mini-PC / Standalone Linux VM — Direct Transparent Gateway (`host` Mode)

When the machine **already has its own dedicated LAN IP** (soft router, side-router box, or standalone Linux VM), `network_mode: host` is the cleanest choice — **no `macvlan` virtual IP and no `concord-proxy` needed**.

1. **Prepare two host prerequisites before starting** (`sysctls` cannot be set inside `host`-network containers):
   - **Enable IPv4 forwarding on the host**:
     ```bash
     sudo sysctl -w net.ipv4.ip_forward=1
     echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
     ```
   - **Ensure host port 53 is free**: Transparent Gateway binds `0.0.0.0:53`. Check `sudo ss -tulnp | grep ':53 '` and disable conflicting stub listeners if present (e.g. set `DNSStubListener=no` in `/etc/systemd/resolved.conf` and run `sudo systemctl restart systemd-resolved`).

2. **Launch with [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml)**:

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
      TZ: UTC
      CONCORD_WEB_PORT: "8080"
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

Open `http://<HOST-IP>:8080`, import a profile, and click **Transparent Gateway** (see [Web UI Presets & Client Setup](#web-ui-presets--client-setup)).

### Case 3: Shared NAS / Multi-Purpose Host — Virtual IP Transparent Gateway (`macvlan` Isolation)

Best for **primary NAS appliances or Linux hosts running other services** (Tailscale, reverse proxies, media servers, local DNS): [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) gives the container a dedicated static LAN IP and isolated network namespace with in-container `sysctls`, leaving host networking and port 53 completely untouched.

No manual `docker network create` is needed — edit the **3 marked LAN parameters** (`ipv4_address`, `parent` NIC, `subnet`/`gateway`) and run `docker compose up -d`:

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
      TZ: UTC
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
      parent: eth0                    # (2) Host physical NIC (e.g. eth0 / ens18 / kvmbr0)
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) LAN subnet & main router gateway
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
```

> **Port Changes & IPv6 Outbound**:
> - To change the host Web UI port, edit only the left side of `ports:` (e.g. `"9099:8080"`), keeping container port `8080` unchanged.
> - For permanent IPv6 outbound (fixed ULA + Docker NAT66), uncomment the IPv6 IPAM section under `concord_mgmt` in [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) and enable `network.ipv6: true` in Overrides. Whether to set `dns.ipv6` to `false` or `true` depends on whether your main router keeps LAN IPv6 dual-stack enabled (see [IPv6 Configuration](#preset-2-transparent-gateway)).

Open `http://<HOST-IP>:3030` (or `http://192.168.1.2:8080` from another LAN device), import a profile, and click **Transparent Gateway**.

### Docker & Gateway Troubleshooting

| Symptom | Cause & Fix |
| --- | --- |
| **Host cannot reach macvlan container IP** | Expected Linux `macvlan` host isolation; access via `concord-proxy` (`http://<HOST-IP>:3030`) or from another LAN device. |
| **Web UI shows "Missing TUN Privileges"** | Container was started in unprivileged bridge mode (Case 1). Redeploy with Case 2 (`gateway-host.yml`) or Case 3 (`gateway.yml`). |
| **DNS resolves but no external traffic** | Verify `/dev/net/tun`, `NET_ADMIN`, and `net.ipv4.ip_forward=1`, and inspect **Logs → Core Process Output** to confirm `concord0` TUN creation. |
| **LAN traffic broken or slow** | Ensure your LAN CIDR is included in **Overrides → TUN → `route-exclude-address`** and (in `macvlan` mode) `rp_filter=0` is active. |
| **Use IPv6 proxy nodes without breaking LAN routing** | Choose based on router RA/RDNSS: **(A) LAN IPv6 RA/RDNSS disabled** (gateway-only IPv6 outbound): enable fixed ULA + Docker NAT66 on `concord_mgmt` and `network.ipv6: true`; you can keep `dns.ipv6: false`. **(B) Dual-stack LAN** (devices still hold public IPv6): both `dns.ipv6: true` **and** `fake-ip-filter` entries `geosite:cn` + `geosite:connectivity-check` are required (also enable `network.ipv6: true` if dialing IPv6 nodes). See [IPv6 Configuration](#preset-2-transparent-gateway). |
| **Domestic apps / H5 intermittently fail or time out on dual-stack LAN** | Verify `dns.ipv6: true` is paired with `geosite:cn` and `geosite:connectivity-check` in `fake-ip-filter` (otherwise `AAAA`-only probe and domestic domains return empty). If timeouts persist, try `tcp-concurrent: false` and ensure `default-nameserver` / `nameserver` point to direct domestic DNS (e.g. `223.5.5.5`, `119.29.29.29`). |

---

## Method 2: Native Linux Deployment (`systemd`, No Docker)

Ideal for lightweight VPS hosts, Raspberry Pi, Debian/Ubuntu servers, dedicated soft routers, or standalone Linux VMs without Docker (`x86_64/amd64` and `aarch64/arm64`, `systemd`, glibc ≥ 2.39). Each release archive bundles `concord-webui`, `concord`, `libconcord_tsnet.so`, and MetaCubeX geodata in a single SHA256-verified tarball.

### 1. One-Line Install / Upgrade

```bash
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | sudo bash
```

Optional flags customize port, secret, data directory, or download proxy (re-running upgrades binaries smoothly while preserving `/etc/concord-client/env` and `/var/lib/concord-client/`):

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

### 2. Direct Transparent Gateway on Soft Routers / Standalone Linux VMs (No Virtual IP Needed)

Because `concord-client.service` runs as `root` under `systemd`, it already has `CAP_NET_ADMIN` and access to `/dev/net/tun`:

- **LAN Shared Proxy only (Case 1)**: Open `http://<HOST-IP>:8080` right after installation and click **LAN Shared Proxy**.
- **Dedicated Soft Router / Side-Router / Standalone Linux VM (Case 2)**: No Docker and no `macvlan` virtual IP required — just ensure two host prerequisites:
  1. **Enable IPv4 forwarding**:
     ```bash
     sudo sysctl -w net.ipv4.ip_forward=1
     echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
     ```
  2. **Ensure host port 53 is free**:
     ```bash
     sudo ss -tulnp | grep ':53 '
     ```
     If `systemd-resolved` binds `127.0.0.53:53`, set `DNSStubListener=no` in `/etc/systemd/resolved.conf` and restart `systemd-resolved`.
  Then open the Web UI, import your profile, and click **Transparent Gateway** directly.

> On a shared NAS or multi-purpose host running other services (Case 3), prefer [Docker `macvlan` virtual IP isolation](#case-3-shared-nas--multi-purpose-host--virtual-ip-transparent-gateway-macvlan-isolation) so host port 53 and routing tables stay isolated.

### 3. Service Management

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

### 4. Clean Zero-Residue Uninstall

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

## Web UI Presets & Client Setup

Whether deployed via Docker or native Linux, open the Web UI (`http://<IP>:8080`, or `http://<HOST-IP>:3030` via `concord-proxy` in Docker `macvlan` mode), import a subscription in **Profiles**, and apply one of the **2 Web UI presets** on **Dashboard** or **Overrides** (auto-validated with `concord -t` before hot-reloading):

### Preset 1: LAN Shared Proxy

Clicking **LAN Shared Proxy** enables `allow-lan: true`, `bind-address: "*"`, `mixed-port: 7890`, and **forces TUN off** (safe even when importing desktop subscriptions containing `tun.enable: true`).

Configure clients (assuming proxy host IP `192.168.1.10`):

| Client / Tool | Configuration |
| --- | --- |
| **Windows** | `Settings → Network & internet → Proxy → Manual proxy setup`: Address `192.168.1.10`, Port `7890` |
| **macOS** | `System Settings → Network → Details → Proxies`: enable Web Proxy (HTTP), Secure Web Proxy (HTTPS), and SOCKS Proxy at `192.168.1.10:7890` |
| **Linux / Shell** | `export http_proxy=http://192.168.1.10:7890 https_proxy=http://192.168.1.10:7890 all_proxy=socks5://192.168.1.10:7890` |
| **iOS / Android** | Wi-Fi Details → Configure Proxy → Manual → Server `192.168.1.10`, Port `7890` |
| **Docker Containers** | Pass `HTTP_PROXY=http://192.168.1.10:7890`, `HTTPS_PROXY=http://192.168.1.10:7890`, `NO_PROXY=localhost,127.0.0.1,192.168.0.0/16` |

> **Security**: Never expose port `7890` directly to the public internet. Configure `authentication` (`user:pass`) or `lan-allowed-ips` under **Overrides → Network & Ports** when sharing across untrusted networks.

### Preset 2: Transparent Gateway

In a TUN-capable environment (Case 2 or Case 3), clicking **Transparent Gateway** enables built-in Rust TUN (`concord0`), `0.0.0.0:53` Fake-IP DNS (`append-system: false` + merged `fake-ip-filter`), anti-loop private `route-exclude-address`, and protocol sniffing.

No proxy app is required on LAN devices (assuming gateway IP `192.168.1.2`):

- **Per-device opt-in (recommended for testing)**: Set a static IP on the device (smart TV, PS5/Switch/Xbox, phone, PC) with both **Default Gateway** and **DNS** set to `192.168.1.2`.
- **Whole-LAN routing**: Set your main router's LAN DHCP **Default Gateway** and **Primary DNS** to `192.168.1.2` (keeping `192.168.1.2` outside the DHCP pool).

#### IPv6 Configuration (By LAN Topology)

The default **Transparent Gateway** preset keeps `network.ipv6: false` and `dns.ipv6: false`, and already includes `geosite:cn` and `geosite:connectivity-check` in `fake-ip-filter`. When IPv6 is needed, choose the matching scenario rather than blindly keeping `dns.ipv6: false`:

- **Scenario A: Gateway-only IPv6 outbound, with main-router LAN IPv6 broadcasts (RA/RDNSS) disabled**
  - Enable fixed ULA + Docker NAT66 on `concord_mgmt` (`macvlan` mode) and set `network.ipv6: true` in Overrides; `dns.ipv6` can stay `false`.
- **Scenario B: Main router stays IPv4/IPv6 dual-stack (LAN devices keep public IPv6 addresses, e.g. RA enabled)**
  - **Both settings are required together**: `dns.ipv6: true` **and** `geosite:cn` + `geosite:connectivity-check` in `fake-ip-filter` (built into the `gateway` preset — do not remove them). If the gateway itself also needs IPv6 outbound / IPv6 proxy nodes, enable `network.ipv6: true` as well.
  - **Why**: Dual-stack clients (for example, some Android / ColorOS devices periodically querying `AAAA`-only probe domains such as `conn-service-cn-07/08.allawntech.com`) rely on `AAAA` records for domestic and connectivity-check domains. Enabling `dns.ipv6: true` without `geosite:cn`, or keeping `geosite:cn` while `dns.ipv6: false`, returns empty `AAAA` answers and causes intermittent failures in dual-stack apps/H5 (e.g. JD, Meituan). With both enabled, domestic and probe domains return real `A` + `AAAA`, while overseas domains continue returning `198.18.x.x` Fake-IP with empty `AAAA`.
  - **Troubleshooting**: If some domestic H5 pages or apps still intermittently time out or drop on a dual-stack LAN, set `tcp-concurrent: false` as needed and verify that `default-nameserver` / `nameserver` use direct domestic DNS (e.g. `223.5.5.5`, `119.29.29.29`) rather than a main router that may switch to overseas resolution.

---

## Environment Variables, Ports & Data Directory

### Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `CONCORD_WEB_PORT` | `8080` | Web UI & control plane HTTP port |
| `CONCORD_WEB_SECRET` | *(auto-generated)* | Web UI password; if omitted, generated once, saved to `<DATA_DIR>/state/web_secret`, and printed in startup logs |
| `CONCORD_NO_AUTH` | `false` | Set `true` to disable Web UI login (**trusted isolated LAN only**) |
| `CONCORD_DATA_DIR` | Docker `/data` · Native `/var/lib/concord-client` | Persistent root directory |
| `CONCORD_CORE_ADDR` | `127.0.0.1:9090` | Internal Concord Clash controller address (proxied by Rust control plane) |
| `TZ` | `Asia/Shanghai` | Timezone |

### Ports

| Port | Protocol | Purpose |
| --- | --- | --- |
| `8080` | TCP | Web UI & Control Plane API (`/healthz` for health checks) |
| `7890` | TCP / UDP | Concord Mixed HTTP + SOCKS5 proxy listener |
| `53` | UDP / TCP | Optional LAN DNS listener in Transparent Gateway mode |

### Data Directory Layout

| Path | Contents |
| --- | --- |
| `<DATA_DIR>/concord/` | Concord core runtime home (effective `config.yaml`, provider caches, GeoIP/GeoSite databases, `selected.bin`, `mitm/` CA & modules) |
| `<DATA_DIR>/state/` | Control plane state (`profiles.json`, `profiles/<id>.yaml`, `overrides.json`, `mitm.json`, `web_secret`, `core_secret`) |

---

## Acknowledgements & License

- Core engine: [concord-net/concord](https://github.com/concord-net/concord)
- UI inspiration: [concord-net/FlClash](https://github.com/concord-net/FlClash)

Licensed under **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)**.
