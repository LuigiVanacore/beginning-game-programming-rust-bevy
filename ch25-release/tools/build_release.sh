#!/usr/bin/env bash
# Builds a ready-to-play release of Dustfall for Linux or macOS, on that
# system: dist/linux (a folder) or dist/macos (an application bundle).
# On Windows, use tools/build_windows.ps1.
#
# Outside cargo, the game looks for its `assets` folder next to the
# executable, so the executable and the assets it loads go together.
set -euo pipefail

case "$(uname -s)" in
  Linux) platform=linux ;;
  Darwin) platform=macos ;;
  *)
    echo "Run this script on Linux or macOS." >&2
    echo "On Windows, use tools/build_windows.ps1." >&2
    exit 1
    ;;
esac

cargo build --release --bin ch25-release

out="dist/$platform"
rm -rf "$out"
if [ "$platform" = macos ]; then
  # A minimal application bundle: Finder shows it as an app, and a double
  # click starts the game. The executable and its assets go in
  # Contents/MacOS, where the game looks for them.
  contents="$out/Dustfall.app/Contents"
  game_dir="$contents/MacOS"
  mkdir -p "$game_dir"
  cat >"$contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Dustfall</string>
  <key>CFBundleExecutable</key>
  <string>dustfall</string>
  <key>CFBundleIdentifier</key>
  <string>org.example.dustfall</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleVersion</key>
  <string>1</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
PLIST
else
  game_dir="$out"
  mkdir -p "$game_dir"
fi

cp ../target/release/ch25-release "$game_dir/dustfall"
# Only what the game reads at run time: the art sheet, the data, the
# shader, and the art license. The map is built into the executable.
mkdir -p "$game_dir/assets/Tilesheet"
cp "assets/Tilesheet/scifi_tilesheet@2.png" "$game_dir/assets/Tilesheet/"
cp -R assets/data assets/shaders "$game_dir/assets/"
cp assets/License.txt "$game_dir/assets/"
echo "Built $out"
