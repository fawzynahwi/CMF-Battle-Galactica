#!/usr/bin/env bash
# Copies the game into your fork of fmctools/apps and opens (or updates) the pull request.
set -e
SRC="$(cd "$(dirname "$0")" && pwd)"
APP=cmf-battle-galactica
cd "$HOME"
[ -d apps/.git ] || gh repo fork fmctools/apps --clone
cd apps
git fetch upstream
git checkout -B "$APP" upstream/main
D="apps/$APP"
mkdir -p "$D/src" "$D/shots"
cp apps/vibration-lab/Cargo.toml "$D/Cargo.toml"
sed -i "s/vibration-lab/$APP/g" "$D/Cargo.toml"
if ! grep -q '^test *= *false' "$D/Cargo.toml"; then
  if grep -q '^\[\[bin\]\]' "$D/Cargo.toml"; then
    sed -i '/^\[\[bin\]\]/a test = false' "$D/Cargo.toml"
  else
    printf '\n[[bin]]\nname = "%s"\npath = "src/main.rs"\ntest = false\n' "$APP" >> "$D/Cargo.toml"
  fi
fi
cp "$SRC/src/main.rs" "$D/src/"
cp "$SRC/icon.svg" "$SRC/store.toml" "$SRC/store.md" "$D/"
cp "$SRC"/shots/*.png "$D/shots/"
git add "$D"
git commit -m "Add CMF Battle Galactica"
git push -f -u origin "$APP"
gh pr create --repo fmctools/apps --title "Add CMF Battle Galactica" \
  --body "A dot-matrix space shooter. Tested on the CMF Watch 3 Pro only." \
  || echo "A pull request is already open; the push updated it."
