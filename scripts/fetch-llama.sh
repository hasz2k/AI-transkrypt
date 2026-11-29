#!/usr/bin/env bash
# Pobiera sidecar llama-server + biblioteki z oficjalnego wydania llama.cpp
# dla bieżącej platformy i umieszcza je tam, gdzie oczekuje ich Tauri:
#   src-tauri/binaries/ai-transkrypt-llama-server-<target-triple>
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
# Unikalna nazwa: Tauri instaluje sidecar w /usr/bin, a `llama-server`
# kolidowałby z pakietem llama.cpp z dystrybucji (konflikt plików w deb/rpm).
SIDECAR_NAME="ai-transkrypt-llama-server"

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

sidecar="$BIN_DIR/$SIDECAR_NAME-$triple"
mkdir -p "$BIN_DIR" "$LIB_DIR"
# Czyścimy stare biblioteki i starą nazwę sidecara, żeby nie mieszać wersji.
rm -f "$LIB_DIR"/lib* "$BIN_DIR/llama-server-$triple"
cp "$server" "$sidecar"
chmod +x "$sidecar"

# Nazwy bibliotek, których szuka loader (NEEDED / install name).
needed_of() {
  if [ "$os" = "Darwin" ]; then
    otool -L "$1" 2>/dev/null | tail -n +2 | awk '{print $1}' | xargs -n1 basename 2>/dev/null || true
  else
    readelf -d "$1" 2>/dev/null | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' || true
  fi
}

# Biblioteki potrzebne serwerowi: bez narzędzi (bench, cli, quantize, perplexity…).
is_wanted() {
  case "$1" in
    *-impl.*) [[ "$1" == libllama-server-impl.* ]] ;;
    *) return 0 ;;
  esac
}

needed="$(
  {
    needed_of "$server"
    for f in "$src_dir"/lib*; do
      [ -L "$f" ] || needed_of "$f"
    done
  } | sort -u
)"

# Tauri kopiuje symlinki jako pełne pliki (libllama.so, .so.1, .so.1.1.0 = 3 kopie),
# więc każdą bibliotekę zapisujemy raz — pod nazwą, której szuka loader.
# Backendy ggml (cpu-*, vulkan, metal) nie mają wersji i są ładowane po nazwie.
for real in "$src_dir"/lib*; do
  [ -L "$real" ] && continue
  base="$(basename "$real")"
  is_wanted "$base" || continue

  names="$base"
  for link in "$src_dir"/lib*; do
    [ -L "$link" ] || continue
    target="$(cd "$src_dir" && basename "$(readlink -f "$link" 2>/dev/null || python3 -c 'import os,sys;print(os.path.realpath(sys.argv[1]))' "$link")")"
    [ "$target" = "$base" ] && names="$names $(basename "$link")"
  done

  keep=""
  for n in $names; do
    grep -qxF "$n" <<<"$needed" && keep="$keep $n"
  done
  if [ -z "$keep" ]; then
    # Nikt nie linkuje — biblioteka ładowana dynamicznie: najkrótsza nazwa.
    keep="$(tr ' ' '\n' <<<"$names" | awk '{ print length, $0 }' | sort -n | head -n 1 | cut -d' ' -f2)"
  fi
  for n in $keep; do
    cp "$real" "$LIB_DIR/$n"
  done
done

if [ "$os" = "Darwin" ]; then
  # W .app: Contents/MacOS/ai-transkrypt-llama-server, biblioteki w
  # Contents/Resources/resources/llama-libs — dodajemy rpath do tego katalogu
  # (pewniejsze niż DYLD_LIBRARY_PATH).
  install_name_tool -add_rpath "@executable_path/../Resources/resources/llama-libs" "$sidecar" 2>/dev/null || true
  # Dla `tauri dev` (binarka w target/debug, biblioteki w target/debug/resources/llama-libs).
  install_name_tool -add_rpath "@executable_path/resources/llama-libs" "$sidecar" 2>/dev/null || true
  # Zmiana rpath unieważnia podpis — arm64 wymaga co najmniej podpisu ad-hoc.
  codesign --force --sign - "$sidecar"
  for lib in "$LIB_DIR"/*.dylib; do
    codesign --force --sign - "$lib"
  done
  xattr -cr "$BIN_DIR" "$LIB_DIR" 2>/dev/null || true
fi

echo "==> Sidecar: $sidecar"
echo "==> Biblioteki: $LIB_DIR ($(du -sh "$LIB_DIR" | cut -f1))"

# Szybki test: wersja i urządzenia (Metal / Vulkan).
(
  cd "$LIB_DIR"
  export LD_LIBRARY_PATH="$LIB_DIR" DYLD_LIBRARY_PATH="$LIB_DIR"
  "$sidecar" --version 2>&1 | grep -E '^version' || true
  "$sidecar" --list-devices 2>&1 | sed -n '/Available devices/,$p' || true
)
