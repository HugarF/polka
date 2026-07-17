#!/usr/bin/env bash
# На NixOS cargo-бинарники не видят X11/GL-библиотеки системы.
# steam-run даёт FHS-окружение со всеми нужными .so
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
BIN="$ROOT/target/release/media-rater"

if [[ ! -x "$BIN" ]]; then
  echo "Собираю release…"
  cargo build --release --manifest-path "$ROOT/Cargo.toml"
fi

if command -v steam-run >/dev/null 2>&1; then
  exec steam-run "$BIN" "$@"
fi

# Fallback: системные lib + типичные пути NixOS
export LD_LIBRARY_PATH="/run/current-system/sw/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$BIN" "$@"
