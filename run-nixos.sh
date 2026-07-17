#!/usr/bin/env bash
# =============================================================================
#  ТОЛЬКО ДЛЯ NixOS
#  На обычных дистрибутивах просто:  ./target/release/polka
#
#  Зачем: cargo-сборка на NixOS не видит libX11 / GL. steam-run даёт FHS.
# =============================================================================
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
BIN="$ROOT/target/release/polka"

if [[ ! -x "$BIN" ]]; then
  echo "Собираю release…"
  cargo build --release --manifest-path "$ROOT/Cargo.toml"
fi

if command -v steam-run >/dev/null 2>&1; then
  echo "NixOS: запуск через steam-run…"
  exec steam-run "$BIN" "$@"
fi

echo "Предупреждение: steam-run не найден, пробую LD_LIBRARY_PATH…"
export LD_LIBRARY_PATH="/run/current-system/sw/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$BIN" "$@"
