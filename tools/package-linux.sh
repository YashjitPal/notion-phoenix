#!/usr/bin/env bash
set -euo pipefail
stage=$(mktemp -d)
app="$stage/Notion-Phoenix"
mkdir -p "$app/assets" dist
install -m 755 target/release/nori "$app/notion-phoenix"
cp README.md GUIDE.md SYNC.md LICENSE LICENSE-* NOTICE-* "$app/"
cp assets/tour.webp assets/sync-demo.webp assets/{editor,phoenix,showcase,sync}.png "$app/assets/"
cp assets/{phoenix-96.png,links-cards.png,two-tabs.webp,two-tabs.csv} "$app/assets/"
ldd "$app/notion-phoenix" | tee "$stage/dependencies"
if grep -q 'not found' "$stage/dependencies"; then exit 1; fi
tar -C "$stage" -czf dist/Notion-Phoenix-Linux-x64.tar.gz Notion-Phoenix
tar -tzf dist/Notion-Phoenix-Linux-x64.tar.gz

# Open the packaged binary on a disposable X11 display, without a real account.
export NORI_WORKSPACE="$stage/smoke.json"
dbus-run-session -- xvfb-run -a -s '-screen 0 1440x900x24' bash -eu -c '
  "$1" &
  pid=$!
  trap "kill $pid 2>/dev/null || true" EXIT
  for i in {1..60}; do
    kill -0 "$pid"
    if xdotool search --onlyvisible --name "Notion Phoenix" >/dev/null; then
      sleep 2
      kill -0 "$pid"
      echo "Notion Phoenix window opened under X11"
      exit 0
    fi
    sleep 0.5
  done
  xdotool search --onlyvisible --name ".*" getwindowname %@ || true
  exit 1
' bash "$app/notion-phoenix"
