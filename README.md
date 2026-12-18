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
> - **适用场景**：`concord-client` 专为**无图形界面的 Linux 服务器、NAS（极空间 / 群晖 / 飞牛 / Unraid）、软路由及家庭实验室**设计，支持 **Docker 单容器** 与 **Linux 原生 systemd** 两种部署方式，通过现代 Web UI 提供完整的代理与透明网关能力。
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

## 快速开始（Docker）

### 方式一：Docker Compose（默认局域网共享代理模式）

> ⚠️ **部署前必看：不同场景的 Docker 启动方式不同**
>
> 根目录的 `docker-compose.yml` 采用**普通桥接模式（共享宿主机 IP）**，仅用于**局域网共享 HTTP/SOCKS5 代理（场景一）**。  
> 如需部署**透明网关 / 旁路由（场景二）**，不能直接在普通桥接容器里点预设，需根据宿主机角色选择 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml)（`macvlan` 独立 IP）或 [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml)（软路由 `host` 模式）启动。

| 对比项 | 场景一：局域网共享代理（默认 `docker-compose.yml`） | 场景二：透明网关（`gateway.yml` / `gateway-host.yml`） |
| --- | --- | --- |
| **容器网络** | 默认 bridge，与宿主机共享 IP | NAS/普通主机用 `macvlan` 独立 IP；软路由/专用旁路由用 `network_mode: host` |
| **容器权限与设备** | 无需特权、无需 `/dev/net/tun` | 必须 `cap_add: [NET_ADMIN, NET_RAW, NET_BIND_SERVICE]` + `/dev/net/tun` + `ip_forward` |
| **终端配置方式** | 设备手动配置 HTTP/SOCKS5 代理 `<宿主机IP>:7890` | 设备将**默认网关**与 **DNS** 指向网关 IP，无需客户端软件 |
| **Web UI 预设作用** | 开启 `allow-lan` + `7890` 并**强制关闭 TUN**（兼容自带 `tun.enable: true` 的订阅） | 启用内置 Rust TUN + DNS `:53` + `fake-ip` + 防环路路由（仅在具备 TUN 权限时可用） |

```bash
curl -fsSLO https://raw.githubusercontent.com/LastNever/concord-client/main/docker-compose.yml
# 编辑 docker-compose.yml 设置 CONCORD_WEB_SECRET
docker compose up -d
```

启动后访问 `http://<你的IP>:8080` 即可进入 Web UI。即使尚未导入订阅，容器也会以内置最小配置自动拉起 Concord 核心。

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

> **多架构镜像地址（`linux/amd64` & `linux/arm64`，任选其一）：**
> - Docker Hub：`lastnever/concord-client:latest`
> - GitHub Container Registry：`ghcr.io/lastnever/concord-client:latest`

---

## 环境变量、端口与数据持久化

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
| `53` | UDP / TCP | 透明网关模式下的局域网 DNS 监听端口（可选） |

### 数据目录结构

| 路径 | 内容 |
| --- | --- |
| `<DATA_DIR>/concord/` | Concord 核心运行目录（生效 `config.yaml`、providers 缓存、GeoIP/GeoSite 数据、`selected.bin`、`mitm/` 根证书与模块资源） |
| `<DATA_DIR>/state/` | 控制面元数据（`profiles.json`、`profiles/<id>.yaml`、`overrides.json`、`mitm.json`、`web_secret`、`core_secret`） |

---

## 部署场景一：局域网共享 HTTP / SOCKS5 代理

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
2. 进入 **仪表盘** 或 **覆写策略**，点击 **「局域网共享代理」** 一键预设：自动开启 `allow-lan: true`、`bind-address: "*"`、`mixed-port: 7890` 并强制关闭 TUN，随后自动运行 `concord -t` 预检并热重载生效。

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

## 部署场景二：透明网关 / 局域网旁路由

适合希望 **电视、游戏主机（PS5/Switch/Xbox）、手机、IoT 设备无需任何客户端配置** 即可实现透明分流与 DNS 防污染的场景。请按宿主机角色选择以下两种形态之一：

### 形态 A：NAS / 普通内网主机（`macvlan` 独立 IP，不干扰宿主机网络）

适合主力 NAS 或同时运行其他服务（Tailscale / 公网反代 / 媒体库）的 Linux 主机：容器独占一个局域网静态 IP 和独立网络命名空间，不会与宿主机 53 端口或路由表冲突。

完整模板见 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml)。无需手动建网，只需修改 **3 处局域网参数**（空闲静态 IP、宿主机物理网卡、局域网网段/主路由）即可 `docker compose up -d`：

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
    driver: macvlan                   # 若不支持混杂模式，可改为 ipvlan + ipvlan_mode: l2
    driver_opts:
      parent: eth0                    # (2) 宿主机物理网卡（极空间一般为 kvmbr0）
    ipam:
      config:
        - subnet: 192.168.1.0/24      # (3) 局域网网段与主路由网关
          gateway: 192.168.1.1
  concord_mgmt:
    driver: bridge
```

> **修改端口提示**：如需更改宿主机暴露端口，**只改 `ports:` 左侧**（例如 `"9099:8080"`），容器内保持 `8080` 不动即可。如需给 Concord 增加永不失效的 IPv6 节点出口，可取消 [`examples/docker-compose.gateway.yml`](examples/docker-compose.gateway.yml) 中 `concord_mgmt` 的固定 ULA + NAT66 注释。

### 形态 B：软路由 / 专用旁路由小主机（`network_mode: host`，无需虚拟 IP）

如果你的 Linux 主机**本身就是局域网网关或专用旁路由小主机**，直接使用 `network_mode: host` 更简洁高效——无需配置 `macvlan` 虚拟 IP，也无需 `concord-proxy`。

完整模板见 [`examples/docker-compose.gateway-host.yml`](examples/docker-compose.gateway-host.yml)：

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

启动前请在软路由宿主机上确认两项前置条件：
1. **开启宿主机 IPv4 转发**（`host` 网络容器不能通过 Compose `sysctls` 修改宿主机内核参数）：
   ```bash
   sudo sysctl -w net.ipv4.ip_forward=1
   echo "net.ipv4.ip_forward = 1" | sudo tee /etc/sysctl.d/99-concord-forward.conf
   ```
2. **避免 53 端口冲突**：透明网关预设会监听 `0.0.0.0:53`，请先执行 `sudo ss -tulnp | grep ':53 '` 确认 53 端口未被占用（例如 Ubuntu/Debian 上常见 `systemd-resolved` 占用 `127.0.0.53:53`，可在 `/etc/systemd/resolved.conf` 设置 `DNSStubListener=no` 后重启 `systemd-resolved`）。

### 在 Web UI 应用「旁路由透明网关」预设并接入终端

1. 登录 Web UI（形态 A 为 `http://<宿主机IP>:3030` 或 `http://192.168.1.2:8080`；形态 B 为 `http://<软路由IP>:8080`）并导入订阅。
2. 进入 **仪表盘** 或 **覆写策略**，点击 **「旁路由透明网关」** 一键预设，自动配置 Rust TUN（`concord0`）、防环路私网路由排除、`0.0.0.0:53` Fake-IP DNS（自动关闭 `append-system` 并内置 `fake-ip-filter`）与协议嗅探。
3. 接入终端：
   - **单设备按需接入（推荐）**：将终端网络设为静态 IP，**默认网关**与 **DNS** 指向网关 IP（形态 A 为 `192.168.1.2`，形态 B 为软路由 IP）。
   - **全屋接管**：在主路由 LAN DHCP 中将默认网关与主 DNS 设为该网关 IP（确保该 IP 不在 DHCP 地址池内）。

### 透明网关常见问题排查

| 现象 | 原因与解决方法 |
| --- | --- |
| **宿主机自身无法访问 macvlan 容器 IP** | Linux macvlan 默认隔离宿主机与同网卡容器，属正常现象；形态 A 请通过 `concord-proxy` 暴露的 `<宿主机IP>:3030` 访问，或从局域网其他设备访问。 |
| **能解析域名但无法访问外网** | 确认宿主机存在 `/dev/net/tun`、`NET_ADMIN` 权限与 `net.ipv4.ip_forward=1` 已生效，可在 Web UI **实时日志 → 查看容器进程标准输出** 确认 TUN 创建状态。 |
| **局域网设备访问内网服务变慢或不通** | 检查 **覆写策略 → TUN → `route-exclude-address`** 是否包含你的局域网 CIDR，形态 A 确认 `rp_filter=0` 已生效。 |
| **家宽有公网 IPv6，想用 IPv6 连节点但不让局域网绕路** | 形态 A 可在 `concord_mgmt` 启用固定 ULA + Docker NAT66 并在覆写策略开启 `network.ipv6: true`，同时保持 `dns.ipv6: false` 并关闭主路由 LAN 侧 IPv6 DNS 广播（RDNSS），实现入口 IPv4 干净分流与出口永久 IPv6 解耦。 |

---

## 部署场景三：Linux 原生部署（systemd，无 Docker）

适合不想安装 Docker 的轻量 VPS、树莓派、Debian/Ubuntu 服务器或软路由（支持 `x86_64/amd64` 与 `aarch64/arm64`，需要 `systemd` 及 glibc ≥ 2.39）。单包内已预置 `concord-webui`、`concord`、`libconcord_tsnet.so` 与全套 Geodata，一次下载校验即可运行。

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

### 2. 常用运维命令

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

### 3. 一键干净卸载（零残留）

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

## 致谢与开源协议

- 代理核心：[concord-net/concord](https://github.com/concord-net/concord)（高性能 Rust Clash 兼容核心）
- 界面设计灵感：[concord-net/FlClash](https://github.com/concord-net/FlClash)

本项目遵循与 Concord 一致的 **[GNU General Public License v3.0 (GPL-3.0)](LICENSE)** 开源协议。
