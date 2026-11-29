#!/usr/bin/env bash
# Pobiera sidecar llama-server + biblioteki z oficjalnego wydania llama.cpp
# dla bieżącej platformy i umieszcza je tam, gdzie oczekuje ich Tauri:
#   src-tauri/binaries/llama-server-<target-triple>
#   src-tauri/resources/llama-libs/
#
# Użycie:  ./scripts/fetch-llama.sh            (domyślne wydanie)
#          LLAMA_BUILD=b12843 ./scripts/fetch-llama.sh
#
# Wymaga: curl, tar. Działa na Linux x86_64 (Vulkan) i macOS arm64/x64 (Metal).
set -euo pipefail

LLAMA_BUILD="${LLAMA_BUILD:-b12843}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="$ROOT/src-tauri/binaries"
LIB_DIR="$ROOT/src-tauri/resources/llama-libs"

os="$(uname -s)"
arch="$(uname -m)"
case "$os/$arch" in
  Linux/x86_64)  asset="ubuntu-vulkan-x64"; triple="x86_64-unknown-linux-gnu" ;;
  Darwin/arm64)  asset="macos-arm64";       triple="aarch64-apple-darwin" ;;
  Darwin/x86_64) asset="macos-x64";         triple="x86_64-apple-darwin" ;;
  *) echo "Nieobsługiwana platforma: $os/$arch" >&2; exit 1 ;;
esac

# Ścisłe dopasowanie nazwy — wzorzec "*vulkan*x64*" łapał też paczkę Windows.
archive="llama-${LLAMA_BUILD}-bin-${asset}.tar.gz"
url="https://github.com/ggml-org/llama.cpp/releases/download/${LLAMA_BUILD}/${archive}"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "==> Pobieram $archive"
curl -fL --progress-bar -o "$tmp/$archive" "$url"
mkdir -p "$tmp/unpacked"
tar -xzf "$tmp/$archive" -C "$tmp/unpacked"

server="$(find "$tmp/unpacked" -type f -name llama-server | head -n 1)"
[ -n "$server" ] || { echo "Brak llama-server w $archive" >&2; exit 1; }
src_dir="$(dirname "$server")"

mkdir -p "$BIN_DIR" "$LIB_DIR"
# Czyścimy stare biblioteki, żeby nie mieszać wersji.
rm -f "$LIB_DIR"/lib*
cp "$server" "$BIN_DIR/llama-server-$triple"
chmod +x "$BIN_DIR/llama-server-$triple"

# Kopiujemy biblioteki (z symlinkami), pomijając narzędzia niepotrzebne serwerowi
# (bench, cli, quantize, perplexity…) — oszczędza kilkadziesiąt MB w paczce.
for lib in "$src_dir"/lib*; do
  name="$(basename "$lib")"
  case "$name" in
    *-impl.*) [[ "$name" == libllama-server-impl.* ]] || continue ;;
  esac
  cp -P "$lib" "$LIB_DIR/"
done

if [ "$os" = "Darwin" ]; then
  sidecar="$BIN_DIR/llama-server-$triple"
  # W .app: Contents/MacOS/llama-server, biblioteki w
  # Contents/Resources/resources/llama-libs — dodajemy rpath do tego katalogu
  # (pewniejsze niż DYLD_LIBRARY_PATH).
  install_name_tool -add_rpath "@executable_path/../Resources/resources/llama-libs" "$sidecar" 2>/dev/null || true
  # Dla `tauri dev` (binarka w target/debug, biblioteki w target/debug/resources/llama-libs).
  install_name_tool -add_rpath "@executable_path/resources/llama-libs" "$sidecar" 2>/dev/null || true
  # Zmiana rpath unieważnia podpis — arm64 wymaga co najmniej podpisu ad-hoc.
  codesign --force --sign - "$sidecar"
  for lib in "$LIB_DIR"/*.dylib; do
    [ -L "$lib" ] || codesign --force --sign - "$lib"
  done
  xattr -cr "$BIN_DIR" "$LIB_DIR" 2>/dev/null || true
fi

echo "==> Sidecar: $BIN_DIR/llama-server-$triple"
echo "==> Biblioteki: $LIB_DIR ($(du -sh "$LIB_DIR" | cut -f1))"

# Szybki test: wersja i urządzenia (Metal / Vulkan).
(
  cd "$LIB_DIR"
  export LD_LIBRARY_PATH="$LIB_DIR" DYLD_LIBRARY_PATH="$LIB_DIR"
  "$BIN_DIR/llama-server-$triple" --version 2>&1 | grep -E '^version' || true
  "$BIN_DIR/llama-server-$triple" --list-devices 2>&1 | sed -n '/Available devices/,$p' || true
)
