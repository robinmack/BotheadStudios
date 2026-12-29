#!/usr/bin/env bash
# ★ The browser's own verdict on the built page (web/rig/shader_gate.mjs says why): builds the
# page as it ships, serves it, loads it in a real browser on the render display, and fails on
# any shader or validation message, an empty frame, or a frame that is not the native one. `scripts/test.sh` runs this; it is not
# optional there. Needs the GPU-backed Xorg (scripts/start-render-xorg.sh).
#
# Usage: bash scripts/browser-gate.sh     (exit 0 = passed)
set -uo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "${INTEGRITY_CAPPED:-}" ]; then
  exec bash scripts/capped.sh bash scripts/browser-gate.sh "$@"
fi
export DISPLAY="${RENDER_DISPLAY:-:2}"
export MESA_VK_DEVICE_SELECT="${RENDER_VK:-10de:2d04}"
export PORT="${BROWSER_GATE_PORT:-5298}"
export OUT="${BROWSER_GATE_OUT:-/tmp/gf-browser-gate}"
mkdir -p "$OUT"
# The frame the page is held to, as this device draws it natively (web/rig/shader_gate.mjs).
export PAGE_FRAME_OUT="$OUT/native-frame.rgba"
rm -f "$PAGE_FRAME_OUT"
if ! GATES_LOG_DIR="$OUT/native" bash scripts/gates.sh the_frame_a_page_is_held_to > "$OUT/native.log" 2>&1 || [ ! -s "$PAGE_FRAME_OUT" ]; then
  tail -n 20 "$OUT/native.log" >&2
  echo "--- browser gate: no native frame to hold the page to · log: $OUT/native.log ---" >&2
  exit 1
fi
cd web
if ! npm run build > "$OUT/build.log" 2>&1; then
  tail -n 20 "$OUT/build.log" >&2
  echo "--- browser gate: the page did not BUILD · log: $OUT/build.log ---" >&2
  exit 1
fi
# The page is served the body's height and cover tiles from the site's own files, as a visitor
# is and as the native gates' host answers (`rig_host`, RIG_SITE_DIR): page and native stand on
# the same thing (docs/46 row 118).
export BODY_HEIGHTS_ROOT="${BODY_HEIGHTS_ROOT:-${RIG_SITE_DIR:-/var/www/integrity}/bodies}"
node node_modules/.bin/vite preview --port "$PORT" --strictPort --host 127.0.0.1 > "$OUT/serve.log" 2>&1 &
served=$!
trap 'kill "$served" 2>/dev/null' EXIT
for _ in $(seq 1 50); do
  curl -s -o /dev/null "http://127.0.0.1:$PORT/terra.html" && break
  sleep 0.2
done
node rig/shader_gate.mjs
status=$?
echo "--- browser gate exit ${status} ---"
exit "$status"
