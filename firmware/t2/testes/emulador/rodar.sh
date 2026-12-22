#!/usr/bin/env bash
# Compila o emulador e roda o fes_t2.elf de verdade em todos os cenários, e o bancada_t2.elf nos dele (corte e cristal_bancada). Uso: ./rodar.sh [cenário opção=valor ...]
# O programa tem de estar compilado antes (../../testar.sh). Nada fica nesta pasta: o executável vai para uma pasta temporária.
# Exemplos: ./rodar.sh sessao hz=50 s=5 vcd=1      ./rodar.sh varre quadro=1 hz=100 n=200      ./rodar.sh travas lsi=40000
# varre: quadro=4 sem ordens, 3 uma ordem por rodada, 1 ordens sem parar, 2 assinatura errada; tipo= e dados= escolhem a ordem.
# cristal: não parte, parte tarde, parte e logo para, e para em uso. A demora do CSS em perceber (css, em us) é suposição: não está nas folhas da ST.
# Os tempos são os do STM32 emulado: não dependem da velocidade do computador.
set -uo pipefail
cd "$(dirname "$0")"
elf="${ELF:-../../build/stm32/fes_t2.elf}"
[ -f "$elf" ] || { echo "falta $elf: rode ../../testar.sh"; exit 2; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
g++ -std=c++20 -O2 -Wall -Wextra -Wno-parentheses -Wno-misleading-indentation -Wno-class-memaccess -o "$tmp/emulador.exe" principal.cpp || exit 2
if [ $# -gt 0 ]; then "$tmp/emulador.exe" "$elf" "$@"; exit $?; fi
erro=0
um() { "$tmp/emulador.exe" "$elf" "$@" || erro=1; }
pids=()
for c in cpu partida relogio memoria sessao; do "$tmp/emulador.exe" "$elf" "$c" > "$tmp/$c.txt" & pids+=($!); done
banc="${BANCADA:-../../build/stm32/bancada_t2.elf}"      # o programa de bancada só roda os cenários dele
for c in corte cristal_bancada; do "$tmp/emulador.exe" "$banc" "$c" > "$tmp/$c.txt" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p" || erro=1; done
for c in cpu partida relogio memoria sessao corte cristal_bancada; do cat "$tmp/$c.txt"; done
um varre quadro=4 n=400                       # só o tráfego normal: estado a cada 250 ms e "vivo" a cada 400 ms
um varre quadro=3 tipo=8 dados=3 ms=60 n=400  # uma ordem de corrente em cada fase do período
um varre quadro=3 ms=60 n=400                 # um quadro do maior tamanho
um varre quadro=1 n=200                       # o maior quadro, um atrás do outro
um paradas
um paradas trafego=1
um travas n=200
um testes n=200
um testes n=200 quadro=1
um eco                                       # sinal de volta preso, um canal por vez
um pisca n=500
um cristal n=200
exit $erro
