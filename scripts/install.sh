#!/usr/bin/env bash
set -euo pipefail

REPO="LastNever/concord-client"
VERSION="${CONCORD_CLIENT_VERSION:-latest}"
WEB_PORT="${CONCORD_WEB_PORT:-}"
WEB_SECRET="${CONCORD_WEB_SECRET:-}"
DATA_DIR="${CONCORD_DATA_DIR:-}"
PROXY="${CONCORD_PROXY:-}"
MIRROR="${CONCORD_GITHUB_MIRROR:-}"
NO_START=0

PORT_EXPLICIT=0
SECRET_EXPLICIT=0
DATA_DIR_EXPLICIT=0

SERVICE_NAME="concord-client"
SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
ENV_DIR="/etc/concord-client"
ENV_FILE="${ENV_DIR}/env"
BIN_DIR="/usr/local/bin"
LIB_DIR="/usr/local/lib/concord-client"
SHARE_DIR="/usr/local/share/concord-client"
GEODATA_DIR="${SHARE_DIR}/geodata"

info()  { printf '\033[1;34m[INFO]\033[0m %s\n' "$*"; }
ok()    { printf '\033[1;32m[OK]\033[0m %s\n' "$*"; }
warn()  { printf '\033[1;33m[WARN]\033[0m %s\n' "$*"; }
error() { printf '\033[1;31m[ERROR]\033[0m %s\n' "$*" >&2; }
die()   { error "$*"; exit 1; }

usage() {
  cat <<'EOF'
Usage: install.sh [OPTIONS]

Install or upgrade concord-client natively on Linux (systemd).

Options:
  --port <PORT>          Web UI port (default: 8080)
  --secret <SECRET>      Web UI login password (auto-generated if omitted)
  --data-dir <DIR>       Persistent data directory (default: /var/lib/concord-client)
  --version <TAG>        Release tag to install (default: latest)
  --proxy <URL>          HTTP/HTTPS/SOCKS5 proxy for curl (e.g. http://127.0.0.1:7890)
  --mirror <URL>         Optional GitHub download mirror prefix (e.g. https://ghfast.top)
  --no-start             Install files and systemd unit without starting the service
  -h, --help             Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --port)
      [[ $# -ge 2 ]] || die "--port requires a value"
      WEB_PORT="$2"; PORT_EXPLICIT=1; shift 2 ;;
    --secret)
      [[ $# -ge 2 ]] || die "--secret requires a value"
      WEB_SECRET="$2"; SECRET_EXPLICIT=1; shift 2 ;;
    --data-dir)
      [[ $# -ge 2 ]] || die "--data-dir requires a value"
      DATA_DIR="$2"; DATA_DIR_EXPLICIT=1; shift 2 ;;
    --version)
      [[ $# -ge 2 ]] || die "--version requires a value"
      VERSION="$2"; shift 2 ;;
    --proxy)
      [[ $# -ge 2 ]] || die "--proxy requires a value"
      PROXY="$2"; shift 2 ;;
    --mirror)
      [[ $# -ge 2 ]] || die "--mirror requires a value"
      MIRROR="$2"; shift 2 ;;
    --no-start)
      NO_START=1; shift ;;
    -h|--help)
      usage; exit 0 ;;
    *)
      die "Unknown option: $1 (use --help for usage)" ;;
  esac
done

[[ "$(uname -s)" == "Linux" ]] || die "This installer only supports Linux."
[[ "$(id -u)" -eq 0 ]] || die "Please run as root (e.g. curl ... | sudo bash)."

for cmd in curl tar sha256sum install; do
  command -v "$cmd" >/dev/null 2>&1 || die "Required command not found: $cmd"
done

HAS_SYSTEMD=0
if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  HAS_SYSTEMD=1
elif [[ "$NO_START" -eq 0 ]]; then
  die "systemd is required (or pass --no-start to install binaries without starting the service)."
fi

detect_arch() {
  local machine
  machine="$(uname -m)"
  case "$machine" in
    x86_64|amd64)  echo "amd64" ;;
    aarch64|arm64) echo "arm64" ;;
    *) die "Unsupported CPU architecture: ${machine} (supported: x86_64/amd64, aarch64/arm64)" ;;
  esac
}

ARCH="$(detect_arch)"
ASSET_NAME="concord-client-linux-${ARCH}.tar.gz"

build_download_url() {
  local path="$1"
  local base="https://github.com/${REPO}/releases"
  local full
  if [[ "$VERSION" == "latest" ]]; then
    full="${base}/latest/download/${path}"
  else
    full="${base}/download/${VERSION}/${path}"
  fi
  if [[ -n "$MIRROR" ]]; then
    local trimmed="${MIRROR%/}"
    echo "${trimmed}/${full}"
  else
    echo "$full"
  fi
}

CURL_ARGS=(-fsSL --retry 5 --retry-delay 2 --connect-timeout 15)
if [[ -n "$PROXY" ]]; then
  CURL_ARGS+=(-x "$PROXY")
fi

TMP_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

ASSET_URL="$(build_download_url "$ASSET_NAME")"
SUMS_URL="$(build_download_url "SHA256SUMS")"

info "Downloading ${ASSET_NAME} (version=${VERSION}, arch=${ARCH})..."
curl "${CURL_ARGS[@]}" "$ASSET_URL" -o "${TMP_DIR}/${ASSET_NAME}" || die "Failed to download ${ASSET_URL}"
curl "${CURL_ARGS[@]}" "$SUMS_URL" -o "${TMP_DIR}/SHA256SUMS" || die "Failed to download ${SUMS_URL}"

info "Verifying SHA256 checksum..."
(
  cd "$TMP_DIR"
  grep -F " ${ASSET_NAME}" SHA256SUMS | sha256sum -c -
) || die "SHA256 verification failed for ${ASSET_NAME}"
ok "SHA256 checksum verified."

tar -xzf "${TMP_DIR}/${ASSET_NAME}" -C "$TMP_DIR"

[[ -f "${TMP_DIR}/concord-webui" ]] || die "Release archive missing concord-webui binary."
[[ -f "${TMP_DIR}/concord" ]] || die "Release archive missing concord binary."

IS_UPGRADE=0
WAS_ACTIVE=0
if [[ -f "${BIN_DIR}/concord-webui" || -f "$SERVICE_FILE" ]]; then
  IS_UPGRADE=1
fi
if [[ "$HAS_SYSTEMD" -eq 1 ]] && systemctl is-active --quiet "$SERVICE_NAME" 2>/dev/null; then
  WAS_ACTIVE=1
  info "Stopping existing ${SERVICE_NAME} service before upgrading..."
  systemctl stop "$SERVICE_NAME"
fi

info "Installing binaries and geodata templates..."
install -d -m 0755 "$BIN_DIR" "$LIB_DIR" "$SHARE_DIR" "$GEODATA_DIR" "$ENV_DIR"
install -m 0755 "${TMP_DIR}/concord-webui" "${BIN_DIR}/concord-webui"
install -m 0755 "${TMP_DIR}/concord" "${BIN_DIR}/concord"

if [[ -f "${TMP_DIR}/libconcord_tsnet.so" ]]; then
  install -m 0755 "${TMP_DIR}/libconcord_tsnet.so" "${LIB_DIR}/libconcord_tsnet.so"
fi

if [[ -f "${TMP_DIR}/concord-version" ]]; then
  install -m 0644 "${TMP_DIR}/concord-version" "${SHARE_DIR}/concord-version"
fi

if [[ -d "${TMP_DIR}/geodata" ]]; then
  for f in GeoSite.dat Country.mmdb ASN.mmdb; do
    if [[ -f "${TMP_DIR}/geodata/${f}" ]]; then
      install -m 0644 "${TMP_DIR}/geodata/${f}" "${GEODATA_DIR}/${f}"
    fi
  done
fi

if [[ -f "${TMP_DIR}/uninstall.sh" ]]; then
  install -m 0755 "${TMP_DIR}/uninstall.sh" "${BIN_DIR}/concord-client-uninstall"
fi

# Resolve existing config on upgrade so re-running install.sh preserves user settings.
upsert_env_key() {
  local file="$1"
  local key="$2"
  local val="$3"
  if grep -q "^${key}=" "$file" 2>/dev/null; then
    local escaped
    escaped="$(printf '%s' "$val" | sed 's/[&/\]/\\&/g')"
    sed -i "s|^${key}=.*|${key}=${escaped}|" "$file"
  else
    printf '%s=%s\n' "$key" "$val" >> "$file"
  fi
}

if [[ -f "$ENV_FILE" ]]; then
  info "Preserving existing configuration at ${ENV_FILE}"
  if [[ "$PORT_EXPLICIT" -eq 1 ]]; then
    upsert_env_key "$ENV_FILE" "CONCORD_WEB_PORT" "$WEB_PORT"
  fi
  if [[ "$SECRET_EXPLICIT" -eq 1 ]]; then
    upsert_env_key "$ENV_FILE" "CONCORD_WEB_SECRET" "$WEB_SECRET"
  fi
  if [[ "$DATA_DIR_EXPLICIT" -eq 1 ]]; then
    upsert_env_key "$ENV_FILE" "CONCORD_DATA_DIR" "$DATA_DIR"
  fi
  # Ensure native paths are set if missing
  grep -q "^CONCORD_BIN=" "$ENV_FILE" || printf 'CONCORD_BIN=%s\n' "${BIN_DIR}/concord" >> "$ENV_FILE"
  grep -q "^CONCORD_GEODATA_DIR=" "$ENV_FILE" || printf 'CONCORD_GEODATA_DIR=%s\n' "$GEODATA_DIR" >> "$ENV_FILE"
  chmod 0600 "$ENV_FILE"
else
  local_port="${WEB_PORT:-8080}"
  local_data_dir="${DATA_DIR:-/var/lib/concord-client}"
  {
    printf '# Concord Client runtime configuration\n'
    printf 'CONCORD_WEB_PORT=%s\n' "$local_port"
    printf 'CONCORD_DATA_DIR=%s\n' "$local_data_dir"
    printf 'CONCORD_CORE_ADDR=127.0.0.1:9090\n'
    printf 'CONCORD_BIN=%s\n' "${BIN_DIR}/concord"
    printf 'CONCORD_GEODATA_DIR=%s\n' "$GEODATA_DIR"
    if [[ -n "$WEB_SECRET" ]]; then
      printf 'CONCORD_WEB_SECRET=%s\n' "$WEB_SECRET"
    fi
  } > "$ENV_FILE"
  chmod 0600 "$ENV_FILE"
fi

# Read effective values from ENV_FILE for data dir creation & health check
EFFECTIVE_PORT="$(grep -E '^CONCORD_WEB_PORT=' "$ENV_FILE" | tail -n1 | cut -d= -f2- || true)"
EFFECTIVE_PORT="${EFFECTIVE_PORT:-8080}"
EFFECTIVE_DATA_DIR="$(grep -E '^CONCORD_DATA_DIR=' "$ENV_FILE" | tail -n1 | cut -d= -f2- || true)"
EFFECTIVE_DATA_DIR="${EFFECTIVE_DATA_DIR:-/var/lib/concord-client}"
EFFECTIVE_SECRET_SET="$(grep -E '^CONCORD_WEB_SECRET=.+' "$ENV_FILE" >/dev/null 2>&1 && echo 1 || echo 0)"

install -d -m 0755 "${EFFECTIVE_DATA_DIR}/state" "${EFFECTIVE_DATA_DIR}/concord"

info "Installing systemd unit at ${SERVICE_FILE}..."
cat > "$SERVICE_FILE" <<EOF
[Unit]
Description=Concord Client (Rust Control Plane & Proxy Core)
Documentation=https://github.com/${REPO}
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
EnvironmentFile=${ENV_FILE}
Environment=LD_LIBRARY_PATH=${LIB_DIR}
ExecStart=${BIN_DIR}/concord-webui
Restart=on-failure
RestartSec=3s
LimitNOFILE=1048576
KillMode=control-group
TimeoutStopSec=15

[Install]
WantedBy=multi-user.target
EOF
chmod 0644 "$SERVICE_FILE"

if [[ "$HAS_SYSTEMD" -eq 1 ]]; then
  systemctl daemon-reload
fi

if [[ "$NO_START" -eq 1 ]]; then
  ok "Installation complete (--no-start specified)."
  echo "  Start manually with: systemctl enable --now ${SERVICE_NAME}"
  exit 0
fi

info "Enabling and starting ${SERVICE_NAME}..."
systemctl enable --now "$SERVICE_NAME"

HEALTH_URL="http://127.0.0.1:${EFFECTIVE_PORT}/healthz"
READY=0
for _ in $(seq 1 20); do
  if curl -fsS --noproxy '*' "$HEALTH_URL" >/dev/null 2>&1; then
    READY=1
    break
  fi
  sleep 1
done

HOST_IP="$(hostname -I 2>/dev/null | awk '{print $1}' || true)"
HOST_IP="${HOST_IP:-127.0.0.1}"

echo ""
if [[ "$READY" -eq 1 ]]; then
  if [[ "$IS_UPGRADE" -eq 1 ]]; then
    ok "concord-client upgraded and healthy!"
  else
    ok "concord-client installed and healthy!"
  fi
else
  warn "Service started but ${HEALTH_URL} did not respond within 20s."
  warn "Check logs with: journalctl -u ${SERVICE_NAME} -n 50 --no-pager"
fi

echo "  Web UI:      http://${HOST_IP}:${EFFECTIVE_PORT}"
echo "  Config file: ${ENV_FILE}"
echo "  Data dir:    ${EFFECTIVE_DATA_DIR}"
if [[ "$EFFECTIVE_SECRET_SET" -eq 1 ]]; then
  echo "  Auth secret: configured via CONCORD_WEB_SECRET in ${ENV_FILE}"
elif [[ -f "${EFFECTIVE_DATA_DIR}/state/web_secret" ]]; then
  echo "  Auth secret: auto-generated at ${EFFECTIVE_DATA_DIR}/state/web_secret"
  echo "               (run: sudo cat ${EFFECTIVE_DATA_DIR}/state/web_secret)"
else
  echo "  Auth secret: check logs with: journalctl -u ${SERVICE_NAME} | grep 'Web UI secret'"
fi
echo "  Manage:      systemctl {status|restart|stop} ${SERVICE_NAME}"
echo "  Logs:        journalctl -u ${SERVICE_NAME} -f"
echo "  Uninstall:   sudo concord-client-uninstall"
