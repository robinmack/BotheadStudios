#!/usr/bin/env bash
# Run the greenfield engine test suite from a fixed entrypoint, so it can be permission-allow-listed
# (`bash integrity-engine/scripts/test.sh`) without triggering a bash-expansion prompt every run.
#
# Usage:
#   bash scripts/test.sh                # FULL suite — all 136 tests (the deploy gate)
#   bash scripts/test.sh --fast         # fast inner loop — skips the 5 long integration tests
#   bash scripts/test.sh furrow         # only tests matching a filter (passed straight through)
#   bash scripts/test.sh --fast furrow  # both: fast group intersected with a filter
#
# --fast skips ONLY the five long-running numerical-integration tests (each >1s; together they are
# essentially the entire ~24s wall-time). It never weakens or drops any assertion — it is a subset
# for the "edit → test → repeat" loop. ALWAYS run the full suite (no --fast) before deploying.
# The five excluded: the three giant-impact disk-lofting tests (an_oblique_theia / the_birth_scene /
# provenance), the SPH hydrostatic-balance test (sph_air_field), and the dropped-moon impact test
# (the SPH-side pin in gpu_sph, ~9s; it replaced the CPU Aggregate one when that path retired).
#
# Prefers cargo-nextest when installed (parallel execution + per-test timing); falls back to
# `cargo test` otherwise. nextest does not run doctests; this crate currently has none, so there is
# no separate --doc step. Tests build at opt-level = 3 (see [profile.test] in the workspace
# Cargo.toml) — the suite is runtime-bound, so that is a ~8x wall-time win.
#
# Prints just the result/error lines; the full output is saved to /tmp/gf-test.log.
set -uo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Inside the memory-capped scope, always (scripts/capped.sh says why and states the cap).
if [ -z "${INTEGRITY_CAPPED:-}" ]; then
  exec bash scripts/capped.sh bash scripts/test.sh "$@"
fi

# The long-running integration tests. `terminal_velocity` joined them 2026-09-15 (docs/46 row 85): a
# single blade falling for 0.3 s of sim time is ~700,000 steps at this member's timestep and costs ~12 s.
# It is here rather than `#[ignore]`d on purpose — an ignored test is an orphan (row 82), and this one
# guards the half of the pile that WORKS (free fall to terminal velocity) while the contact half is
# still NaN, so it must keep running or that half can regress unnoticed.
# The five original long-running integration tests. Kept in one place, in both the nextest filterset syntax
# and the libtest --skip form, so --fast means the same thing on either runner.
SLOW_FILTER='test(theia) | test(birth_scene) | test(provenance) | test(sph_air_field) | test(dropped_moon_impact) | test(terminal_velocity)'
SLOW_SKIPS=(--skip theia --skip birth_scene --skip provenance --skip sph_air_field --skip dropped_moon_impact --skip terminal_velocity)

fast=0
args=()
for a in "$@"; do
  if [[ "$a" == "--fast" ]]; then fast=1; else args+=("$a"); fi
done

# Expanding an EMPTY array with "${args[@]}" is an unbound-variable error under `set -u` on bash 3.2
# (macOS's /bin/bash), so a bare `bash scripts/test.sh` died before running anything. The
# ${args[@]+"${args[@]}"} form expands to nothing when the array is empty and to the quoted elements
# otherwise, on every bash. Used at all four call sites below.

if command -v cargo-nextest >/dev/null 2>&1; then
  if [[ $fast -eq 1 ]]; then
    cargo nextest run -p engine -E "not ($SLOW_FILTER)" ${args[@]+"${args[@]}"}
  else
    cargo nextest run -p engine ${args[@]+"${args[@]}"}
  fi
else
  if [[ $fast -eq 1 ]]; then
    cargo test -p engine ${args[@]+"${args[@]}"} -- "${SLOW_SKIPS[@]}"
  else
    cargo test -p engine ${args[@]+"${args[@]}"}
  fi
fi 2>&1 | tee /tmp/gf-test.log \
  | grep -E "test result:|Summary|FAIL|error\[|^error:|FAILED|panicked|warning: unused" | tail -40
status="${PIPESTATUS[0]}"
echo "--- test exit ${status} · full log: /tmp/gf-test.log ---"

# **`mod app` IS NOT COMPILED BY ANY OF THE ABOVE.** The scene structs (`Terra`, `OrbitDemo`, `Ground`)
# live behind `#[cfg(target_arch = "wasm32")]`, so a native `cargo check --all-targets` is GREEN for code
# that does not build — CLAUDE.md rule 3 has warned about this in prose for months and it caught us again
# on 2026-07-25: Sean's one-Earth step removed `EARTH_RADIUS_M`, three readers survived inside `mod app`,
# native check passed, and only the wasm target found them. Prose is not a gate; this is.
#
# `cargo check` (not `build`) against wasm32 is the cheap form — it type-checks every scene without
# emitting or running wasm-bindgen, so it costs seconds after the first run. Skipped under --fast to keep
# the edit→test loop tight; the full run IS the deploy gate, so it never ships unchecked.
# ★ It runs under --fast too (2026-12-27). It was skipped there "to keep the inner loop short",
# and three commits that did not compile for the browser were pushed on fast runs alone (a
# uniform array of a size the browser build's `bytemuck` holds no array of).
if [[ $status -eq 0 ]]; then
  echo "--- compiling mod app (wasm32) — the browser HOST a native check cannot see ---"
  # Run it BARE and read $? directly. The first version piped straight into `grep` inside an `if !`,
  # which reads the status of the *grep*, not of cargo — so it printed the compiler errors and then
  # reported success. A gate that prints a failure and exits 0 is worse than no gate: it teaches you
  # to trust it. Caught only by deliberately breaking `mod app` and checking the run went red.
  cargo check --quiet --lib --target wasm32-unknown-unknown \
    --manifest-path crates/engine/Cargo.toml > /tmp/gf-wasm.log 2>&1
  wstatus=$?
  if [[ $wstatus -ne 0 ]]; then
    grep -E "^error" -A 6 /tmp/gf-wasm.log | head -40 >&2
    echo "--- mod app FAILED to compile for wasm32 (exit ${wstatus}) · log: /tmp/gf-wasm.log ---" >&2
    status="$wstatus"
  else
    echo "--- mod app compiles ---"
  fi
fi

# ★ THE BROWSER'S VERDICT (2026-12-28, docs/46 row 118). A native device accepts WGSL a browser
# refuses, and neither the tests nor the wasm compile above parse a shader by a browser's rules:
# the page drew nothing for five commits and every check here was green. Whenever the whole
# suite is run (full or --fast, no filter) the built page is loaded in a real browser and any
# shader or validation message, or an empty frame, fails the run. CI has no device and no
# display; there, and only there, it is skipped and says so.
if [[ $status -eq 0 && ${#args[@]} -eq 0 ]]; then
  if [[ -n "${CI:-}" ]]; then
    echo "--- browser gate: SKIPPED (CI has no device); it must have run where this was pushed from ---"
  else
    bash scripts/browser-gate.sh 2>&1 | grep -E "browser gate" | tail -12
    bstatus="${PIPESTATUS[0]}"
    if [[ $bstatus -ne 0 ]]; then
      status="$bstatus"
    fi
  fi
fi

exit "${status}"
