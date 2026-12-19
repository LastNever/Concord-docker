<div align="center">
  <img src="docs/logo.svg" alt="concord-client" width="420" />
  <p><strong>专为无图形界面的 Linux 服务器、NAS 与软路由打造的 Concord 全栈 Rust 客户端</strong></p>
  <p>Rust 代理核心 <a href="https://github.com/concord-net/concord">concord-net/concord</a> · Rust 单二进制控制面 · 仿 FlClash 现代 Web UI</p>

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
    <strong>简体中文</strong> · <a href="README_EN.md">English</a>
  </p>
</div>

---

> **项目定位与客户端选择建议**
> - **适用场景**：`concord-client` 专为**无图形界面的 Linux 服务器、NAS（极空间 / 群晖 / 飞牛 / Unraid）、软路由及家庭实验室**设计，支持 **Docker 单容器** 与 **Linux 原生 systemd** 两种安装途径，通过现代 Web UI 提供完整的局域网共享代理与透明网关能力。
> - **桌面与移动端**：Windows、macOS、Linux 桌面系统及 Android 手机，请优先使用 Concord 官方配套图形客户端 **[FlClash (`concord-net/FlClash`)](https://github.com/concord-net/FlClash)**，具备原生系统代理、托盘与移动 VPN 集成体验。

## 界面预览

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/dashboard-light.jpg" alt="仪表盘 - 浅色主题" />
      <p align="center"><sub>仪表盘（浅色主题 · 实时吞吐 / 核心状态 / 一键网络场景）</sub></p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/dashboard-dark.jpg" alt="仪表盘 - 深色主题" />
      <p align="center"><sub>仪表盘（深色主题 · Material You 柔和层级）</sub></p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/proxies-light.jpg" alt="代理策略组与节点" />
      <p align="center"><sub>代理节点（策略组切换 / 单节点与全组测速 / 延迟排序）</sub></p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/mitm-dark.jpg" alt="MITM 模块管理" />
      <p align="center"><sub>MITM 与模块（Surge / Loon / QX / Stash 可视化管理）</sub></p>
    </td>
  </tr>
</table>

---

## 核心特性

- **全栈 Rust · 极致轻量**：Rust 代理核心（内置官方 `concord-net/concord` 最新 Release 及 `libconcord_tsnet.so`，严格 SHA256 校验）+ Rust 单二进制控制面 `concord-webui`（内嵌前端 SPA，零外部运行时依赖，低内存占用）。
- **预置 Geodata 开箱即用**：内置官方 `MetaCubeX/meta-rules-dat`（`GeoSite.dat`、`Country.mmdb`、`ASN.mmdb`），首次启动自动补齐到运行目录（不覆盖已有文件），受限网络环境导入 `GEOSITE`/`GEOIP` 订阅也能秒级生效。
- **可靠的生命周期与配置体检**：控制面统一管理 Concord 子进程启停、同步 REST API 热重载（透传真实核心错误）与 `SIGHUP` 回退、异常崩溃指数退避重启、定时订阅更新及 TUN/`NET_ADMIN` 能力探测；每次应用前自动执行 `concord -t` 预检，校验失败自动回滚并展示结构化警告。
- **仿 FlClash 现代 Web UI**：响应式导航 + 顶部毛玻璃状态条、浅色/深色/跟随系统主题、中英双语切换，覆盖仪表盘、代理、配置、覆写、MITM、连接、规则（支持单条启停与命中统计）、实时日志与一键备份恢复。
- **安全隔离鉴权**：支持 `CONCORD_WEB_SECRET`（未设时首次随机生成高强度密码并落盘保存）、HttpOnly 签名 Cookie + Bearer Token，并反向代理 `/api/clash/*`（HTTP + WebSocket），自动注入内部 core secret，前端永不暴露核心密钥。
- **双架构全形态分发**：同时提供 `linux/amd64` 与 `linux/arm64` Docker 镜像（Docker Hub 与 GHCR 同步）以及 Linux 原生单包一键安装与零残留卸载脚本。

---

## 系统架构

```mermaid
flowchart LR
    Browser["浏览器 / 手机 Web UI"] -->|HTTP & WS :8080<br/>Cookie / Bearer Auth| Control["Rust 控制面<br/>concord-webui"]
    LAN["局域网设备 / 网关流量"] -->|HTTP/SOCKS5 :7890<br/>或 TUN + DNS :53| Core["Concord Rust 核心<br/>concord run"]

    subgraph Runtime["concord-client（Docker 单容器 或 Linux systemd）"]
        Control -->|embedded SPA| UI["React FlClash UI"]
        Control -->|"/api/clash/* 反代<br/>自动注入内部 Secret"| Core
        Control -->|"concord -t 预检<br/>REST / SIGHUP 热重载"| Core
        Control <--> State[("state/<br/>profiles / overrides / mitm")]
        Core <--> Home[("concord/<br/>config.yaml / geodata / mitm")]
    end
```

---

## 部署选型总览：3 种环境情况 × 2 种安装途径 × 2 种面板预设

开始部署前，只需先厘清以下 **3 个层次**：

1. **Web 面板只有 2 种配置预设**（仅修改 Concord 配置覆写，无法动态授予系统或容器网络特权）：
   - **「局域网共享代理」**：开启 `allow-lan` + `7890` 混合端口并强制关闭 TUN，终端手动配置 HTTP/SOCKS5 代理。
   - **「旁路由透明网关」**：启用内置 Rust TUN + `0.0.0.0:53` Fake-IP DNS + 防环路私网路由排除，终端只需将默认网关与 DNS 指向网关 IP。
2. **安装途径有 2 种**：**Docker** 与 **Linux 原生（systemd）**。
3. **根据你的设备角色，共有 3 种部署环境情况**（启动参数与前置条件不同）：

| 环境情况 | 适用设备 | 途径一：Docker 启动方式 | 途径二：Linux 原生（systemd） | 宿主机前置条件 | Web 面板点击预设 |
| --- | --- | --- | --- | --- | --- |
| **情况 1：局域网共享代理** | 普通 NAS / 服务器 / VPS（不改路由器拓扑） | 默认桥接 [`docker-compose.yml`](docker-compose.yml)（无需特权、无需 `/dev/net/tun`） | [`install.sh`](#1-一键安装--升级) 一键安装 | 无 | **局域网共享代理** |
| **情况 2：独立设备直接做透明网关**<br/>*(无需虚拟 IP / macvlan)* | 独立软路由 / 专用旁路由小主机 / 独立 Linux 虚拟机（本身已有独立局域网 IP） | [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml)（`network_mode: host` + `NET_ADMIN` + `/dev/net/tun`） | [`install.sh`](#1-一键安装--升级) 一键安装（systemd 以 root 运行，天生具备 `NET_ADMIN` 与 `/dev/net/tun`） | 宿主机开启 `net.ipv4.ip_forward=1`，并确保宿主机 **53 端口未被占用** | **旁路由透明网关** |
| **情况 3：共用主机用虚拟 IP 做透明网关** | 主力 NAS / 同时跑其他服务的 Linux 主机（不干扰宿主机网络与 53 端口） | [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml)（`macvlan` 独立虚拟 IP + `NET_ADMIN` + `/dev/net/tun` + 容器内 `sysctls` 隔离） | 不推荐原生直装（请用左侧 Docker `macvlan` 隔离） | 规划 1 个局域网空闲静态 IP 与宿主机物理网卡名 | **旁路由透明网关** |

---

## 途径一：Docker 部署

> **多架构镜像地址（`linux/amd64` & `linux/arm64`，任选其一）：**
> - Docker Hub：`lastnever/concord-client:latest`
> - GitHub Container Registry：`ghcr.io/lastnever/concord-client:latest`

请对照上表，选择符合你设备角色的 Compose 模板启动容器：

### 情况 1：普通设备 — 局域网共享代理（默认桥接）

适合 **NAS（极空间 / 群晖 / 飞牛 / Unraid）、家庭服务器或 VPS**：与宿主机共享 IP，无需任何特权与 `/dev/net/tun`，不改动路由器拓扑。

**Docker Compose**（完整模板见根目录 [`docker-compose.yml`](docker-compose.yml) 或 [`examples/docker-compose.lan-proxy.yml`](examples/docker-compose.lan-proxy.yml)）：

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# 编辑 docker-compose.yml 设置 CONCORD_WEB_SECRET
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
      TZ: Asia/Shanghai
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

**或使用 Docker CLI 直接启动**：

```bash
docker run -d \
  --name concord \
  --restart unless-stopped \
  -p 8080:8080 \
  -p 7890:7890/tcp \
  -p 7890:7890/udp \
  -e TZ=Asia/Shanghai \
  -e CONCORD_WEB_SECRET=change-me-strong-secret \
  -v $(pwd)/data:/data \
  lastnever/concord-client:latest
```

> **SOCKS5 UDP 提示**：Concord 严格遵循 RFC 1928，每个 SOCKS5 `UDP ASSOCIATE` 会动态分配临时 UDP 端口。如果局域网客户端有大量 SOCKS5 UDP 流量（如游戏 / QUIC），建议改用 `network_mode: host` 避免单端口 NAT 映射限制。

启动后访问 `http://<宿主机IP>:8080`，导入订阅并在面板点击 **「局域网共享代理」**（详见 [Web UI 预设与终端接入](#web-ui-预设与终端接入)）。

### 情况 2：独立软路由 / 专用旁路由 / 独立 Linux 虚拟机 — 直接做透明网关（`host` 模式）

如果你的设备**本身就拥有独立局域网 IP**（例如软路由、专用旁路由小主机或独立 Linux 虚拟机），直接使用 Docker `network_mode: host` 最简洁高效——**不需要配置 `macvlan` 虚拟 IP，也不需要 `concord-proxy`**。

1. **先在宿主机完成两项前置检查**（`host` 模式容器无法通过 Compose `sysctls` 修改宿主机内核参数）：
   - **开启宿主机 IPv4 转发**：
     ```bash
     sudo sysctl -w net.ipv4.ip_forward=1
     echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
     ```
   - **确认宿主机 53 端口未被占用**：透明网关预设会监听 `0.0.0.0:53`，请执行 `sudo ss -tulnp | grep ':53 '` 检查。若被 `systemd-resolved` 占用（如 `127.0.0.53:53`），可在 `/etc/systemd/resolved.conf` 设置 `DNSStubListener=no` 后执行 `sudo systemctl restart systemd-resolved`。

2. **使用 [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml) 启动容器**：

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

启动后访问 `http://<设备IP>:8080`，导入订阅并在面板点击 **「旁路由透明网关」**（详见 [Web UI 预设与终端接入](#web-ui-预设与终端接入)）。

### 情况 3：主力 NAS / 共用宿主机 — 虚拟 IP 透明网关（`macvlan` 隔离）

如果设备是**主力 NAS 或同时运行其他服务（Tailscale / 公网反代 / 媒体库 / 本地 DNS）的 Linux 主机**，推荐使用 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml)：容器独占一个局域网静态虚拟 IP 与独立网络命名空间，所有 `sysctls`（`ip_forward`、`rp_filter` 等）均隔离在容器内生效，完全不干扰宿主机网络与 53 端口。

无需手动 `docker network create`，只需修改下面 **3 处局域网参数**（空闲静态 IP、宿主机物理网卡、局域网网段与主路由）即可 `docker compose up -d`：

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
        ipv4_address: 192.168.1.2     # (1) 局域网空闲静态 IP
      concord_mgmt: {}

  # 可选：轻量转发容器（~3MB 内存），便于宿主机/Tailscale 通过 <宿主机IP>:3030 访问 Web UI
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
    driver: macvlan                   # 若网卡/虚拟机不支持混杂模式，可改为 ipvlan + ipvlan_mode: l2
    driver_opts:
      parent: eth0                    # (2) 宿主机物理网卡（极空间一般为 kvmbr0）
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) 局域网网段与主路由网关
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
```

> **端口修改与 IPv6 出口提示**：
> - 如需更改宿主机访问端口，**只改 `ports:` 左侧**（例如 `"9099:8080"`），容器内部保持 `8080` 即可。
> - 如家宽有公网 IPv6、希望 Concord 永久直连 IPv6 代理节点，可取消 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) 中 `concord_mgmt` 的固定 ULA + NAT66 注释并在覆写策略开启 `network.ipv6: true`；`dns.ipv6` 的取值取决于主路由 LAN 侧是否保持 IPv6 双栈（见 [IPv6 配置说明](#预设二旁路由透明网关)）。

启动后通过 `http://<宿主机IP>:3030`（或局域网其他设备访问 `http://192.168.1.2:8080`）进入 Web UI，导入订阅并点击 **「旁路由透明网关」**。

### Docker 与透明网关常见问题排查

| 现象 | 原因与解决方法 |
| --- | --- |
| **宿主机自身无法访问 macvlan 容器 IP** | Linux `macvlan` 默认隔离宿主机与同网卡容器，属正常现象；请通过 `concord-proxy` 暴露的 `http://<宿主机IP>:3030` 访问，或从局域网其他设备直接访问。 |
| **面板提示「缺少 TUN 权限」无法点击透明网关** | 当前以情况 1 的普通桥接容器启动，缺少 `NET_ADMIN` 或 `/dev/net/tun`。请按情况 2（`gateway-host.yml`）或情况 3（`gateway.yml`）重新创建容器。 |
| **能解析域名但无法访问外网** | 确认 `/dev/net/tun`、`NET_ADMIN` 与 `net.ipv4.ip_forward=1` 均已生效，并在 Web UI **实时日志 → 查看核心进程标准输出** 确认 `concord0` TUN 创建成功。 |
| **局域网设备访问内网服务变慢或不通** | 检查 **覆写策略 → TUN → `route-exclude-address`** 是否包含你的局域网 CIDR；`macvlan` 模式下确认 `rp_filter=0` 已生效。 |
| **家宽有 IPv6，想用 IPv6 连节点但不干扰分流** | 按局域网是否关闭 RA 区分：① **已关闭主路由 LAN 侧 RA/RDNSS**（仅网关用 IPv6 连节点）：在 `macvlan` 模式的 `concord_mgmt` 启用固定 ULA + Docker NAT66、开启 `network.ipv6: true`，可保持 `dns.ipv6: false`；② **主路由保持 IPv4/IPv6 双栈**（设备仍持有公网 IPv6）：必须同时满足 `dns.ipv6: true` **且** `fake-ip-filter` 包含 `geosite:cn` 与 `geosite:connectivity-check`（如需网关走 IPv6 连节点再开启 `network.ipv6: true`）。详见 [IPv6 配置说明](#预设二旁路由透明网关)。 |
| **双栈环境下国内 App/H5 偶发打不开或超时** | 确认未误删 `fake-ip-filter` 中的 `geosite:cn` 与 `geosite:connectivity-check`，且 `dns.ipv6: true` 与二者同时生效（避免仅含 `AAAA` 的探测域名及国内域名返回空记录）；若仍偶发超时或断连，可按需将 `tcp-concurrent` 设为 `false`，并确认 `default-nameserver` / `nameserver` 使用国内直连 DNS（如 `223.5.5.5`、`119.29.29.29`）。 |

---

## 途径二：Linux 原生部署（systemd，无 Docker）

适合不想安装 Docker 的轻量 VPS、树莓派、Debian/Ubuntu 服务器、独立软路由或独立 Linux 虚拟机（支持 `x86_64/amd64` 与 `aarch64/arm64`，需要 `systemd` 及 glibc ≥ 2.39）。单包内已预置 `concord-webui`、`concord`、`libconcord_tsnet.so` 与全套 Geodata，一次下载校验即可运行。

### 1. 一键安装 / 升级

```bash
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | sudo bash
```

支持可选参数自定义端口、密码、数据目录或下载代理（重复执行同一命令即可平滑升级，自动保留 `/etc/concord-client/env` 与 `/var/lib/concord-client/` 数据）：

```bash
# 示例：自定义端口与 Web UI 密码
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | \
  sudo bash -s -- --port 8080 --secret "your-strong-secret"

# 示例：通过本地代理或镜像加速下载
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/install.sh | \
  sudo bash -s -- --proxy http://127.0.0.1:7890
```

安装目录独立集中，便于管理：
- 二进制与资源：`/usr/local/bin/concord-webui`、`/usr/local/bin/concord`、`/usr/local/lib/concord-client/`、`/usr/local/share/concord-client/geodata/`
- 配置文件：`/etc/concord-client/env`（权限 `600`）
- 数据目录：`/var/lib/concord-client/`（下含 `state/` 与 `concord/`）
- systemd 服务：`/etc/systemd/system/concord-client.service`

### 2. 在独立软路由 / Linux 虚拟机上直接启用透明网关（无需虚拟 IP）

`concord-client.service` 默认以 `root` 运行，原生环境已具备 `NET_ADMIN` 权限与 `/dev/net/tun` 设备：

- **仅做局域网共享代理（情况 1）**：安装完成后直接打开 `http://<主机IP>:8080`，在面板点击 **「局域网共享代理」** 即可。
- **独立软路由 / 专用旁路由 / 独立 Linux 虚拟机直接做透明网关（情况 2）**：无需 Docker，也无需配置虚拟 IP / `macvlan`，只需确认以下两项宿主机前置条件：
  1. **开启 IPv4 转发**：
     ```bash
     sudo sysctl -w net.ipv4.ip_forward=1
     echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
     ```
  2. **确认宿主机 53 端口未被占用**：
     ```bash
     sudo ss -tulnp | grep ':53 '
     ```
     如被 `systemd-resolved` 占用，在 `/etc/systemd/resolved.conf` 设置 `DNSStubListener=no` 后重启 `systemd-resolved`。
  完成上述两步后，进入 Web UI 导入订阅并直接点击 **「旁路由透明网关」** 即可生效。

> 若当前主机是同时运行多个业务服务的主力 NAS / 共用 Linux 服务器（情况 3），建议使用 [Docker `macvlan` 虚拟 IP 隔离部署](#情况-3主力-nas--共用宿主机--虚拟-ip-透明网关macvlan-隔离)，避免占用宿主机 53 端口与路由表。

### 3. 常用运维命令

```bash
# 查看运行状态
sudo systemctl status concord-client

# 启动 / 停止 / 重启服务
sudo systemctl restart concord-client
sudo systemctl stop concord-client

# 查看实时日志
sudo journalctl -u concord-client -f

# 查看自动生成的初始密码（未指定 --secret 时）
sudo cat /var/lib/concord-client/state/web_secret

# 修改监听端口、密码等环境变量后重启生效
sudo nano /etc/concord-client/env
sudo systemctl restart concord-client
```

### 4. 一键干净卸载（零残留）

默认彻底停止服务与子进程，并删除全部二进制、systemd 单元、配置与数据目录，最后自动自检确认零残留：

```bash
# 方式一：直接运行安装时生成的本地卸载命令
sudo concord-client-uninstall

# 如需保留配置与数据（/etc/concord-client 与 /var/lib/concord-client）
sudo concord-client-uninstall --keep-data

# 方式二：远程一键彻底卸载
curl -fsSL https://raw.githubusercontent.com/LastNever/concord-client/main/scripts/uninstall.sh | sudo bash
```

---

## Web UI 预设与终端接入

无论通过 Docker 还是 Linux 原生安装，启动后打开 Web UI（默认 `http://<IP>:8080`；Docker `macvlan` 宿主机侧为 `http://<宿主机IP>:3030`），在 **配置管理** 导入订阅后，均只需在 **仪表盘** 或 **覆写策略** 中选择以下 **2 种模式预设** 之一（点击即自动执行 `concord -t` 预检并热重载生效）：

### 预设一：局域网共享代理

点击 **「局域网共享代理」** 后，自动开启 `allow-lan: true`、`bind-address: "*"`、`mixed-port: 7890` 并**强制关闭 TUN**（即使导入自带 `tun.enable: true` 的通用订阅也不会报错）。

各终端连接配置（假设代理主机 IP 为 `192.168.1.10`）：

| 终端 / 工具 | 配置方法 |
| --- | --- |
| **Windows** | `设置 → 网络和 Internet → 代理 → 手动设置代理`，地址填 `192.168.1.10`，端口填 `7890` |
| **macOS** | `系统设置 → 网络 → 详细信息 → 代理`，勾选「网页代理 (HTTP)」「安全网页代理 (HTTPS)」与「SOCKS 代理」，均填 `192.168.1.10:7890` |
| **Linux / 终端** | `export http_proxy=http://192.168.1.10:7890 https_proxy=http://192.168.1.10:7890 all_proxy=socks5://192.168.1.10:7890` |
| **iOS / Android** | 进入已连 Wi-Fi 详情 → 配置代理 → 手动 → 服务器 `192.168.1.10`，端口 `7890` |
| **Docker 容器** | 在目标容器的 `environment` 中注入 `HTTP_PROXY=http://192.168.1.10:7890`、`HTTPS_PROXY=http://192.168.1.10:7890`、`NO_PROXY=localhost,127.0.0.1,192.168.0.0/16` |

> **安全建议**：切勿将未鉴权的 `7890` 端口暴露到公网。如需控制局域网访问权限，可在 **覆写策略 → 网络与端口** 中配置 `authentication`（`username:password`）或通过 `lan-allowed-ips` 仅放行指定网段（如 `192.168.1.0/24`）。

### 预设二：旁路由透明网关

在具备 `NET_ADMIN`、`/dev/net/tun` 与 `ip_forward` 的环境（情况 2 或情况 3）中，点击 **「旁路由透明网关」** 后，自动启用内置 Rust TUN（`concord0`）、`0.0.0.0:53` Fake-IP DNS（自动关闭 `append-system` 并合并内置 `fake-ip-filter`）、防环路私网路由排除（`route-exclude-address`）与协议嗅探。

终端无需安装任何代理客户端，按以下两种方式之一接入（假设网关 IP 为 `192.168.1.2`）：

- **单设备按需接入（推荐先用此方式测试）**：将目标设备（电视、游戏主机 PS5/Switch/Xbox、手机、电脑）网络设为静态 IP，把 **默认网关** 与 **DNS** 均指向 `192.168.1.2`。
- **全屋自动接管**：在主路由 LAN DHCP 设置中，将下发的 **默认网关** 与 **主 DNS** 设为 `192.168.1.2`（确保该 IP 不在 DHCP 地址池范围内）。

#### IPv6 配置说明（按局域网拓扑区分）

默认 **「旁路由透明网关」** 预设保持 `network.ipv6: false` 与 `dns.ipv6: false`，并已在 `fake-ip-filter` 中内置 `geosite:cn` 与 `geosite:connectivity-check`。如需使用 IPv6，请按局域网拓扑区分以下两种场景配置（勿一概保持 `dns.ipv6: false`）：

- **场景 A：仅网关自身用 IPv6 连节点，且已关闭主路由 LAN 侧 IPv6 广播（RA/RDNSS）**
  - 在 `macvlan` 模式的 `concord_mgmt` 启用固定 ULA + Docker NAT66，在覆写策略开启 `network.ipv6: true`，可保持 `dns.ipv6: false`。
- **场景 B：主路由保持 IPv4/IPv6 双栈（局域网设备仍持有公网 IPv6 地址，如未关闭 RA）**
  - **必须同时满足**两项配置：`dns.ipv6: true` **且** `fake-ip-filter` 包含 `geosite:cn` 与 `geosite:connectivity-check`（`gateway` 预设已内置，请勿删除）；如需网关自身 IPv6 出站/连 V6 节点，同时开启 `network.ipv6: true`。
  - **原因**：双栈终端（例如部分 Android / ColorOS 设备会周期性请求仅含 `AAAA` 的探测域名 `conn-service-cn-07/08.allawntech.com`）依赖国内及探测域名的 `AAAA` 记录。单独开启 `dns.ipv6: true` 但缺少 `geosite:cn`，或含 `geosite:cn` 但 `dns.ipv6: false`，都会使这些域名 `AAAA` 返回为空，从而导致京东、美团等双栈 App/H5 页面偶发打不开。两者同时开启后，国内及探测域名返回真实 `A` + `AAAA`，海外域名仍返回 `198.18.x.x` Fake-IP 且 `AAAA` 为空。
  - **补充排障**：若双栈环境下部分国内 H5/App 仍偶发超时或断连，可按需将 `tcp-concurrent` 设为 `false`，并确认上游 DNS（`default-nameserver` / `nameserver`）使用国内直连 DNS（如 `223.5.5.5`、`119.29.29.29`）而非可能切到海外解析的主路由。

---

## 环境变量、端口与数据目录

### 环境变量

| 变量名 | 默认值 | 说明 |
| --- | --- | --- |
| `CONCORD_WEB_PORT` | `8080` | Web UI 与控制面监听端口 |
| `CONCORD_WEB_SECRET` | *(首次随机生成)* | Web UI 登录密码；未设置时自动生成高强度随机密码并写入 `<DATA_DIR>/state/web_secret`，同时在启动日志中打印 |
| `CONCORD_NO_AUTH` | `false` | 设为 `true` 可关闭登录鉴权（**仅建议在可信隔离内网使用**） |
| `CONCORD_DATA_DIR` | Docker `/data` · 原生 `/var/lib/concord-client` | 数据持久化根目录 |
| `CONCORD_CORE_ADDR` | `127.0.0.1:9090` | Concord 内部 Clash REST/WS 控制器地址（由 Rust 控制面反代，无需对外暴露） |
| `TZ` | `Asia/Shanghai` | 时区设置 |

### 端口说明

| 端口 | 协议 | 用途 |
| --- | --- | --- |
| `8080` | TCP | Web UI 与控制面管理 API（`/healthz` 用于健康检查） |
| `7890` | TCP / UDP | Concord 混合代理端口（HTTP + SOCKS5） |
| `53` | UDP / TCP | 旁路由透明网关模式下的局域网 DNS 监听端口（可选） |

### 数据目录结构

| 路径 | 内容 |
| --- | --- |
| `<DATA_DIR>/concord/` | Concord 核心运行目录（生效 `config.yaml`、providers 缓存、GeoIP/GeoSite 数据、`selected.bin`、`mitm/` 根证书与模块资源） |
| `<DATA_DIR>/state/` | 控制面元数据（`profiles.json`、`profiles/<id>.yaml`、`overrides.json`、`mitm.json`、`web_secret`、`core_secret`） |

---

## 致谢与开源协议

- 代理核心：[concord-net/concord](https://github.com/concord-net/concord)（高性能 Rust Clash 兼容核心）
- 界面设计灵感：[concord-net/FlClash](https://github.com/concord-net/FlClash)

本项目遵循与 Concord 一致的 **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)** 开源协议。
