# Placa T2: como o circuito funciona

> **Só para bancada, com carga artificial. Não ligar em pessoas.**

Três ilhas isoladas, sem processador. Cada ilha: conversor H0524S-2WR2 (5 V para 24 V), limitador alto, ponte, limitador e regulador baixo, cortes, trava e seis optoacopladores.
**x é o número do canal:** Rx20 é R120, R220 ou R320. Sem o x, a peça é do controle. Os números são de cálculo ou simulação; **nada foi medido**.

## Ilha

1. Alimentação: VBUS de 24 V sem regulação: perto de 23 V com os três canais; no pior caso calculado, até 25,6 V com três ilhas e 27,5 V com uma ilha só; 8 V por Ux02 e 500 ohm; VREF de 2,5 V por Ux03.
2. LIGA aceso: Qx01 conduz, se RUN deixar (Qx02 em série). PULSO_N desce, liga o limitador alto (Qx03) e solta o regulador baixo (Dx11 e Rx31). Rx85 desliga Qx03 entre pulsos; Cx29 tira o repique dele.
3. Limitador alto: Ux10 e Dx01 prendem a base de Qx03, perto de 68 mA. Limitador baixo: Dx10 prende a base de Qx14, perto de 68 mA, mesmo com Ux11 preso no máximo.
4. POL aceso = fase positiva (Qx06, Qx04 e Qx09). POL apagado = fase negativa. A troca é feita só com LIGA apagado.
5. CORR: PWM perto de 1 kHz. Aceso = VREF, apagado = zero. Dois filtros de 10k e 1 uF dão VSET. IS = 1,047 x VSET - 0,117 V, para o pedido zero ser zero de verdade.
6. Saída: bloqueio de 3 x 10 uF e, em cada fio, 100 ohm e 10 uH. Dx12 fica antes dos resistores. Rx86 e Rx87, de 100 ohm em paralelo com os indutores, seguram a ponta de tensão quando a carga abre no meio do pulso. Com VBUS de 24 V, a corrente máxima simulada é de 51 mA em 100 ohm, 26 mA em 500 ohm e 9 mA em 2000 ohm. Acima disso SATUROU acende, e isso é normal.
7. Cinco cortes: VBUS acima de 30,0 V; capacitor de bloqueio fora de cerca de +-3,2 V; corrente acima do pedido; fase longa (0,82 ms nominais); repetição acima de 15,6% do tempo. O corte de corrente só age para pedidos até cerca de 50 mA; acima disso quem protege são os limitadores e os cortes de fase e de repetição. Ele é lento de propósito (filtro de 180 us, Cx19 de 10n), para não travar quando o contato volta. Com Qx14 em curto, na simulação: cerca de 23 us a 5 mA, 58 us a 20 mA, 170 us a 40 mA e 700 us a 50 mA. Até lá, só o limitador alto (Qx03) segura, perto de 68 mA: com Qx14 em curto, o limitador baixo não atua.
8. Trava: Qx22 inverte FAULT_N e Qx18 segura. FAULT alto baixa RUN e abre a ponte. Só solta quando VBUS cai abaixo de cerca de 19,2 V. Isso também acontece, sem novo ARMAR, se os 5 V das ilhas ficarem abaixo de cerca de 3,9 V por mais de 0,1 s. **Nunca aumentar C128, C228 e C328 (100 pF)**: a trava perderia a corrida contra a própria causa.
9. Partida: FAULT e RUN ficam em zero por cerca de 0,2 s, até a ilha estabilizar.
10. Avisos: SAUDE aceso = ilha liberada; SATUROU aceso = corrente pedida não alcançada; ECO aceso = pedido chegando.

## Controle

11. 12 V, fusível, Schottky, TPS54202 para 5,17 V (4,9 a 5,4 V), parada física NF em J2, chave Q1 para os 5 V das ilhas e dos LEDs dos optos. É mais que 5 V de propósito, para compensar a queda em R33, R34, J2 e Q1.
12. Q1 só conduz com Q2 e Q3 em série. Q2 arma numa subida de ARMAR e se segura pela própria saída; Q3 só conduz enquanto BATE oscilar. Com a parada aberta por mais de 100 ms, não religa sozinha. Um toque mais curto pode religar: o programa tem de desarmar.
13. R33, R34 e Q5 limitam a corrente da chave em 1,1 a 1,4 A. Sem isso a carga dos três conversores reiniciaria o STM32.
14. U2 desarma a chave em dois casos: +5V acima de 5,9 V (5,7 a 6,2 V) e 5V_SAIDA abaixo de cerca de 3,8 V (3,4 a 3,95 V). O segundo protege Q1 de uma sobrecarga parcial, que antes o deixaria com 1 a 3 W sem prazo. Age em 10 a 150 ms, conforme a sobrecarga. Uma sobrecarga parcial que deixe 5V_SAIDA entre esse corte e 4,1 V só é cortada pelo programa (SAI_ADC); nesse caso Q1 pode dissipar até cerca de 1,6 W na simulação. Entre 4,1 e cerca de 4,45 V a chave pode ficar limitando sem prazo: só a regra da diferença entre PAR_ADC e SAI_ADC desarma, e R33 e R34 dissipam de 0,30 a 0,49 W cada; por isso são de 1 W. Não ligar mais nada no nó OVP_R: U3 já trabalha perto da corrente mínima.
15. 5V_SAIDA esperada: de 4,6 a 4,8 V com os três canais; extremos calculados de 4,3 a 5,0 V. O conversor pede de 4,5 a 5,5 V: os 4,5 V não estão garantidos no pior caso. Com os três canais em pulso, medir TP3 (terra do controle) e depois o VBUS de cada ilha (terra daquela ilha), um ponto por vez, com multímetro a pilha. Abaixo de 4,5 V, não seguir.

## Medição

Uma ilha por vez, com ponta diferencial ou osciloscópio a bateria. **Nunca ligar garras de terra em duas ilhas, nem numa ilha e no controle**: as garras de um osciloscópio comum são ligadas entre si e à tomada. Na mesma ilha, garras só no GND_ILHA (TPx09), nunca num fio da saída. TPx09 é um furo: na montagem, com a placa desligada, soldar nele uma argola de fio rígido, para a garra prender.

Os pontos de medição das ilhas que não tinham espaço para o nome levam só os dois últimos algarismos:

| Número | Sinal |
|---|---|
| 01 | VBUS |
| 02 | +8 V |
| 03 | VSET |
| 04 | VREF |
| 05 | V_PONTE |
| 06 | RUN |
| 07 | IS |
| 08 | FAULT_N |
| 09 | terra da ilha |

Botão PAREAR (SW1): fica entre o conversor e os pinos de J3. Apertar com haste de plástico, nunca com ferramenta de metal.

## Regra da carga artificial

Todo capacitor da carga de teste precisa de **220 ohm ou mais em série**. Com Dx12 ou Rx41 em curto, o capacitor da própria carga se descarrega pela placa: 10 ohm com 100 nF deu 128 mA na simulação; 220 ohm com 100 nF deu 61 mA.

## Tetos

100 mA e 40 V entre eletrodos, por canal. São requisitos, ainda não provados: a simulação tem casos que passam deles. A lista está em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).
