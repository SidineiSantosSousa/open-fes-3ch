# Regras que o circuito da T2 exige do programa do STM32 e testes de bancada

> **Só para bancada, com carga artificial. Não ligar em pessoas.**

Os limites de 100 mA e 40 V são feitos pelo circuito, não por estas regras. Elas servem para a placa funcionar direito e para achar falhas escondidas. **O circuito também pode falhar:** os casos em que a simulação passou dos tetos estão em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).
Origem dos números: simulação e cálculo de 19/12/2026. **Nada foi medido.** As faixas de aceitação precisam ser confirmadas na bancada.

## Pinos

- LIGA, POL e CORR (nove pinos): sempre **dreno aberto, sem resistor interno**. Zero acende o LED do opto. Se o pino for posto em 3,3 V, o LED não apaga por inteiro.
- Escrever "apagado" no pino antes de configurá-lo como saída.
- BATE sai do laço principal do programa, nunca de um timer sozinho: um timer continuaria oscilando com o programa travado. Usar de 500 Hz a 1 kHz.
- PAREAR é lido por varredura.
- ECO_1, ECO_2 e ECO_3 usam as linhas de interrupção 0, 1 e 15. A linha 15 é de PB15: escolher a porta B em SYSCFG_EXTICR4 antes de ligar a linha. Sem isso as bordas de ECO_3 não aparecem e o teste de partida falha no canal 3.
- Porta do PC (PA2 e PA15, USART2, 115200): mostra dados e recebe ordens, só na bancada (decisão de 22/12/2026). PA2 parte em nível alto e PA15 tem o resistor interno para 3,3 V. As ordens passam pelas mesmas travas do celular: chave, PAREAR seguro por 3 s, teste de partida, faixas, sinal de vida e 1,5 s de silêncio para parar. **Uma sessão por vez**, do celular ou do PC. A exceção é PARAR, que pelo cabo vale sempre, sem chave e com o celular no comando. O contrato está em [protocolo](../../protocolo/README.md#pelo-cabo-do-pc). O programa de bancada não liga esta porta.
- Luz do Bluetooth (PC13): dreno aberto com o resistor interno ligado, para o pino J11 ir de 0 a 3,3 V. Acesa: o celular está no comando. Acesa com um apagão curto a cada segundo: o PC está no comando.

## Cristal

O STM32 trabalha a 48 MHz com o cristal de 16 MHz (PF0 e PF1). Sem ele o tempo dos pulsos e a serial dependeriam do relógio interno, que erra ±5% (típico).

1. Ao ligar, esperar o cristal por no máximo **100 ms**.
2. Se ele não partir: seguir com o relógio interno só para o celular conectar e ver o motivo 29. **Recusar o teste de partida, armar e reconhecer a falha** até a placa ser desligada. Não há como ignorar isso.
3. Ligar a vigia do relógio (CSS) antes de passar para o cristal, e o freio do TIM1 antes de entregar a ele os pinos LIGA. Se o cristal parar, o próprio chip apaga LIGA nos três canais, sem esperar o programa. O programa então baixa ARMAR, para BATE, guarda o motivo e deixa o cão de guarda reiniciar.
4. Depois desse reinício: tudo desarmado, em falha com o motivo 29. A pessoa reconhece e refaz o teste de partida. Depois de reconhecido, outro reinício com o cristal bom não repete o motivo 29.
5. Se o cristal parar e, depois do reinício, parar de novo antes que a pessoa reconheça a falha, a partida seguinte nem tenta usá-lo e vale a regra 2. Sem isso o STM32 reiniciaria sem parar e o celular nunca veria o motivo.

O limite de 100 ms, a recusa e a regra 5 são **decisões de projeto**, não exigências da folha. A folha do STM32 (DS9773) dá 2 ms típicos de partida, medidos com 8 MHz, e nenhum máximo. O tempo que o CSS leva para perceber a parada **não está confirmado**: não aparece no DS9773 nem no RM0360. Nesse tempo LIGA fica como estava, e quem limita a fase é o corte do circuito. A partida e a parada do cristal só foram emuladas. O ensaio na bancada está **A DEFINIR**.

## Armar e desarmar

1. Nos primeiros 200 ms depois de qualquer reinício: BATE parado e ARMAR em zero.
2. Armar: BATE oscilando, depois uma subida de ARMAR. Antes de uma nova subida, ARMAR fica em zero por 300 ms ou mais.
3. Depois que SAUDE acender, esperar 50 ms antes do primeiro LIGA.
4. Desarmar: apagar LIGA nos três canais, baixar ARMAR e parar BATE por 300 ms. Só parar BATE leva até cerca de 0,1 s.
5. Depois de um desarme ou de uma trava, armar **só por ordem da pessoa**. Nunca sozinho. As únicas exceções são o teste de partida e o [programa de bancada](../../firmware/t2/bancada/README.md), que arma de novo para a segunda polaridade do mesmo ensaio, só com resistor.

## Vigiar enquanto estiver armado

Ler a cada 1 ms. Em qualquer destes casos, desarmar e avisar no aplicativo:

| Sinal | Limite | Motivo |
|---|---|---|
| PAR_ADC | abaixo de 4,3 V em uma leitura | Parada apertada. Um toque de menos de 100 ms pode religar sozinho. O normal é cerca de 5,1 V; a pior leitura normal simulada é 4,56 V |
| PAR_ADC | acima de 5,7 V por 10 ms | Regulador de 5 V alto demais. A maior leitura normal calculada é 5,64 V |
| SAI_ADC | abaixo de 4,1 V por 10 ms, contando a partir de 100 ms depois de ARMAR | Sobrecarga. O normal simulado vai de 4,26 a 5,00 V. Esta regra também protege Q1 na sobrecarga parcial |
| PAR_ADC menos SAI_ADC | acima de cerca de 0,6 V por 20 ms, contando a partir de 100 ms depois de ARMAR | Sobrecarga que o circuito não corta e que aquece R33, R34 e Q1. O normal calculado é de 0,45 a 0,47 V; no limitador passa de 0,62 V. As leituras podem errar cerca de 0,1 V, quase toda a margem. Valor final **A DEFINIR na bancada**: em cada placa, com as ilhas armadas, medir com multímetro a pilha entre o pino 2 de J2 (5V_PAR) e TP3 (5V_SAIDA). Correção, em mV = diferença lida pelo programa menos a do multímetro. **Valor positivo deixa a regra mais frouxa.** Confirmar que o uso normal com três canais não desarma. O ensaio que prova que a sobrecarga ainda desarma também está **A DEFINIR** |
| SAUDE | apagado por 0,5 s em qualquer canal, contando também desde a subida de ARMAR | Trava ou curto. O conversor não aceita curto por mais de 1 s |
| Laço principal | atraso acima de 20 ms | Programa atrasado |

As tensões acima são as da linha de 5 V. No pino do STM32 chega a metade.

- SAUDE que apaga depois de ter acendido, com PAR_ADC e SAI_ADC normais e fora do teste de partida, vira **trava daquele canal na memória do programa**. LIGA desse canal não acende até nova ordem da pessoa, mesmo que SAUDE volte a acender. Desarmar por ordem da pessoa não conta como trava.
- Depois de uma trava que veio durante pulsos, esperar 10 s antes de armar de novo: o capacitor de bloqueio leva esse tempo para descarregar.

## Pulso

- Entre as fases: apagar LIGA, esperar 20 us, trocar POL, esperar 40 us, acender LIGA. Mínimo de 60 us; usar 80 us.
- Fase de no máximo 500 us. O corte do circuito age entre 0,68 e 0,97 ms.
- Soma das fases de no máximo 10% do tempo. O corte age entre 14,3 e 16,1%.
- O opto erra a largura de cada fase: de -9 a +6 us com opto de velocidade típica, de -23 a +9 us nos extremos da folha. A segunda fase pode durar uns 6 us a mais que a primeira. São 96 casos simulados com fase de 200 us, de 0 a 50 graus, com 20 mA em 470 ohm e 50 mA em 47 ohm.
- **Uma carga separada para cada canal, nunca um fio comum entre duas saídas.** O programa nunca pulsa dois canais ao mesmo tempo, mas o circuito não impede isso.
- **Não ligar nem desligar a carga com pulso ativo.** Ao ligar, passam até cerca de 72 mA por 4 a 12 us (até 24 us se Ux11 for lento), mesmo com pedido baixo. Ao desligar, o borne pode ter uma ponta curta de tensão.
- SATUROU **apagado** só prova contato com pedido de 7 a 55 mA e fase de 120 µs ou mais. **Aceso**, vale também abaixo de 7 mA: a corrente pedida não saiu. Por isso, com menos de 7 mA, o programa zera o canal depois de 5 pulsos com ele aceso. Os números abaixo são do canal inteiro simulado; confirmar na bancada:
  - com Qx16 sem solda, ou com Rx26, Rx27, Rx28 ou Rx38 em curto, sai o máximo com qualquer pedido, e ele acende desde 1 mA;
  - ele **não** acende em três casos em que uma das fases sai sem controle, com peças de valor exato: A ou B encostado no terra da ilha, com até 4 mA pedidos; Qx09 com os pinos 1 e 2 em curto, com até 3 mA; Qx08 com os pinos 1 e 2 em curto, com até 2 mA. Ali o programa não percebe, e o teste de partida só acha o de Qx08;
  - com a saída aberta, ele acende sempre com 5 mA ou mais. Com 4 ou 4,5 mA, depende da fase e da placa. Com 3 mA ou menos, uma placa boa não o acende nem assim: se acender, o defeito é da placa;
  - com resistor de até 2000 ohm, uma placa boa não o acende abaixo de 7 mA;
  - com capacitor na carga e fase de 200 µs ou mais, uma placa boa pode acendê-lo a partir de 5 mA, porque falta tensão.
- POL preso com menos de cerca de 30 uA de média não é avisado pelo circuito.

## Bluetooth

Antes de desligar o módulo (BT_LIGA em 1), pôr o pino BT_TX_MCU em zero e deixar BT_TXD sem resistor interno. Sem isso o módulo pode continuar alimentado pela linha de dados e não reiniciar. Tempo para descarregar: **A DEFINIR** na bancada, medindo em TP5.

## Teste de partida

Sem nada ligado na saída. Conferir as três saídas a olho. Qualquer resultado diferente: não armar e avisar.

**Falha nos passos 1, 2 ou 3: apertar a parada e tirar os 12 V**, porque desarmar pode não desligar. **Falha no passo 4: tirar os 12 V e não usar a placa.** Só depois mexer nas saídas.

**Controle**

| Passo | O que fazer | Deve acontecer | Se não acontecer |
|---|---|---|---|
| 1 | Nada ligado | SAI_ADC em zero | Q1 em curto |
| 2 | BATE oscilando, sem ARMAR | SAI_ADC em zero | Q2 em curto |
| 3 | BATE fixo em 1; esperar 300 ms; subir ARMAR; ler SAI_ADC por 50 ms; baixar ARMAR e esperar 300 ms | SAI_ADC em zero | Q3 ou C14 em curto |
| 4 | Pedir que a pessoa aperte e solte a parada | PAR_ADC vai a zero | contato da parada soldado |

**Ilhas**, um canal por vez:

| Passo | O que fazer | Deve acontecer |
|---|---|---|
| 5 | Armar | SAUDE acende em até 0,5 s; SATUROU e ECO apagados. Esperar 50 ms |
| 6 | CORR em 40% por 150 ms. LIGA de 0,4 ms em cada polaridade, com 20 ms entre elas | ECO oscila. SATUROU está aceso no fim de cada uma; o programa lê 10 us antes de apagar LIGA |
| 7 | CORR em zero por 150 ms. LIGA de 0,5 ms a cada 1,25 ms, por até 200 ms | ECO e SATUROU apagados; SAUDE começa aceso e apaga entre 60 e 170 ms |
| 8 | Cortar os 5 V por 300 ms, armar, esperar SAUDE e mais 50 ms. LIGA de 1,5 ms | SATUROU apagado. SAUDE apaga e continua apagado 10 ms depois de LIGA apagar |
| 9 | Cortar os 5 V por 300 ms e armar | SAUDE acende em até 0,5 s |

- Passo 6 errado: Dx12 ou um transistor da ponte em curto, ou algo ligado na saída.
- Passo 7 prova o corte de repetição. Passo 8 prova o corte de fase longa e a memória da trava.
- Só neste teste, com CORR em zero, LIGA pode passar de 10% do tempo e de 500 us. O programa pode cortar e armar sozinho, como na regra 5.
- Durante os passos 7 e 8 a regra de SAUDE apagado por 0,5 s não pode estourar: cortar os 5 V logo depois de ler o resultado.

## Teste de bancada, antes do primeiro uso e periódico

1. **Corte do capacitor, um canal por vez.** Usa um programa à parte, o [programa de bancada](../../firmware/t2/bancada/README.md), porque pede pulsos de uma polaridade só. Uma sessão comum não prova este corte. **Não mude o programa normal para pulsar numa só polaridade.** O ensaio: carga de 220 ohm, 30 mA, LIGA de 0,5 ms a cada 5 ms, só com POL aceso. Na simulação, SAUDE apaga entre o 5º e o 8º pulso; o programa aceita do 4º ao 9º e para no 10º. Cortar os 5 V, esperar 15 s, armar e repetir só com POL apagado. Esperar mais 15 s. Não apagou com POL aceso: Ux12. Não apagou com POL apagado: Ux13. Depois, gravar de novo o programa normal.
2. **Dx12.** Placa desligada e nada na saída. Fonte de 45 V com 10k em série entre os dois pinos da saída, nas duas polaridades. Medir direto na saída: de 33 a 38 V, boa; perto de 41 V, aberta; perto de zero, em curto.
3. Conferir as duas polaridades do pulso com osciloscópio na carga artificial. Ler antes o aviso de medição em [circuito.md](circuito.md).

## O que o teste de partida não acha

- Cortes de VBUS (Ux12, metade A), do capacitor (Ux12 B e Ux13 A) e de corrente acima do pedido (Ux13 B) mortos.
- Ux15 sem atuar, Qx12 ou Qx13 aberto, Qx02 ou Qx03 em curto.
- Dx12, Dx01, Dx10 ou Ux10 aberto; um diodo da ponte em curto; um capacitor de bloqueio em curto.
- Dx01 ou Dx11 virado ou em curto; Dx11, Rx14, Rx31 ou Rx85 aberto; um de Dx02 a Dx09 virado ou aberto (simulado).
- Rx26, Rx27 ou Rx28 em curto: sai o máximo com qualquer pedido. Quem para o canal é o programa, quando vê SATUROU aceso.
- Qx09 com os pinos 1 e 2 em curto, ou A ou B no terra da ilha: numa das fases a corrente sai sem controle. Com pouca corrente pedida o programa também não percebe: veja [Pulso](#pulso).
- Rx86 ou Rx87 aberto.
- Carga de cerca de 450 ohm ou mais esquecida na saída (calculado): SATUROU acende e o passo 6 passa com ela.
- Corte de 5,9 V, corte por sobrecarga e limitador da chave de 5 V.

O teste de bancada acha só o corte do capacitor e Dx12. A [primeira energização](primeira-energizacao.md) acha outros. Na etapa 1: Rx26, Rx27 ou Rx28 em curto. Na etapa 3: o corte de VBUS, Qx03 em curto, Dx01 virado ou em curto, Dx11 virado, e Dx11, Rx14, Rx31 ou Rx85 aberto. Na etapa 8: Dx11 em curto, e um de Dx02 a Dx09 virado ou aberto. Para os que sobram, o ensaio está **A DEFINIR**.
