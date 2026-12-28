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
6. Saída: bloqueio de 3 x 10 uF e, em cada fio, 100 ohm e 10 uH. Dx12 fica antes dos resistores. Rx86 e Rx87, de 100 ohm em paralelo com os indutores, seguram a ponta de tensão quando a carga abre no meio do pulso. Com VBUS de 24 V, a corrente máxima simulada é de 51 mA em 100 ohm, 26 mA em 500 ohm e 9 mA em 2000 ohm. Com pedido acima disso, SATUROU pode acender, e isso é normal. **Apagado, ele não prova que a corrente pedida saiu:** na simulação, 20 mA em 900 ohm entregou cerca de 17 mA e 10 mA em 3000 ohm entregou cerca de 6 mA, os dois sem aviso.
7. Cinco cortes: VBUS acima de 30,0 V; capacitor de bloqueio fora de cerca de +-3,2 V; corrente acima do pedido; fase longa (0,82 ms nominais); repetição acima de 15,6% do tempo. O corte de corrente só age para pedidos até cerca de 50 mA; acima disso quem protege são os limitadores e os cortes de fase e de repetição. Ele é lento de propósito (filtro de 180 us, Cx19 de 10n), para não travar quando o contato volta. Com Qx14 em curto no meio de um pulso, na simulação de um par de fases de 300 us com carga de 1 ohm, corta em cerca de 36 us a 10 mA e 66 us a 20 mA. A 40 mA só cortou na segunda fase, cerca de 370 us depois do curto, contando a pausa entre as fases; com 100 ohm, não cortou. **A 50 mA não cortou com nenhuma das cargas simuladas** (1, 50 e 100 ohm). Até lá, só o limitador alto (Qx03) segura, perto de 68 mA: com Qx14 em curto, o limitador baixo não atua.
8. Trava: Qx22 inverte FAULT_N e Qx18 segura. FAULT alto baixa RUN e abre a ponte. Só solta quando VBUS cai abaixo de cerca de 19,2 V. Isso também acontece, sem novo ARMAR, se os 5 V das ilhas ficarem abaixo de cerca de 3,9 V por mais de 0,1 s. **Nunca aumentar C128, C228 e C328 (100 pF)**: a trava perderia a corrida contra a própria causa.
9. Partida: FAULT e RUN ficam em zero por cerca de 0,2 s, até a ilha estabilizar.
10. Avisos: SAUDE aceso = ilha liberada; SATUROU aceso = corrente pedida não alcançada; ECO aceso = pedido chegando.

## Controle

11. 12 V, fusível, Schottky, TPS54202 para 5,17 V (4,9 a 5,4 V), parada física NF em J2, chave Q1 para os 5 V das ilhas e dos LEDs dos optos. É mais que 5 V de propósito, para compensar a queda em R33, R34, J2 e Q1.
12. Q1 só conduz com Q2 e Q3 em série. Q2 arma numa subida de ARMAR e se segura pela própria saída; Q3 só conduz enquanto BATE oscilar. Com a parada aberta por mais de 100 ms, não religa sozinha. Um toque mais curto pode religar: o programa tem de desarmar.
13. R33, R34 e Q5 limitam a corrente da chave em 1,1 a 1,4 A. Sem isso a carga dos três conversores reiniciaria o STM32.
14. U2 desarma a chave em dois casos: +5V acima de 5,9 V (5,7 a 6,2 V) e 5V_SAIDA abaixo de cerca de 3,8 V (3,4 a 3,95 V). O segundo protege Q1 de uma sobrecarga parcial, que antes o deixaria com 1 a 3 W sem prazo. Age em 10 a 150 ms, conforme a sobrecarga. Uma sobrecarga parcial que deixe 5V_SAIDA entre esse corte e 4,1 V só é cortada pelo programa (SAI_ADC); nesse caso Q1 pode dissipar até cerca de 1,6 W na simulação. Entre 4,1 e cerca de 4,45 V a chave pode ficar limitando sem prazo: só a regra da diferença entre PAR_ADC e SAI_ADC desarma, e R33 e R34 dissipam de 0,30 a 0,49 W cada; por isso são de 1 W. Não ligar mais nada no nó OVP_R: U3 já trabalha perto da corrente mínima.
15. 5V_SAIDA esperada: de 4,6 a 4,8 V com os três canais; extremos calculados de 4,3 a 5,0 V. O conversor pede de 4,5 a 5,5 V: os 4,5 V não estão garantidos no pior caso. Com os três canais em pulso, medir TP3 (terra do controle) e depois o VBUS de cada ilha (terra daquela ilha), um ponto por vez, com multímetro a pilha. Abaixo de 4,5 V, não seguir.
16. Relógio do STM32: cristal Y1 de 16 MHz entre os pinos 5 e 6 de U5, com C37 e C38 de 10 pF para o terra do controle. Dele saem o tempo dos pulsos e o da serial do Bluetooth. Se ele não partir ou parar, o programa desliga tudo e não deixa armar. Carga calculada de 8 pF, contra 9 pF da folha: erro de poucas dezenas de ppm, sem efeito aqui.

## Medição

Uma ilha por vez, com ponta diferencial ou osciloscópio a bateria. **Nunca ligar garras de terra em duas ilhas, nem numa ilha e no controle**: as garras de um osciloscópio comum são ligadas entre si e à tomada. Na mesma ilha, garras só no GND_ILHA (TPx09), nunca num fio da saída. Antes de prender uma garra numa ilha, tirar os cabos de J3 e J5: eles ligam o controle ao computador, e um osciloscópio USB no mesmo computador juntaria os dois terras. Para medir com o PC no comando, com o cabo em J5: só ponta diferencial, ou osciloscópio a bateria sem nenhum cabo USB. Se não for assim, tire o cabo de J5 e comande pelo celular. TPx09 é um furo: na montagem, com a placa desligada, soldar nele o pino, para a garra prender.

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

### Pinos para a ponta de prova

Pinos soltos de 2,54 mm, soldados à mão. Servem só para medir: **não alimentar a placa por eles nem ligar um no outro.** Única exceção: a etapa 3 da [primeira energização](primeira-energizacao.md), com o + em Jx05 e o − em TPx09 da mesma ilha, uma ilha por vez, sem o conversor soldado e com a fonte limitada em 60 mA. Depois disso, alimentar por ali passaria por cima do botão de parada. A placa funciona sem nenhum deles.

| Pino | Escrito na placa | Sinal | Terra para a garra |
|---|---|---|---|
| J6 | 12V | 12 V da entrada, depois do fusível e antes do diodo | J9 ou J10 |
| J7 | 5V | +5 V do controle, antes da parada | J9 ou J10 |
| J8 | 3V3 | 3,3 V do controle | J9 ou J10 |
| J9 e J10 | GND | terra do controle | |
| J11 | LED | luz do Bluetooth: zero com a luz acesa, 3,3 V apagada | J9 ou J10 |
| Jx05 | 24V | VBUS da ilha x, o mesmo que TPx01 | TPx09 da mesma ilha |
| Jx06 | 8V | +8 V da ilha x, o mesmo que TPx02 | TPx09 da mesma ilha |
| TPx09 | GND ILHA | terra da ilha x | |

Os 5 V das ilhas (5V_SAIDA) **não têm pino de propósito**: um fio entre ele e J7 passaria por cima do botão de parada. Medir em TP3.

J11 passa por 10k (R46), porque a saída do STM32 aguenta só 3 mA. Ele serve para ver o tempo do programa com o osciloscópio. Usar ponta em 10x.

### Porta serial do PC (J5)

| Pino | Escrito | Ligação |
|---|---|---|
| 1 | GND | terra do controle |
| 2 | TX | saída da placa: vai no RX do adaptador. STM32 PA2, por 1k |
| 3 | RX | entrada da placa: vem do TX do adaptador. STM32 PA15, por 1k |
| 4 | 3V3 | 3,3 V por 1k, só para o adaptador medir a tensão. Não alimenta nada |

- **Só adaptador USB-serial de 3,3 V.** Com um de 5 V, o pino RX da placa (PA15) passa do limite, principalmente com a placa desligada, e pode queimar.
- J5 fica no controle, como J3: não junta as ilhas. Mas liga o terra do controle ao computador. Usar só na bancada, com carga artificial, e tirar o cabo depois. A caixa não tem abertura para ele: usar com a tampa aberta.
- O programa da placa mostra dados por esta porta e recebe ordens, com as mesmas travas do celular. No computador se usa o [programa do PC](../../app-pc). Só rodou no computador: esta ligação nunca foi feita.
- O cabo não substitui o botão de parada de J2.

Botão PAREAR (SW1): fica entre o conversor e os pinos de J5. Apertar com haste de plástico, nunca com ferramenta de metal.

## Regra da carga artificial

**Uma carga separada para cada canal, nunca um fio comum entre duas saídas.** Os tetos são por canal, e o circuito não impede que dois canais pulsem juntos: quem evita isso é só o programa. Numa carga comum, as correntes ou as tensões podem se somar: com dois canais sem defeito, perto de 136 mA ou 54 V (calculado).

Todo capacitor da carga de teste precisa de **220 ohm ou mais em série**. Com Dx12 ou Rx41 em curto, o capacitor da própria carga se descarrega pela placa: 10 ohm com 100 nF deu 128 mA na simulação; 220 ohm com 100 nF deu 61 mA.

## Tetos

100 mA e 40 V entre eletrodos, por canal. São requisitos, ainda não provados: a simulação tem casos que passam deles. A lista está em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).
