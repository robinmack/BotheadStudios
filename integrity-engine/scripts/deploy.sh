#!/usr/bin/env bash
#
# deploy.sh — build the Integrity engine web app and publish it to https://integrity.bothead.net.
#
# HOSTING (see docs/29-deployment.md). The live site is a STATIC build, served like the macklepenny
# sites:
#   • `npm run build` emits web/dist — a release-wasm + Vite bundle with content-hashed /assets.
#   • This script syncs web/dist → /var/www/integrity (ratwood-owned; no sudo needed).
#   • nginx (/etc/nginx/conf.d/integrity.bothead.net.conf) serves that dir on :8080, routing by Host.
#   • The Cloudflare tunnel (/etc/cloudflared/config.yml) maps integrity.bothead.net → localhost:8080;
#     TLS terminates at Cloudflare's edge, so nginx listens on plain :8080.
# No server restart is needed — it is static files. nginx sends `no-cache` on HTML and `immutable` on
# /assets, so a freshly-shipped index.html immediately points browsers at the new hashed assets
# (the server-side half of cache-busting).
#
# Usage:  ./scripts/deploy.sh          (from anywhere; resolves its own paths)
#         DEST=/tmp/integrity-preview ./scripts/deploy.sh   (dry-run somewhere else)
#
# In Claude Code you can run this yourself with:  ! ./scripts/deploy.sh
set -euo pipefail

ENGINE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # …/integrity-engine
WEB_DIR="$ENGINE_DIR/web"
DIST="$WEB_DIR/dist"
DEST="${DEST:-/var/www/integrity}"

echo "▶ building release bundle (wasm:release + vite build) in $WEB_DIR …"
# **Say what is about to go live, and refuse to guess.** A deploy once shipped from a `main` that did not
# contain the work being deployed: the PR merge had failed ("base branch was modified"), a `;` let the
# deploy run regardless, and it printed a cheerful "deployed" over the previous release. The build step
# cannot tell — it builds whatever is checked out — so the check belongs here.
branch="$(git rev-parse --abbrev-ref HEAD)"
commit="$(git log --oneline -1)"
if [[ -n "$(git status --porcelain)" ]]; then
  echo "▶ deploying UNCOMMITTED work from $branch" >&2
else
  echo "▶ deploying $branch — $commit" >&2
fi
if [[ "$branch" == "main" ]]; then
  git fetch --quiet origin main 2>/dev/null || true
  if [[ -n "$(git log --oneline HEAD..origin/main 2>/dev/null)" ]]; then
    echo "deploy: REFUSING — origin/main is ahead of this checkout. Pull first, or you will publish" >&2
    echo "        an older build over a newer one." >&2
    exit 1
  fi
fi

( cd "$WEB_DIR" && npm run build )

[ -f "$DIST/index.html" ] || { echo "✗ build produced no $DIST/index.html — aborting" >&2; exit 1; }

echo "▶ publishing $DIST → $DEST"
mkdir -p "$DEST"
# --delete so stale content-hashed assets from prior builds don't accumulate; the build reproduces the
# full page set (index/terrain/orbit/twomoons/birth + assets), so nothing live is lost.
# ★ `--exclude=/shots/` — WITHOUT IT A DEPLOY SILENTLY UNDOES `publish-shots.sh`. The gallery lives at
# `/shots` on the live host and is written by that script; `--delete` was wiping it and restoring
# whatever stale copy happened to sit in `web/public/shots` on this disk. Robin, 2026-08-09: *"rig shots
# on the web hasn't updated in a while"* — they had not updated since 4 August, which is the last time
# that local directory was touched, and every deploy since had quietly reverted the gallery to it.
# **A body's height pyramid lives on the server and is NOT part of the bundle** (docs/73 §8.3):
# `bodies/<body>/height/` holds tiles derived by `tools/body-heights` from data kept outside the repo
# (up to gigabytes). The exclusion means this copy neither deletes them nor uploads over them; the
# README inside each says how to make them again.
# ★ **AND NOTHING UNDER `bodies/` IS EVER DELETED BY A DEPLOY** (docs/46 row 103). The exclusion
# above protected `bodies/*/height/` and nothing else: a body the bundle does not ship (the Moon)
# had its own folder offered for deletion on every deploy — rsync printed "cannot delete non-empty
# directory: bodies/moon" and was stopped only by the folder not being empty — and a second kind of
# derived tile beside `height/` would have been removed outright. The protect rule keeps every
# path under `bodies/` on the server; the bundle's own files there are still copied over.
rsync -a --delete --exclude=/shots/ --exclude='/bodies/*/height/' --filter='P /bodies/**' \
  "$DIST/" "$DEST/"

# **The gallery ships with the site.** Robin asked for the rig shots to be copied up "every so often";
# every so often is a thing someone has to remember, and this repo's habit is to make it structural
# instead. A deploy now publishes whatever the rigs last saw.
"$(dirname "${BASH_SOURCE[0]}")/publish-shots.sh" || echo "  (shots not published — continuing)"

echo "✓ deployed — live at https://integrity.bothead.net  (nginx :8080 via the Cloudflare tunnel)"
