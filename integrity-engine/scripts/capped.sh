#!/usr/bin/env bash
# Run a command inside a memory-capped scope, so a run that grows without bound fails
# ITSELF instead of the machine.
#
# WHY THIS EXISTS (docs/46 row 118). On 2026-12-25 a device gate reached 120 GB resident;
# the kernel killed it and the whole terminal session with it, uncommitted work included.
# This machine also serves the public sites and other services: what a test may take from
# them is stated HERE, once, and nowhere else.
#
# Usage:  bash scripts/capped.sh <command> [args...]
#
# `scripts/test.sh` and `scripts/gates.sh` put themselves through this; a device gate
# (`Terra::headless` in a test build) refuses to start outside a capped scope. The engine
# reads the same limit (`clock::host_bytes_free`), so a set sized by memory sees the cap.
#
# Where there is no user systemd to make a scope (CI's runner), the command runs as it is:
# CI has no device and its runner is its own machine.
set -uo pipefail

# THE CAP. One figure for the whole repository. 24 GiB is about a fifth of this
# workstation's 125 GB: the largest gate peaks at 8.4 GB (the one-mesh reference, measured
# 2026-12-25), so nothing sound is refused, and four fifths stay with everything else here.
: "${INTEGRITY_MEMORY_CAP:=24G}"

if [ "${INTEGRITY_CAPPED:-}" = "$INTEGRITY_MEMORY_CAP" ]; then
  exec "$@"
fi
if command -v systemd-run >/dev/null 2>&1 && systemctl --user show-environment >/dev/null 2>&1; then
  export INTEGRITY_CAPPED="$INTEGRITY_MEMORY_CAP"
  exec systemd-run --user --scope --quiet --collect \
    -p MemoryMax="$INTEGRITY_MEMORY_CAP" -p MemorySwapMax=0 -- "$@"
fi
if [ -z "${CI:-}" ]; then
  echo "capped.sh: no user systemd here to cap memory, and this is not CI: refusing to run bare." >&2
  exit 3
fi
exec "$@"
