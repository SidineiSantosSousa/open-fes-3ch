#!/usr/bin/env bash
# Roda o fes_t3.elf de verdade num STM32F030 emulado. O emulador é o da T2, copiado para uma pasta temporária, com a diferença de t3.diff:
# DMA, TIM15, conversão em sequência, a demora do opto e um músculo na entrada. Os cenários são os da T2 mais os de cenarios_t3.hpp. Uso: ./rodar.sh [cenário opção=valor ...]
# carga outro=1 a 5: a outra ligação cheia, como em varre.      paradas_leitor cheio=1: as duas ligações cheias.      conversor, opto, carga e laco_preso aceitam n=.
# Os cenários do programa de bancada (corte e cristal_bancada) ficam de fora: esse programa ainda é só o da T2.
set -uo pipefail
cd "$(dirname "$0")"
elf="$(cd ../.. && pwd)/build/stm32/fes_t3.elf"
[ -f "$elf" ] || { echo "falta $elf: rode ../../testar.sh"; exit 2; }
emu="$(mktemp -d)"; trap 'rm -rf "$emu"' EXIT
cp ../../../t2/testes/emulador/* cenarios_t3.hpp "$emu/"
patch -s -p1 --fuzz=0 -d "$emu" < t3.diff || { echo "o emulador da T2 mudou: refaça t3.diff"; exit 2; }
ELF="$elf" "$emu/rodar.sh" "$@"
