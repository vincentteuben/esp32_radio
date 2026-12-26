#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-fast}" in
  fast)
    export PYTHONDONTWRITEBYTECODE=1
    python3 -m unittest discover -s tools -p 'test_*.py' -v
    TMP="$(mktemp -d)"
    trap 'rm -rf "$TMP"' EXIT
    rustc +stable --edition=2021 --test firmware/src/protocol.rs -O -o "$TMP/protocol"
    "$TMP/protocol"
    ;;
  rf)
    pio run -e rf_s3 -t rf_build
    ;;
  *)
    echo "Usage: ./build.sh [fast|rf]" >&2
    exit 2
    ;;
esac
