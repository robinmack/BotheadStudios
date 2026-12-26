#!/usr/bin/env bash
# Run the DEVICE GATES (the `#[ignore = "needs a GPU adapter"]` tests of
# `native_render_tests`) one at a time, inside the memory-capped scope (scripts/capped.sh),
# and GRADE them. Local only: CI has no device.
#
# Usage:
#   bash scripts/gates.sh                 # every device gate
#   bash scripts/gates.sh grass meadow    # only gates whose name contains any of the words
#
# Each gate's whole output is kept in $GATES_LOG_DIR/<name>.log (default /tmp/gf-gates).
# One at a time on purpose: each holds a body's data and the device, and a gate that fails
# by memory must be nameable.
#
# EXIT: 0 every gate ran and passed; 1 a gate failed (named, with how it ended); 3 the
# harness failed (no build, or NO GATES FOUND: running nothing is never a pass).
set -uo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "${INTEGRITY_CAPPED:-}" ]; then
  exec bash scripts/capped.sh bash scripts/gates.sh "$@"
fi

: "${GATES_LOG_DIR:=/tmp/gf-gates}"
# The card the gates are measured on (two cards here; wgpu takes whichever comes first).
: "${MESA_VK_DEVICE_SELECT:=10de:2d04}"
: "${MOON_HEIGHTS_DIR:=/var/www/integrity/bodies/moon/height}"
export MESA_VK_DEVICE_SELECT MOON_HEIGHTS_DIR
mkdir -p "$GATES_LOG_DIR"

bin=$(cargo test --release -p engine --lib --no-run --message-format=json 2>"$GATES_LOG_DIR/_build.log" \
  | grep -o '"executable":"[^"]*"' | tail -1 | cut -d'"' -f4)
if [ -z "$bin" ] || [ ! -x "$bin" ]; then
  echo "gates: the test build failed; see $GATES_LOG_DIR/_build.log" >&2
  exit 3
fi
mapfile -t all < <("$bin" --ignored --list 2>/dev/null | sed -n 's/^\(native_render_tests::.*\): test$/\1/p')
gates=()
for g in "${all[@]}"; do
  if [ $# -eq 0 ]; then gates+=("$g"); continue; fi
  for w in "$@"; do case "$g" in *"$w"*) gates+=("$g"); break ;; esac; done
done
if [ ${#gates[@]} -eq 0 ]; then
  echo "gates: no device gate found (of ${#all[@]}): nothing ran, which is not a pass" >&2
  exit 3
fi

ok=0; bad=0
cd crates/engine
for g in "${gates[@]}"; do
  short=${g##*::}
  log="$GATES_LOG_DIR/$short.log"
  "$bin" "$g" --ignored --exact --nocapture >"$log" 2>&1
  status=$?
  if [ $status -eq 0 ] && grep -q "test result: ok. 1 passed" "$log"; then
    ok=$((ok + 1))
  else
    bad=$((bad + 1))
    # 137 = killed, which under the cap means memory.
    echo "FAIL $short (exit $status$([ $status -eq 137 ] && echo ', killed: the memory cap'))"
  fi
done
echo "gates: $ok passed, $bad failed, of ${#gates[@]} (cap $INTEGRITY_CAPPED; logs in $GATES_LOG_DIR)"
[ $bad -eq 0 ]
