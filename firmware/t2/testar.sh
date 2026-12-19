#!/usr/bin/env bash
# Compila e roda os testes no computador e compila o programa da placa. Uso: ./testar.sh
set -euo pipefail
cd "$(dirname "$0")"
cmake --preset pc >/dev/null && cmake --build --preset pc | grep -E "error|warning|FAILED" && exit 1 || true
ctest --preset pc -j 8 --timeout 120
cmake --preset stm32 >/dev/null && cmake --build --preset stm32 | tail -4
