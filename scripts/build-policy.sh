#!/usr/bin/env bash
set -euo pipefail
service="$(cd "$(dirname "$0")/.." && pwd)"
# Use the source of the exact dependency compiled into this server.
manifest="$(cargo metadata --manifest-path "$service/Cargo.toml" --locked --format-version 1 |
  python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "report-policy"))')"
bash "$(dirname "$manifest")/build.sh" "$@"
