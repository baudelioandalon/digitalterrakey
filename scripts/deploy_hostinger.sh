#!/usr/bin/env bash
# Deploy DigitalTerraKey static landing page (web/) to Hostinger over verified SSH.
# Configure HOSTINGER_SSH_USER, HOSTINGER_SSH_HOST, HOSTINGER_SSH_PORT, HOSTINGER_REMOTE_PATH,
# and HOSTINGER_BASE_URL via environment or a gitignored .env.hostinger file.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE="$ROOT/web"

_OVERRIDE_SSH_HOST="${HOSTINGER_SSH_HOST:-}"
_OVERRIDE_SSH_PORT="${HOSTINGER_SSH_PORT:-}"
_OVERRIDE_SSH_USER="${HOSTINGER_SSH_USER:-}"
_OVERRIDE_REMOTE_PATH="${HOSTINGER_REMOTE_PATH:-}"
_OVERRIDE_BASE_URL="${HOSTINGER_BASE_URL:-}"

if [[ -f "$ROOT/.env.hostinger" ]]; then
  # shellcheck disable=SC1091
  source "$ROOT/.env.hostinger"
fi

[[ -n "$_OVERRIDE_SSH_HOST" ]] && HOSTINGER_SSH_HOST="$_OVERRIDE_SSH_HOST"
[[ -n "$_OVERRIDE_SSH_PORT" ]] && HOSTINGER_SSH_PORT="$_OVERRIDE_SSH_PORT"
[[ -n "$_OVERRIDE_SSH_USER" ]] && HOSTINGER_SSH_USER="$_OVERRIDE_SSH_USER"
[[ -n "$_OVERRIDE_REMOTE_PATH" ]] && HOSTINGER_REMOTE_PATH="$_OVERRIDE_REMOTE_PATH"
[[ -n "$_OVERRIDE_BASE_URL" ]] && HOSTINGER_BASE_URL="$_OVERRIDE_BASE_URL"

DRY_RUN=0
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    *)
      echo "Uso: $0 [--dry-run]" >&2
      exit 2
      ;;
  esac
done

SSH_HOST="${HOSTINGER_SSH_HOST:?Define HOSTINGER_SSH_HOST (o .env.hostinger)}"
SSH_PORT="${HOSTINGER_SSH_PORT:-65002}"
SSH_USER="${HOSTINGER_SSH_USER:?Define HOSTINGER_SSH_USER (o .env.hostinger)}"
REMOTE_PATH="${HOSTINGER_REMOTE_PATH:-domains/digitalterrakey.com/public_html}"
BASE_URL="${HOSTINGER_BASE_URL:-https://digitalterrakey.com}"

[[ -f "$SOURCE/index.html" ]] || { echo "Falta $SOURCE/index.html" >&2; exit 1; }
[[ -f "$SOURCE/.htaccess" ]] || { echo "Falta $SOURCE/.htaccess" >&2; exit 1; }

SSH_ARGS=(ssh -p "$SSH_PORT" -o BatchMode=yes -o StrictHostKeyChecking=yes)
if [[ -n "${HOSTINGER_KNOWN_HOSTS:-}" && -f "${HOSTINGER_KNOWN_HOSTS}" ]]; then
  SSH_ARGS+=(-o "UserKnownHostsFile=${HOSTINGER_KNOWN_HOSTS}")
fi
printf -v SSH_COMMAND '%q ' "${SSH_ARGS[@]}"

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "Dry-run hacia ${SSH_USER}@${SSH_HOST}:${REMOTE_PATH}/"
  rsync -az --delete --dry-run --exclude=.DS_Store --human-readable --itemize-changes \
    -e "$SSH_COMMAND" "$SOURCE/" "${SSH_USER}@${SSH_HOST}:${REMOTE_PATH}/"
  exit 0
fi

"${SSH_ARGS[@]}" "${SSH_USER}@${SSH_HOST}" "test -d '$REMOTE_PATH'" || {
  echo "No existe '$REMOTE_PATH' en Hostinger. Agrega el dominio en hPanel o crea la ruta remota primero." >&2
  exit 1
}

rsync -az --delete --exclude=.DS_Store --human-readable --itemize-changes \
  -e "$SSH_COMMAND" "$SOURCE/" "${SSH_USER}@${SSH_HOST}:${REMOTE_PATH}/"

code="$(curl -sS -o /dev/null -w '%{http_code}' -L --connect-timeout 10 "$BASE_URL/" || true)"
echo "Verificacion $BASE_URL/ -> HTTP $code"
[[ "$code" == "200" ]] || { echo "Error HTTP ($code) verificando $BASE_URL/" >&2; exit 1; }
