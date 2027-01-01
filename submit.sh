#!/usr/bin/env bash
# Opens (or updates) a pull request on fmctools/apps that adds only the game's folder.
# Run from your game repo, which must be a fork of fmctools/apps. Your main branch is left alone.
set -e
SRC="$(cd "$(dirname "$0")" && pwd)"
APP=cmf-battle-galactica
BRANCH="add-$APP"
W="$HOME/galactica-pr"
cd "$SRC"
git remote get-url upstream >/dev/null 2>&1 || git remote add upstream https://github.com/fmctools/apps.git
git fetch upstream
git worktree remove --force "$W" 2>/dev/null || true
git worktree add -B "$BRANCH" "$W" upstream/main
cd "$W"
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
cp "$SRC"/shots/*.png "$SRC"/shots/*.webp "$D/shots/" 2>/dev/null || true
git add "$D"
git commit -m "Add CMF Battle Galactica"
git push -f -u origin "$BRANCH"
gh pr create --repo fmctools/apps --head "$(gh api user -q .login):$BRANCH" \
  --title "Add CMF Battle Galactica" \
  --body "A dot-matrix space shooter. Tested on the CMF Watch 3 Pro only." \
  || echo "If a pull request is already open, the push updated it."
