# Builds a ready-to-play desktop version of Dustfall into dist/windows.
#
# The game looks for its `assets` folder next to the executable when it is
# not started through cargo, so the script copies the executable and the
# assets the game loads into one folder. Zip that folder to share the game.
$ErrorActionPreference = "Stop"
cargo build --release --bin ch25-release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$out = "dist/windows"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force "$out/assets/Tilesheet" | Out-Null

Copy-Item ../target/release/ch25-release.exe "$out/dustfall.exe"
# Only what the game reads at run time: the art sheet, the data, the
# shader, and the art license. The map is built into the executable.
Copy-Item assets/Tilesheet/scifi_tilesheet@2.png "$out/assets/Tilesheet"
foreach ($dir in "data", "shaders") {
    Copy-Item -Recurse assets/$dir "$out/assets/$dir"
}
Copy-Item assets/License.txt "$out/assets"
Write-Output "Built $out"
