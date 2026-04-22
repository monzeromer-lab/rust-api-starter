#!/usr/bin/env bash
# Simple throughput / latency benchmark against a running instance.
#
# Usage:
#   ./benches/run.sh                            # assumes http://localhost:8080
#   BASE_URL=https://api.example.com ./benches/run.sh
#
# Dependencies: `oha` (https://github.com/hatoo/oha) or fall back to `wrk`.
# Install oha:
#   cargo install oha
#
# Writes the headline numbers to stdout. Record them in README.md#benchmarks
# once you have a stable measurement on your reference hardware.

set -euo pipefail

BASE_URL=${BASE_URL:-http://localhost:8080}
DURATION=${DURATION:-30s}
CONNECTIONS=${CONNECTIONS:-100}

echo "Target:     $BASE_URL"
echo "Duration:   $DURATION"
echo "Connections: $CONNECTIONS"
echo

# Health endpoint: no DB access, no auth. Tests the server + middleware stack.
if command -v oha >/dev/null 2>&1; then
    echo "=== /health (oha) ==="
    oha --no-tui -z "$DURATION" -c "$CONNECTIONS" "$BASE_URL/health"
elif command -v wrk >/dev/null 2>&1; then
    echo "=== /health (wrk) ==="
    wrk -t4 -c"$CONNECTIONS" -d"$DURATION" "$BASE_URL/health"
else
    echo "Neither 'oha' nor 'wrk' is installed."
    echo "Install oha:  cargo install oha"
    echo "Install wrk:  sudo apt install wrk   # or equivalent"
    exit 1
fi

echo
echo "For authenticated endpoint benchmarks, log in first and set BEARER:"
echo "  BEARER=\$(curl -s -X POST \$BASE_URL/auth/login ... | jq -r .access_token)"
echo "  oha -z \$DURATION -c \$CONNECTIONS -H \"Authorization: Bearer \$BEARER\" \$BASE_URL/users/me"
