#!/bin/bash
set -euo pipefail
name=$1
root=$(mktemp -d)
app="$root/Notion Phoenix.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist
cp target/release/nori "$app/Contents/MacOS/Notion Phoenix"
cp LICENSE LICENSE-* NOTICE-* README.md GUIDE.md SYNC.md "$app/Contents/Resources/"
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
plist="$app/Contents/Info.plist"
plutil -create xml1 "$plist"
plutil -insert CFBundleName -string "Notion Phoenix" "$plist"
plutil -insert CFBundleExecutable -string "Notion Phoenix" "$plist"
icons=$(mktemp -d)/Phoenix.iconset
mkdir -p "$icons" "$app/Contents/Resources/assets"
cp assets/tour.webp assets/sync-demo.webp assets/{editor,sync,showcase,phoenix}.png "$app/Contents/Resources/assets/"
cp assets/{phoenix-96.png,links-cards.png,two-tabs.webp,two-tabs.csv} "$app/Contents/Resources/assets/"
for n in 16 32 128 256 512; do
    sips -z "$n" "$n" assets/phoenix.png --out "$icons/icon_${n}x${n}.png"
    sips -z "$((2*n))" "$((2*n))" assets/phoenix.png --out "$icons/icon_${n}x${n}@2x.png"
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/Phoenix.icns"
plutil -insert CFBundleIconFile -string "Phoenix.icns" "$plist"
plutil -insert CFBundleIdentifier -string "app.nori.desktop" "$plist"
plutil -insert CFBundleShortVersionString -string "$version" "$plist"
plutil -insert CFBundleVersion -string "$version" "$plist"
plutil -insert CFBundlePackageType -string APPL "$plist"
plutil -insert NSHighResolutionCapable -bool true "$plist"
plutil -lint "$plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications "$root/Applications"
hdiutil create -volname "Notion Phoenix" -srcfolder "$root" -format UDZO "dist/Notion-Phoenix-$name.dmg"
# A freshly created DMG may still be held by the runner. Fail closed if
# verification fails for another reason, or the image remains unavailable.
for delay in 1 2 4 8 0; do
    if result=$(hdiutil verify "dist/Notion-Phoenix-$name.dmg" 2>&1); then
        printf '%s\n' "$result"
        break
    fi
    printf '%s\n' "$result" >&2
    if [[ $delay == 0 || "$result" != *"Resource temporarily unavailable"* ]]; then
        exit 1
    fi
    sleep "$delay"
done
