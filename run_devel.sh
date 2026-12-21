#!/usr/bin/env bash
#
# Compile the frontend to wasm, serve it on a development web page, and rebuild
# it when the sources change.
#
# Usage: ./run_devel.sh [trunk serve options, e.g. --release or --open]
#
# Environment variables:
#   PORT  port of the web page (default: 8080)
#
# The URL of chimitheque_back (http://127.0.0.1:8083) is set in devel/Trunk.toml.
set -euo pipefail

if ! command -v trunk >/dev/null; then
    echo "trunk is missing, install it with: cargo install --locked trunk" >&2
    exit 1
fi

cd "$(dirname "${BASH_SOURCE[0]}")/devel"

exec trunk serve \
    --port "${PORT:-8080}" \
    "$@"
