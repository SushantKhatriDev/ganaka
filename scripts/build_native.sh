#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/app/native"
mkdir -p "${OUT_DIR}"

cargo build --release -p ganaka_bridge

HOST_OS="$(uname -s)"
case "${HOST_OS}" in
  Linux)
    cp "${ROOT_DIR}/target/release/libganaka_bridge.so" "${OUT_DIR}/libganaka_bridge.so"
    cp "${ROOT_DIR}/target/release/libganaka_bridge.a" "${OUT_DIR}/libganaka_bridge.a"
    ;;
  Darwin)
    cp "${ROOT_DIR}/target/release/libganaka_bridge.dylib" "${OUT_DIR}/libganaka_bridge.dylib" || true
    cp "${ROOT_DIR}/target/release/libganaka_bridge.a" "${OUT_DIR}/libganaka_bridge.a"
    ;;
  MINGW*|MSYS*|CYGWIN*)
    cp "${ROOT_DIR}/target/release/ganaka_bridge.dll" "${OUT_DIR}/ganaka_bridge.dll" || true
    cp "${ROOT_DIR}/target/release/ganaka_bridge.lib" "${OUT_DIR}/ganaka_bridge.lib" || true
    ;;
esac

if command -v cargo-ndk >/dev/null 2>&1; then
  cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o "${OUT_DIR}/android" build --release -p ganaka_bridge
fi

echo "Staged native ganaka_bridge artifacts into ${OUT_DIR}"
