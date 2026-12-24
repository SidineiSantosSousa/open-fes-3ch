#!/usr/bin/env bash
# Compila o emulador e roda o fes_t2.elf de verdade em todos os cenários, e o bancada_t2.elf nos dele (corte e cristal_bancada). Uso: ./rodar.sh [cenário opção=valor ...]
# O programa tem de estar compilado antes (../../testar.sh). Nada fica nesta pasta: o executável vai para uma pasta temporária.
# Exemplos: ./rodar.sh sessao hz=50 s=5 vcd=1      ./rodar.sh varre quadro=1 hz=100 n=200      ./rodar.sh travas lsi=40000
# cabo=1: o PC no comando, pela J5. outro=1 a 5: a outra ligação cheia de mensagens que não valem.
# varre: quadro=4 sem ordens, 3 uma ordem por rodada, 1 ordens sem parar, 2 assinatura errada; tipo=, dados= e valor= escolhem a ordem; toque=1 usa um programa por toque.
# cristal: não parte, parte tarde, parte e logo para, e para em uso. A demora do CSS em perceber (css, em us) é suposição: não está nas folhas da ST.
# Os tempos são os do STM32 emulado: não dependem da velocidade do computador.
set -uo pipefail
cd "$(dirname "$0")"
elf="${ELF:-../../build/stm32/fes_t2.elf}"
[ -f "$elf" ] || { echo "falta $elf: rode ../../testar.sh"; exit 2; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
g++ -std=c++20 -O2 -Wall -Wextra -Wno-parentheses -Wno-misleading-indentation -Wno-class-memaccess -o "$tmp/emulador.exe" principal.cpp || exit 2
if [ $# -gt 0 ]; then "$tmp/emulador.exe" "$elf" "$@"; exit $?; fi
banc="${BANCADA:-../../build/stm32/bancada_t2.elf}"      # o programa de bancada só roda os cenários dele
n=0
um() { n=$((n+1)); printf '%s\n' "$tmp/$n $*" >> "$tmp/lista"; }      # só anota; quem roda é o xargs, no fim
# os mais demorados primeiro
um "$elf" travas n=200
um "$elf" cristal n=200
um "$elf" testes n=200 quadro=1
um "$elf" testes n=200
um "$elf" toque n=200                               # um toque, uma contração; soltar; PARAR colado ao toque
um "$elf" toque n=100 cabo=1
um "$banc" cristal_bancada
um "$banc" corte
for c in cpu partida relogio memoria sessao; do um "$elf" $c; done
um "$elf" varre quadro=4 n=400                       # só o tráfego normal: estado a cada 250 ms e "vivo" a cada 400 ms
um "$elf" varre quadro=3 tipo=8 dados=3 ms=60 n=400  # uma ordem de corrente em cada fase do período
um "$elf" varre quadro=3 ms=60 n=400                 # um quadro do maior tamanho
um "$elf" varre quadro=1 n=200                       # o maior quadro, um atrás do outro
um "$elf" varre quadro=1 n=200 cabo=1                # o mesmo, com o PC no comando
um "$elf" varre quadro=1 tipo=13 dados=1 valor=7 toque=1 n=200      # toques sem parar durante uma contração
for o in 1 2 3 4 5; do for cabo in 0 1; do           # a outra ligação cheia: assinatura errada, OLHAR, lixo sem fim, PARAR comprido demais, OLÁ válido
    um "$elf" varre quadro=1 n=200 cabo=$cabo outro=$o
done; done
for cabo in 0 1; do for t in 0 1; do um "$elf" paradas trafego=$t cabo=$cabo; done; um "$elf" paradas trafego=1 cabo=$cabo outro=1; done
um "$elf" sessao cabo=1
um "$elf" eco                                        # sinal de volta preso, um canal por vez
um "$elf" pisca n=500
export tmp                                               # 12 ao mesmo tempo; a saída sai na ordem, no fim
xargs -P 12 -L 1 sh -c 'saida=$0; "$tmp/emulador.exe" "$@" > "$saida" 2>&1 || echo "FALHOU: $*" >> "$saida"' < "$tmp/lista"
for i in $(seq $n); do cat "$tmp/$i"; done | tee "$tmp/tudo"
! grep -q "^FALHOU" "$tmp/tudo"
