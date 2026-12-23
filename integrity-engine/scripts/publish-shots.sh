#!/usr/bin/env bash
# **Publish rig shots to the live site WITHOUT rebuilding it.**
#
# Robin (2026-08-04): *"Can we find a way to set up a photo gallery of your PNGs accessible from
# integrity.bothead.net with newest at the top, thumbnails that expand when clicked… I think that would
# be helpful for me to see what you see without requiring a full deployment."*
#
# So this copies PNGs and writes a manifest. It touches nothing else — no wasm build, no vite build, no
# HTML. `gallery.html` itself deploys once with the site and then just reads whatever manifest is there.
#
# ★★ THE GALLERY IS ADDITIVE (Robin, 2026-11-07: *"we should not be removing items from the gallery with
# deployments"*). A publish ADDS what the sources hold and REFRESHES a shot that already exists under the
# same name; it never removes a shot because the sources no longer mention it. `/tmp/rigshot` does not
# survive a reboot and holds only the rigs that happened to run last, so "replace the gallery with the
# sources" meant every deploy re-decided what the gallery was from whatever `/tmp` held that day — and on
# 2026-10-24 that was nothing, and the gallery was erased. The live directory is the ONLY copy of most of
# what it shows. To remove a shot deliberately: `rm` it from `$DEST` and re-run this script for the manifest.
# The one thing that still removes is the size bound below, oldest first, and it names what it dropped.
#
#   scripts/publish-shots.sh            # publish to the live site (needs the deploy dir writable)
#   DEST=web/public/shots scripts/publish-shots.sh   # publish locally, for `npx vite`
#
# Newest first, grouped by run so a descent ladder or an A/B pair reads as one thing.
set -euo pipefail
cd "$(dirname "$0")/.."

DEST="${DEST:-/var/www/integrity/shots}"
SOURCES=("${RIGSHOT_DIR:-/tmp/rigshot}" "web/shots")
# ★★ NO BOUND BY DEFAULT: THE GALLERY KEEPS EVERYTHING (Robin, 2026-12-23: *"Keep them all"* and
# *"we can extend gallery cap"*). The live directory is the only copy of most of what it shows, and a
# publish used to remove the oldest shots past 160. It removes nothing now. A bound exists only when
# it is asked for on the command line (`SHOTS_KEEP=N`), and then the run names every shot it dropped
# (AGENTS.md: no silent caps). Removing evidence is Robin's decision, not a publish's.
KEEP="${SHOTS_KEEP:-}"

mkdir -p "$DEST"

# ★ SUBDIRECTORIES TOO. Rigs are routinely run with `OUT=/tmp/rigshot/<run>`, which puts every shot one
# level down — so the old `-maxdepth 1` scan silently found NONE of them. Measured 2026-08-09: 225 of
# 400 PNGs were visible to it, and every shot from that day's work was in the invisible 175.
# A subdirectory's name is prefixed onto the file, because `ground/flora-1p5m.png` and
# `grass/flora-1p5m.png` are different pictures of the same pose and the whole point is telling them
# apart.
tmp_list="$(mktemp)"
for src in "${SOURCES[@]}"; do
  [ -d "$src" ] || continue
  # ★ MOVIES TOO (2026-09-20). `CLAUDE.md` rule 4b: **motion is a property of the SEQUENCE, not of any
  # frame** — a still cannot show a stutter, a freeze, a pop or a teleport, which are exactly the
  # failures worth reviewing. A gallery that can only carry stills can only carry half the evidence.
  find "$src" \( -name '*.png' -o -name '*.mp4' \) -printf '%T@\t%p\n' 2>/dev/null >> "$tmp_list" || true
done
total=$(wc -l < "$tmp_list")
# ★★ NOTHING TO PUBLISH MEANS THE GALLERY KEEPS WHAT IT HAS (2026-10-24). "Start clean" used to run
# BEFORE this list was built, so a publish with empty sources — which is every deploy after a reboot,
# because `/tmp/rigshot` does not survive one — erased every shot on the live site and wrote an empty
# manifest. That is how the haystack still and movie vanished on 2026-10-24: the deploy that had been
# asked for called this script, found nothing in `/tmp`, and deleted the gallery it was meant to
# refresh. Commit 103e7aa closed one door to this failure (the rsync --delete); this was the other.
# Refuse, and say so — an empty publish is not a request to empty the gallery.
if [ "$total" -eq 0 ]; then
  existing=$(find "$DEST" -maxdepth 1 \( -name '*.png' -o -name '*.mp4' \) 2>/dev/null | wc -l)
  echo "  publish-shots: nothing to publish (sources: ${SOURCES[*]}); the gallery keeps its $existing file(s)"
  rm -f "$tmp_list"
  exit 0
fi
# Copy in, newest first. A shot that already exists under the same name is refreshed (cp overwrites);
# a shot that exists only in the gallery is left exactly where it is. Nothing here deletes.
n=0
n_png=0
n_vid=0
n_new=0
while IFS=$'\t' read -r _mt f; do
  [ -n "$f" ] || continue
  base="$(basename "$f")"
  parent="$(basename "$(dirname "$f")")"
  case "$parent" in
    rigshot|shots) name="$base" ;;
    *) name="${parent}-${base}" ;;
  esac
  [ -e "$DEST/$name" ] || n_new=$((n_new + 1))
  cp -p "$f" "$DEST/$name"
  n=$((n + 1))
  case "$name" in
    *.mp4) n_vid=$((n_vid + 1)) ;;
    *) n_png=$((n_png + 1)) ;;
  esac
done < <(sort -rn "$tmp_list")
rm -f "$tmp_list"

# The bound, applied to the whole gallery and said out loud, by name.
dropped=0
[ -n "$KEEP" ] && while IFS=$'\t' read -r _mt f; do
  [ -n "$f" ] || continue
  echo "  dropped (older than the $KEEP newest; SHOTS_KEEP=$KEEP): $(basename "$f")"
  rm -f "$f"
  dropped=$((dropped + 1))
done < <(find "$DEST" -maxdepth 1 \( -name '*.png' -o -name '*.mp4' \) -printf '%T@\t%p\n' | sort -rn | tail -n +"$((KEEP + 1))")
# (With no bound the loop above does not run, and the `&&` leaves a non-zero status behind.)
true

# The manifest: name, url, mtime, and a GROUP taken from the filename's stem before the first digit or
# dash-number, so `flora-3m` / `flora-120m` land together and `season-maine-oct` with its siblings.
python3 - "$DEST" <<'PY'
import json, os, re, sys
dest = sys.argv[1]
rows = []
for name in os.listdir(dest):
    if not (name.endswith(".png") or name.endswith(".mp4")):
        continue
    p = os.path.join(dest, name)
    kind = "video" if name.endswith(".mp4") else "image"
    stem = name[:-4]
    # Group = the leading words before the first numeric-ish segment.
    parts = stem.split("-")
    keep = []
    for seg in parts:
        if re.match(r"^\d", seg) or re.match(r"^[0-9]+p[0-9]+", seg):
            break
        keep.append(seg)
    group = "-".join(keep[:2]) if keep else "shots"
    rows.append({
        "name": stem,
        "url": f"/shots/{name}",
        "mtime_ms": int(os.path.getmtime(p) * 1000),
        "group": group,
        # ★ The gallery must not guess from the extension: a manifest that states the kind can carry a
        # format the page has never seen without the page silently rendering it as a broken <img>.
        "kind": kind,
    })
# Newest first, and keep a run together once its newest member has placed it.
rows.sort(key=lambda r: -r["mtime_ms"])
order, seen = [], {}
for r in rows:
    seen.setdefault(r["group"], len(seen))
rows.sort(key=lambda r: (seen[r["group"]], -r["mtime_ms"]))
with open(os.path.join(dest, "manifest.json"), "w") as f:
    json.dump(rows, f, indent=1)
print(f"  manifest: {len(rows)} shots in {len(seen)} groups")
PY

# Say what was actually published. It read "$n PNGs" unconditionally, which quietly called a movie a
# PNG the moment this script learned to carry both — a small lie, but the gallery exists so a human can
# check what is there, and a count that misdescribes its own contents is the wrong habit to keep.
kept=$(find "$DEST" -maxdepth 1 \( -name '*.png' -o -name '*.mp4' \) | wc -l)
echo "✓ published $n file(s) ($n_png PNG, $n_vid MP4; $n_new new, $((n - n_new)) refreshed, $dropped dropped) → $DEST now holds $kept"
echo "  gallery: https://integrity.bothead.net/gallery.html  (or /gallery.html on the dev server)"
