<div align="center">
  <img src="docs/logo.svg" alt="concord-client" width="420" />
  <p><strong>专为无图形界面的 Linux 服务器、NAS 与软路由打造的 Concord Docker 客户端</strong></p>
  <p>Rust 高性能 Clash 兼容内核 <a href="https://github.com/concord-net/concord">concord-net/concord</a> · Go 单二进制控制面 · 仿 FlClash 现代 Web UI</p>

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
    <strong>简体中文</strong> · <a href="README_EN.md">English</a>
  </p>
</div>

---

> **项目定位与客户端选择建议**
> - **适用场景**：`concord-client` 专为**无图形界面的 Linux 服务器、NAS（极空间 / 群晖 / 飞牛 / Unraid）、软路由及家庭实验室**设计，通过单容器 + Web UI 提供完整的代理与透明旁路由能力。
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

- **极致轻量的 Rust 代理核心 + 预置 Geodata**：内置官方 `concord-net/concord` 最新 Release（严格 SHA256 校验，含 `libconcord_tsnet.so`）以及官方 `MetaCubeX/meta-rules-dat`（`GeoSite.dat`、`Country.mmdb`、`ASN.mmdb`），首次启动自动补齐到 `/data/concord/`（不覆盖已有文件），中国大陆离线/受限网络导入 `GEOSITE`/`GEOIP` 订阅也能秒级生效。
- **Go 单二进制控制面 (`concord-webui`)**：零 CGO，前端静态资源通过 `//go:embed` 内嵌，接管 Concord 子进程生命周期（启停、重启、同步 REST API 热重载并透传核心错误、`SIGHUP` 回退、异常崩溃自动指数退避重启），自动探测容器 TUN/NET_ADMIN 能力并在 Web UI 清晰提示。
- **配置合成与 `concord -t` 实时体检**：在不修改原始订阅文件的前提下安全合并网络/端口、DNS、TUN、Sniffer、前后插自定义规则与 MITM 配置；每次应用前自动运行 `concord -t` 预检，校验失败自动回滚，保留结构化警告报告。
- **仿 FlClash 现代 Web UI**：响应式左侧导航 + 顶部毛玻璃状态条、浅色/深色/跟随系统主题、简体中文/English 双语切换，涵盖仪表盘、代理、配置、覆写、MITM、连接、规则（支持 `PATCH /rules/disable` 单条启停与命中统计）、实时日志与一键备份恢复。
- **安全隔离鉴权**：支持 `CONCORD_WEB_SECRET`（未设时首次随机生成高强度密码并输出日志）、HttpOnly 签名 Cookie + Bearer Token，并反向代理 `/api/clash/*`（含 WebSocket），自动注入内部 core secret，前端永不暴露核心密钥。
- **多架构自动化发布**：GitHub Actions 每日巡检 `concord-net/concord` 上游新版本，自动构建并推送 `linux/amd64` 与 `linux/arm64` 双架构镜像至 Docker Hub 与 GHCR。

---

## 系统架构

```mermaid
flowchart LR
    Browser["浏览器 / 手机 Web UI"] -->|HTTP & WS :8080<br/>Cookie / Bearer Auth| Control["Go 控制面<br/>concord-webui"]
    LAN["局域网设备 / 网关流量"] -->|HTTP/SOCKS5 :7890<br/>或 TUN + DNS :53| Core["Concord Rust 核心<br/>concord run"]

    subgraph Container["单容器 concord-client (debian:trixie-slim)"]
        Control -->|embed SPA| UI["React FlClash UI"]
        Control -->|"/api/clash/* 反代<br/>自动注入内部 Secret"| Core
        Control -->|"concord -t 预检<br/>SIGHUP 热重载"| Core
        Control <--> State[("/data/state/<br/>profiles / overrides / mitm")]
        Core <--> Home[("/data/concord/<br/>config.yaml / geodata / mitm")]
    end
```

---

## 快速开始

### 方式一：Docker Compose（推荐 · 默认局域网共享代理模式）

> ⚠️ **部署前必看：两种模式的 Docker 启动方式完全不同！**
>
> 根目录的 `docker-compose.yml` 采用**普通桥接模式（共享宿主机 IP）**，仅用于**局域网共享 HTTP/SOCKS5 代理（场景一）**。  
> 如果你想做**旁路由 / 透明网关（场景二）**（让设备只改网关/DNS 为容器 IP 即可透明分流），**不能**直接用默认桥接容器在 Web UI 里点切换——必须使用 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) 以 `macvlan` 独立局域网 IP + `NET_ADMIN` + `/dev/net/tun` + `ip_forward` 重新启动容器。

| 对比项 | 场景一：局域网共享代理（默认 `docker-compose.yml`） | 场景二：旁路由透明网关（`examples/docker-compose.gateway.yml`） |
| --- | --- | --- |
| **容器网络** | 默认 bridge（或 `host`），与宿主机共享 IP | `macvlan` 独立局域网静态 IP（可选挂第二张管理 bridge 供宿主机/反代访问 Web UI） |
| **容器权限与设备** | 无需特权、无需 `/dev/net/tun` | 必须 `cap_add: [NET_ADMIN, NET_BIND_SERVICE]` + `/dev/net/tun` + `ip_forward/rp_filter` |
| **终端配置方式** | 在设备/软件里手动填写 HTTP/SOCKS5 代理 `<宿主机IP>:7890` | 设备将**默认网关**和 **DNS** 指向 `<容器独立IP>`，无需安装或配置代理客户端 |
| **Web UI 预设作用** | 开启 `allow-lan` + `7890` 并**强制关闭 TUN**（兼容自带 `tun.enable: true` 的通用订阅） | 启用内置 Rust TUN + DNS `:53` + `fake-ip` + 防环路路由（仅在具备 TUN 权限的容器中可用） |

> 💡 Web UI 中的「一键网络场景」**仅修改 Concord 配置文件覆写，无法动态授予容器 `NET_ADMIN`、`/dev/net/tun` 或独立局域网 IP**。若以默认桥接方式启动，Web UI 会自动检测环境并禁用「旁路由透明网关」预设，避免误点导致核心报错。

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# 编辑 docker-compose.yml 设置 CONCORD_WEB_SECRET
docker compose up -d
```

启动后访问 `http://<你的IP>:8080` 即可进入 Web UI。即使尚未导入任何订阅，容器也会以内置最小配置自动拉起 Concord 核心，开箱即用。

### 方式二：Docker CLI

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

> **镜像地址（完全同步，任选其一）：**
> - Docker Hub：`lastnever/concord-client:latest`
> - GitHub Container Registry：`ghcr.io/lastnever/concord-client:latest`

---

## 环境变量、端口与数据持久化

### 环境变量

| 变量名 | 默认值 | 说明 |
| --- | --- | --- |
| `CONCORD_WEB_PORT` | `8080` | Web UI 与控制面监听端口 |
| `CONCORD_WEB_SECRET` | *(首次随机生成)* | Web UI 登录密码；未设置时自动生成高强度随机密码并写入 `/data/state/web_secret`，同时在 `docker logs concord` 打印 |
| `CONCORD_NO_AUTH` | `false` | 设为 `true` 可关闭登录鉴权（**仅建议在可信隔离内网使用**） |
| `CONCORD_DATA_DIR` | `/data` | 数据持久化根目录 |
| `CONCORD_CORE_ADDR` | `127.0.0.1:9090` | Concord 内部 Clash REST/WS 控制器地址（由 Go 控制面反代，无需对外暴露） |
| `TZ` | `Asia/Shanghai` | 容器时区 |

### 端口说明

| 端口 | 协议 | 用途 |
| --- | --- | --- |
| `8080` | TCP | Web UI 与控制面管理 API（`/healthz` 用于健康检查） |
| `7890` | TCP / UDP | Concord 混合代理端口（HTTP + SOCKS5） |
| `53` | UDP / TCP | 旁路由透明网关模式下的局域网 DNS 监听端口（可选） |

### 数据持久化目录 (`/data`)

| 路径 | 内容 |
| --- | --- |
| `/data/concord/` | Concord 核心运行目录（生效 `config.yaml`、providers 缓存、GeoIP/GeoSite 数据、`selected.bin`、`mitm/` 根证书与模块资源） |
| `/data/state/` | 控制面元数据（`profiles.json`、`profiles/<id>.yaml`、`overrides.json`、`mitm.json`、`web_secret`） |

---

## 部署场景一：仅共享 HTTP / SOCKS5 代理到局域网

适合 **NAS（群晖 / 极空间 / 飞牛 / Unraid）、家庭服务器或局域网 Linux 主机**：不改动路由器拓扑，仅将 `7890` 混合端口共享给局域网内的电脑、手机、开发机或 Docker 容器使用。

### 1. 启动容器

完整模板见 [`examples/docker-compose.lan-proxy.yml`](examples/docker-compose.lan-proxy.yml)：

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
      TZ: Asia/Shanghai
      CONCORD_WEB_SECRET: change-me-strong-secret
    volumes:
      - ./data:/data
```

> **关于 SOCKS5 UDP 转发提示**：Concord 严格遵循 RFC 1928，每个 SOCKS5 `UDP ASSOCIATE` 会动态分配临时 UDP 端口。如果局域网客户端有大量 SOCKS5 UDP 流量（如游戏 / QUIC），建议改用 `network_mode: host` 避免单端口 NAT 映射限制。

### 2. 在 Web UI 一键开启局域网共享

1. 打开 `http://<NAS-IP>:8080` 并登录，在 **配置管理** 中导入你的订阅链接。
2. 进入 **仪表盘** 或 **覆写策略**，点击 **「局域网共享代理」** 一键预设：自动开启 `allow-lan: true`、`bind-address: "*"`、`mixed-port: 7890` 并保持 TUN 关闭，随后自动运行 `concord -t` 预检并热重载生效。

### 3. 各终端连接配置（假设宿主机 IP 为 `192.168.1.10`）

| 终端 / 工具 | 配置方法 |
| --- | --- |
| **Windows** | `设置 → 网络和 Internet → 代理 → 手动设置代理`，地址填 `192.168.1.10`，端口填 `7890` |
| **macOS** | `系统设置 → 网络 → 详细信息 → 代理`，勾选「网页代理 (HTTP)」「安全网页代理 (HTTPS)」与「SOCKS 代理」，均填 `192.168.1.10:7890` |
| **Linux / 终端** | `export http_proxy=http://192.168.1.10:7890 https_proxy=http://192.168.1.10:7890 all_proxy=socks5://192.168.1.10:7890` |
| **iOS / Android** | 进入已连 Wi-Fi 详情 → 配置代理 → 手动 → 服务器 `192.168.1.10`，端口 `7890` |
| **Docker 容器** | 在目标容器的 `environment` 中注入 `HTTP_PROXY=http://192.168.1.10:7890`、`HTTPS_PROXY=http://192.168.1.10:7890`、`NO_PROXY=localhost,127.0.0.1,192.168.0.0/16` |

### 4. 安全建议

- 切勿将未鉴权的 `7890` 端口映射到公网（避免沦为开放代理）。
- 如局域网内有多人共用，可在 **覆写策略 → 网络与端口 → `authentication`** 中添加 `username:password` 开启 HTTP/SOCKS 账密认证，或通过 `lan-allowed-ips` 仅放行指定网段（如 `192.168.1.0/24`）。

---

## 部署场景二：作为局域网旁路由 / 透明网关

适合希望 **电视、游戏主机（PS5/Switch/Xbox）、手机、IoT 设备无需任何客户端配置** 即可实现透明分流与 DNS 防污染的场景。Concord 内置原生 Rust 用户态 TUN 协议栈，资源占用极低。

### 1. 一键单文件启动（自动建 macvlan，无需前置命令）

完整模板见 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml)。无需手动执行 `docker network create`，只需修改下面标注的 **3 处局域网参数**（空闲静态 IP、宿主机物理网卡、局域网网段/主路由），直接执行 `docker compose up -d` 即可：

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
        ipv4_address: 192.168.1.2     # (1) 填一个局域网空闲静态 IP
      concord_mgmt: {}

  # 可选：极轻量转发容器（~3MB 内存），让宿主机本身与 Tailscale 可直接通过
  # http://<宿主机IP>:3030 访问 Web UI 及 :7890 代理，绕过 Linux macvlan 宿主机隔离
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
      - "3030:${CONCORD_WEB_PORT:-8080}"   # 修改宿主机端口只改左侧 3030 即可
      - "7890:7890/tcp"
      - "7890:7890/udp"
    depends_on:
      - concord
    networks:
      - concord_mgmt

networks:
  # 名称以 a_ 开头确保自动成为容器默认路由主网卡；若宿主机已建过同网卡 macvlan，改 external: true 复用即可
  a_concord_lan:
    driver: macvlan                   # 若网卡/虚拟机不支持混杂模式，可改为 ipvlan + ipvlan_mode: l2
    driver_opts:
      parent: eth0                    # (2) 宿主机物理网卡（可用 ip a 确认，极空间一般为 kvmbr0）
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) 局域网网段与主路由网关
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
    # 可选：为 Concord 提供永不失效的 IPv6 出口（固定内网 ULA + 宿主机 Docker NAT66），
    # 即使代理节点 IPv4 被墙也能经 IPv6 连接节点，且不受家宽动态 IPv6 前缀变更影响。
    # 需宿主机 Docker 已开启 "ipv6": true, "ip6tables": true，并在覆写策略开启 network.ipv6: true：
    # enable_ipv6: true
    # ipam:
    #   config:
    #     - subnet: 172.16.86.0/24
    #       gateway: 172.16.86.1
    #     - subnet: fd00:16:86::/64
    #       gateway: fd00:16:86::1
```

> **修改端口提示**：如需更改宿主机暴露端口，**只改 `ports:` 左侧**（例如 `"9099:8080"`），容器内保持 `8080` 不动，`concord-proxy` 无需任何修改；若改动了 `CONCORD_WEB_PORT`（通过 `.env`）或 Web UI 里的 `mixed-port`（默认 `7890`），需确保 `concord-proxy` 转发目标端口同步一致。

### 2. 在 Web UI 一键应用「旁路由透明网关」预设

1. 在浏览器打开 `http://<宿主机IP>:3030`（或从局域网其他设备打开 `http://192.168.1.2:8080`）并导入订阅。
2. 进入 **仪表盘** 或 **覆写策略**，点击 **「旁路由透明网关」** 一键预设，系统会自动合成并校验以下关键配置：
   - **TUN**：`enable: true`、`device: concord0`、`auto-route: true`、`auto-detect-interface: true`、`strict-route: true`、`dns-hijack: ["any:53", "tcp://any:53"]`
   - **防路由环路**：自动配置 `route-exclude-address` 排除所有私网 / CGNAT / 链路本地网段（`10.0.0.0/8`、`172.16.0.0/12`、`192.168.0.0/16`、`169.254.0.0/16`、`100.64.0.0/10`、`fc00::/7`、`fe80::/10`）
   - **DNS**：监听 `0.0.0.0:53`，开启 `enhanced-mode: fake-ip`（`198.18.0.1/16`），自动关闭 `append-system`（避免容器 `/etc/resolv.conf` 的 `127.0.0.11` 环回命中 Fake-IP 导致直连超时），并内置常用 `fake-ip-filter`（局域网域名、Windows 连通性检测、NTP）
   - **Sniffer**：开启 HTTP / TLS / QUIC 域名嗅探以提升透明转发下的规则匹配准确度

### 3. 让客户端流量经过 Concord 网关

- **推荐方式（单设备按需接入，不影响全家网络）**：在电脑 / 手机 / Apple TV / 游戏机的网络设置中，将 IP 改为静态（如 `192.168.1.50`），**默认网关** 与 **DNS 服务器** 均指向 `192.168.1.2`。
- **全局接管方式（路由器 DHCP 统一下发）**：在主路由器的 LAN DHCP 设置中，将「默认网关」与「主 DNS」设为 `192.168.1.2`（注意务必把 `192.168.1.2` 排除在主路由 DHCP 地址池之外，防止 IP 冲突）。

### 4. 常见问题排查

| 现象 | 原因与解决方法 |
| --- | --- |
| **宿主机自身无法访问 `192.168.1.2:8080`** | Linux macvlan 的默认安全隔离特性不允许宿主机直接与同网卡 macvlan 容器互通。可从局域网**其他设备**访问，或在宿主机创建一条 macvlan shim 辅助接口路由。 |
| **接入网关后能解析域名但无法访问外网** | 检查宿主机是否已加载 `tun` 内核模块（`ls -l /dev/net/tun`），以及容器是否配置了 `cap_add: [NET_ADMIN]` 和 `net.ipv4.ip_forward=1`。可在 Web UI **实时日志 → 查看容器进程标准输出** 确认 TUN 设备是否成功创建。 |
| **部分局域网设备访问内网 NAS 变慢或不通** | 检查 **覆写策略 → TUN → `route-exclude-address`** 是否包含你的局域网 CIDR（如 `192.168.1.0/24`），并确认 `rp_filter=0` 已在 `sysctls` 生效。 |
| **53 端口被占用** | 使用 macvlan 时容器拥有独立网络命名空间，不会与宿主机的 `systemd-resolved` 冲突；若使用 `network_mode: host`，请先关闭宿主机 53 端口监听或将 DNS 改为 `<宿主机IP>:53`（注：主力 NAS 如运行公网服务/DERP/Tailscale，不建议使用 `host` 模式跑 TUN）。 |
| **家里有公网 IPv6，既想防止节点 IPv4 被墙（需 IPv6 连节点），又不想局域网绕路** | **推荐「固定内网 ULA + NAT66」解耦方案**（见上方 `concord_mgmt` 注释模板）：<br/>• **出口连节点（Concord → VPS）**：给 `concord_mgmt` 桥接开启 `enable_ipv6: true` 并配固定私有 ULA（如 `fd00:16:86::/64`），宿主机 Docker（`ip6tables: true`）自动做 NAT66 跟随动态公网 IPv6 前缀；再在 Web UI 覆写策略开启 `network.ipv6: true`，即可直连纯 IPv6 / IPv4 被墙节点，且家宽重拨换前缀也永不失效。<br/>• **入口防绕路（局域网终端 → Concord）**：保持 `dns.ipv6: false`，关闭主路由 LAN 侧的 IPv6 DNS 广播（RDNSS）或仅在接入旁路由的终端关闭 IPv6，终端走 IPv4 Fake-IP 100% 干净分流，同时 NAS 宿主机/PT 设备依然保留原生公网 IPv6。 |

---

## GitHub Actions 自动构建与发布配置

仓库内置两条工作流：
- [`.github/workflows/ci.yml`](.github/workflows/ci.yml)：Push / PR 时自动运行 Go 单元测试、前端 TypeScript 检查与 Vite 构建、Docker 构建及容器 `/healthz` 冒烟测试。
- [`.github/workflows/docker-publish.yml`](.github/workflows/docker-publish.yml)：推送 `main`、打 `v*` Tag、手动触发（可指定 `concord_version`）或**每日定时巡检上游新版本**时，自动构建 `linux/amd64` 与 `linux/arm64` 多架构镜像并推送。

### 配置 Docker Hub 自动推送（可选）

GHCR (`ghcr.io/lastnever/concord-client`) 使用仓库内置 `GITHUB_TOKEN` **开箱自动推送**，无需额外配置。  
如需同时推送到 Docker Hub (`<DOCKERHUB_USERNAME>/concord-client`)，请在仓库的 **Settings → Secrets and variables → Actions → Repository secrets** 中添加：

| Secret 名称 | 说明 |
| --- | --- |
| `DOCKERHUB_USERNAME` | 你的 Docker Hub 用户名（例如 `lastnever`） |
| `DOCKERHUB_TOKEN` | Docker Hub Access Token（需具备 Read & Write 权限） |

---

## 本地开发与构建

```bash
# 1. 运行 Go 后端单元测试
cd backend && go test -v -race ./...

# 2. 运行前端类型检查与构建
cd web && pnpm install && pnpm run build

# 3. 本地构建 Docker 镜像（默认自动拉取最新 Concord Release 并校验 SHA256）
docker build -t concord:dev .

# 指定特定上游 Concord 版本构建
docker build --build-arg CONCORD_VERSION=v0.1.0+3 -t concord:v0.1.0-3 .
```

---

## 致谢与开源协议

- 代理核心：[concord-net/concord](https://github.com/concord-net/concord)（高性能 Rust Clash 兼容核心）
- 界面设计灵感：[concord-net/FlClash](https://github.com/concord-net/FlClash)

本项目遵循与 Concord 一致的 **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)** 开源协议。
