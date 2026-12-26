set -eu
forge="$1/asset-forge.exe"
out="$2"
cd "$(git rev-parse --show-toplevel)"
"$forge" texture alcantara_black "$out" 4096
"$forge" tile-vet "$out/alcantara_black.png"
