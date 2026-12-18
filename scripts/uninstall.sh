#!/usr/bin/env bash
set -euo pipefail

KEEP_DATA=0
ASSUME_YES=0

SERVICE_NAME="concord-client"
SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
ENV_DIR="/etc/concord-client"
ENV_FILE="${ENV_DIR}/env"
BIN_WEBUI="/usr/local/bin/concord-webui"
BIN_CONCORD="/usr/local/bin/concord"
BIN_UNINSTALL="/usr/local/bin/concord-client-uninstall"
LIB_DIR="/usr/local/lib/concord-client"
SHARE_DIR="/usr/local/share/concord-client"
DEFAULT_DATA_DIR="/var/lib/concord-client"

info()  { printf '\033[1;34m[INFO]\033[0m %s\n' "$*"; }
ok()    { printf '\033[1;32m[OK]\033[0m %s\n' "$*"; }
warn()  { printf '\033[1;33m[WARN]\033[0m %s\n' "$*"; }
error() { printf '\033[1;31m[ERROR]\033[0m %s\n' "$*" >&2; }
die()   { error "$*"; exit 1; }

usage() {
  cat <<'EOF'
Usage: uninstall.sh [OPTIONS]

Cleanly uninstall concord-client and remove all installed binaries, systemd units,
configuration, and data with zero residue.

Options:
  --keep-data   Preserve /var/lib/concord-client (or custom CONCORD_DATA_DIR) and /etc/concord-client
  -y, --yes     Skip interactive confirmation prompt
  -h, --help    Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --keep-data)
      KEEP_DATA=1; shift ;;
    -y|--yes)
      ASSUME_YES=1; shift ;;
    -h|--help)
      usage; exit 0 ;;
    *)
      die "Unknown option: $1 (use --help for usage)" ;;
  esac
done

[[ "$(uname -s)" == "Linux" ]] || die "This uninstaller only supports Linux."
[[ "$(id -u)" -eq 0 ]] || die "Please run as root (e.g. sudo concord-client-uninstall)."

DATA_DIR="$DEFAULT_DATA_DIR"
if [[ -f "$ENV_FILE" ]]; then
  PARSED_DATA_DIR="$(grep -E '^CONCORD_DATA_DIR=' "$ENV_FILE" | tail -n1 | cut -d= -f2- | tr -d '\r' || true)"
  if [[ -n "$PARSED_DATA_DIR" ]]; then
    DATA_DIR="$PARSED_DATA_DIR"
  fi
fi

# Guard against accidental deletion of critical system paths
is_safe_data_dir() {
  local d="$1"
  case "$d" in
    ""|"/"|"/bin"|"/boot"|"/dev"|"/etc"|"/home"|"/lib"|"/lib64"|"/opt"|"/proc"|"/root"|"/run"|"/sbin"|"/srv"|"/sys"|"/tmp"|"/usr"|"/usr/local"|"/var"|"/var/lib")
      return 1 ;;
    *)
      return 0 ;;
  esac
}

if [[ "$ASSUME_YES" -eq 0 && -t 0 ]]; then
  echo "This will uninstall ${SERVICE_NAME}:"
  echo "  - Stop & disable systemd service: ${SERVICE_NAME}"
  echo "  - Remove binaries & assets: ${BIN_WEBUI}, ${BIN_CONCORD}, ${LIB_DIR}, ${SHARE_DIR}"
  if [[ "$KEEP_DATA" -eq 1 ]]; then
    echo "  - Keep config & data: ${ENV_DIR}, ${DATA_DIR}"
  else
    echo "  - Remove config & data: ${ENV_DIR}, ${DATA_DIR}"
  fi
  printf 'Continue? [y/N] '
  read -r answer
  case "$answer" in
    y|Y|yes|YES) ;;
    *) info "Uninstall cancelled."; exit 0 ;;
  esac
fi

# 1. Stop and disable systemd service
if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  if systemctl list-unit-files "${SERVICE_NAME}.service" >/dev/null 2>&1; then
    info "Stopping and disabling ${SERVICE_NAME}.service..."
    systemctl disable --now "$SERVICE_NAME" 2>/dev/null || true
  fi
fi

# Ensure no stray concord-webui or /usr/local/bin/concord child processes remain
stop_stray_processes() {
  local pids=""
  if command -v pgrep >/dev/null 2>&1; then
    pids="$(pgrep -f "(^|/)(concord-webui|/usr/local/bin/concord)(\s|$)" 2>/dev/null || true)"
  fi
  if [[ -n "$pids" ]]; then
    info "Stopping remaining concord processes..."
    for pid in $pids; do
      [[ "$pid" == "$$" ]] && continue
      kill -TERM "$pid" 2>/dev/null || true
    done
    sleep 1
    for pid in $pids; do
      [[ "$pid" == "$$" ]] && continue
      if kill -0 "$pid" 2>/dev/null; then
        kill -KILL "$pid" 2>/dev/null || true
      fi
    done
  fi
}
stop_stray_processes

# 2. Remove systemd unit and reload daemon
if [[ -f "$SERVICE_FILE" ]]; then
  info "Removing ${SERVICE_FILE}..."
  rm -f "$SERVICE_FILE"
fi
if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  systemctl daemon-reload
  systemctl reset-failed "$SERVICE_NAME" 2>/dev/null || true
fi

# 3. Remove binaries, libraries, shared assets, and uninstall command
info "Removing binaries and shared files..."
rm -f "$BIN_WEBUI" "$BIN_CONCORD" "$BIN_UNINSTALL"
rm -rf "$LIB_DIR" "$SHARE_DIR"

# 4. Remove configuration and data unless --keep-data
if [[ "$KEEP_DATA" -eq 0 ]]; then
  info "Removing configuration and data directories..."
  rm -rf "$ENV_DIR"
  if is_safe_data_dir "$DATA_DIR"; then
    rm -rf "$DATA_DIR"
  else
    warn "Refusing to delete unsafe CONCORD_DATA_DIR path: ${DATA_DIR}"
  fi
else
  info "Preserving ${ENV_DIR} and ${DATA_DIR} (--keep-data)."
fi

# 5. Post-uninstall residue verification
RESIDUE=0
check_absent() {
  local target="$1"
  if [[ -e "$target" || -L "$target" ]]; then
    warn "Leftover path still exists: ${target}"
    RESIDUE=1
  fi
}

check_absent "$SERVICE_FILE"
check_absent "$BIN_WEBUI"
check_absent "$BIN_CONCORD"
check_absent "$BIN_UNINSTALL"
check_absent "$LIB_DIR"
check_absent "$SHARE_DIR"
if [[ "$KEEP_DATA" -eq 0 ]]; then
  check_absent "$ENV_DIR"
  if is_safe_data_dir "$DATA_DIR"; then
    check_absent "$DATA_DIR"
  fi
fi

if command -v pgrep >/dev/null 2>&1; then
  STRAY="$(pgrep -f "(^|/)(concord-webui|/usr/local/bin/concord)(\s|$)" 2>/dev/null | grep -v "^$$\$" || true)"
  if [[ -n "$STRAY" ]]; then
    warn "Stray process still running (PIDs: ${STRAY})"
    RESIDUE=1
  fi
fi

echo ""
if [[ "$RESIDUE" -eq 0 ]]; then
  ok "concord-client completely uninstalled (0 processes, 0 systemd units, 0 leftover files)."
  if [[ "$KEEP_DATA" -eq 1 ]]; then
    echo "  Preserved config: ${ENV_DIR}"
    echo "  Preserved data:   ${DATA_DIR}"
  fi
else
  die "Uninstall finished with warnings above; please inspect remaining items."
fi
