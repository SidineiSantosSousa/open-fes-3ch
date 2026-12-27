# Programa de bancada: corte do capacitor

Testa, num resistor, se a placa corta sozinha quando a corrente vai toda para um lado só. Quem faz isso são Ux12 e Ux13, que vigiam a tensão nos capacitores de bloqueio.

> **SÓ COM RESISTOR. NUNCA COM UMA PESSOA LIGADA.** Este programa manda, de propósito, pulsos de uma polaridade só, o que o programa normal nunca faz.
> Ao terminar, **grave de novo o programa normal**.

Nunca rodou numa placa. Foi testado só no computador.

## O que ele não faz

- Não liga o Bluetooth nem a porta do PC (J5): o aplicativo não encontra a placa, e **o PARAR TUDO do PC não funciona**.
- Não começa sozinho, nem ao ligar, nem depois de um defeito, nem com o botão preso.
- Não grava nada na memória: a chave do aparelho fica como está.

## Antes

1. Faça a [primeira energização](../../../hardware/placa-t2/primeira-energizacao.md) inteira. Com o programa normal, o teste de partida tem de passar no mesmo dia, nessa mesma placa.
2. Desligue os 12 V, espere 15 s, ligue o gravador e tire o botão de J2, como na etapa 5 da primeira energização. Nada nas saídas. Ligue os 12 V, com limite de 200 mA, e confira o pino J8 (3V3): de 3,2 a 3,4 V.
3. Compile com `./testar.sh` e grave, na pasta `firmware/t2`:

```powershell
openocd -f interface/stlink.cfg -f target/stm32f0x.cfg -c "program build/stm32/bancada_t2.elf verify reset exit"
```

4. Desligue os 12 V e **tire o gravador**.
5. Com os 12 V desligados, prenda um resistor de **220 ohm** na saída do canal que vai testar. Confira o valor com o multímetro antes. Nada nas outras saídas.
6. Ligue o botão de parada em J2 e deixe-o solto. Ligue os 12 V, com limite de 1,0 A na fonte **[P]**.

## Fazer

Tudo com o botão PAREAR, com a haste de plástico, e a luz do Bluetooth (BT na placa, BLUETOOTH na caixa).

1. A luz pisca devagar, tantas vezes quanto o **número do canal**. Um clique passa ao próximo canal.
2. Segure PAREAR por **3 s** e solte. A luz fica **acesa direto**: ensaio em curso, não mexa em nada. Demora cerca de 30 s, ou até 45 s se a placa acabou de ser ligada. No meio, as luzes das ilhas apagam por 15 s e **a placa arma de novo sozinha**. Só acabou quando a luz BLUETOOTH voltar a piscar.
3. Para parar antes: botão de parada, ou um toque em PAREAR. A placa corta na hora. A luz pisca depressa por 15 s, enquanto o capacitor descarrega, e depois mostra o resultado.
4. A luz volta a piscar com o resultado, que se repete até um clique.

**Desligue os 12 V antes de mudar o resistor de canal, e espere 15 s.**

## Ler o resultado

**Passou:** a luz fica acesa 2 s e pisca dois números. São os pulsos até cortar, primeiro com POL aceso e depois com POL apagado. Anote os dois.

| Número | O que quer dizer |
|---|---|
| 6 a 8 | o esperado de uma placa boa, na simulação |
| 4 ou 5 | passa, mas confira Cx09, Cx10 e Cx11: pode faltar um deles. O 5 também aparece com capacitores bons no limite de -20% |
| 9 | passa, mas com folga pequena: repita e confira a corrente no osciloscópio |

**Não passou:** a luz treme 2 s e pisca o número do motivo.

| Piscadas | O que aconteceu | O que olhar |
|---|---|---|
| 1 | parou: botão de parada, toque em PAREAR ou falta dos 5 V | se ninguém tocou, o botão e o cabo em J2 |
| 2 | alimentação fora do normal, ou a chave dos 5 V não desliga | **Aperte a parada e tire os 12 V**: o programa pode não ter conseguido desligar as ilhas. Depois, sem resistor e com a parada solta, meça 12 V, TP2 e TP3. TP3 acima de 0,3 V com a placa desarmada: uma das chaves dos 5 V está em curto, não use a placa |
| 3 | SAUDE não acendeu, apagou quando não devia, ou voltou a acender logo depois do corte | luzes ARMADO e TPx01; depois, os cinco cortes em [circuito.md](../../../hardware/placa-t2/circuito.md#ilha). Se voltou a acender, a trava não segurou: Qx18 e Qx22 |
| 4 | o pedido de corrente não chega à ilha certa | Ux06 e Ux09 |
| 5 | não passou a corrente pedida | o resistor: falta, está em outro canal, tem valor alto ou escapou no meio. Se ele está bom, Qx02 em curto |
| 6 | cortou já nos pulsos normais, de duas polaridades | POL preso (Ux05, Qx10 a Qx13): as duas fases saem do mesmo lado e o próprio corte do capacitor age. Confira no osciloscópio se há uma fase de cada lado. Se houver, o corte de corrente (Ux13, metade B). Veja [circuito.md](../../../hardware/placa-t2/circuito.md#ilha) |
| 7 | **não cortou com POL aceso** | Ux12, metade B |
| 8 | **não cortou com POL apagado** | Ux13, metade A. Antes, com a placa desligada há mais de 1 minuto, meça em cima de Cx09: perto de 100k está certo; muito acima, Rx40 está aberto e o capacitor não descarregou |
| 9 | **não cortou em nenhum dos dois** | capacitor em curto (Cx09, Cx10, Cx11), a medida da tensão dele (Ux11, metade B) ou a trava que solta sozinha (Qx18 e Qx22) |
| 10 | cortou antes do 4º pulso | capacitores faltando ou soltos |
| 11 | o programa se atrasou ou o pulso não saiu | repita; se voltar, não use a placa |
| 12 | o cristal do relógio parou ou não partiu | toque em PAREAR. Se a luz continuar nas 12 piscadas, desligue, espere 15 s e ligue. Se voltar, olhe a solda de Y1, C37 e C38 e não use a placa |

Antes de condenar uma peça por 7, 8 ou 9, confira o fio do resistor e repita uma vez.

Se no meio do ensaio a luz voltar a piscar devagar, sem tremer e sem mostrar resultado, a placa reiniciou. O ensaio não valeu e a escolha voltou ao canal 1. Confira a fonte, escolha o canal de novo e repita. Se acontecer outra vez, não use a placa.

**Placa que não passou não pode ser usada**, nem com o programa normal.

## Depois

1. Desligue os 12 V, espere 15 s e tire o resistor.
2. Grave o programa normal com o mesmo cuidado: gravador ligado, J2 vazio, 12 V com limite de 200 mA. O comando está no [README do programa](../README.md#gravar-nunca-feito). Depois, desligue os 12 V e tire o gravador. A chave não precisa ser gravada de novo.
3. Confira: com o programa normal a luz BLUETOOTH dá **um toque curto a cada 2 s**. Se ela pisca devagar, com meio segundo aceso, ainda é este programa.

## Como é o ensaio

Para cada polaridade:

1. Chave dos 5 V desligada por 15 s, para o capacitor começar vazio.
2. Armar e conferir SAUDE e o pedido de corrente.
3. **20 pulsos normais**, de duas fases, com a mesma corrente e o mesmo tempo ligado. Aqui nada pode cortar. Se cortar, há outro defeito e o ensaio não provaria nada.
4. Pulsos só daquela polaridade: 30 mA, 0,5 ms a cada 5 ms. Para no primeiro corte ou no 10º pulso.
5. Conferir que o corte ficou preso por 20 ms e desligar os 5 V.

Continuam valendo as regras do programa normal: parada física, 5 V, sobrecarga (com a correção gravada na etapa 7), SAUDE, 10% do tempo ligado, laço atrasado e cão de guarda.

### De onde vêm os números

Simulação elétrica da ilha inteira no ngspice, com 220 ohm e 30 mA. **Nada foi medido.**

| Capacitor de bloqueio | Corta no pulso |
|---|---|
| 30 µF, o do projeto | 6 ou 7 |
| de 24 a 36 µF (±20%) | 5 a 8 |
| 20 µF, como se faltasse um dos três | 4 ou 5 |
| 10 µF, como se faltassem dois | 2 ou 3 |

Foram variados VBUS de 21 a 27,5 V e peças a 0 °C e a 70 °C. O maior valor foi 30,5 mA e 25,6 V.

- **Por que 30 mA, e não 40.** Com 40 mA em 220 ohm a placa boa já chega ao limite de tensão dela, e o aviso SATUROU não serviria para ver se falta o resistor.
- **Aviso do resistor.** Com 30 mA, SATUROU fica apagado até 330 ohm e aceso de 1000 ohm para cima, ou com a saída vazia. Entre os dois depende de VBUS. Uma saída em curto **não** é acusada.
- **A tolerância de Ux12 e Ux13 não foi simulada.** Por isso o programa aceita do 4º ao 9º.

## O que ele não prova

- **Que a corrente parou.** "Passou" quer dizer que o corte agiu e SAUDE apagou; nessa hora o programa também para de mandar pulsos. Se Qx02 estiver em curto e Qx12 ou Qx13 aberto, dois defeitos juntos, SAUDE apaga e a ponte continua conduzindo, na simulação.
- Os tetos de 100 mA e 40 V.
- Os cortes de VBUS, de corrente acima do pedido, de fase longa e de repetição. Os dois últimos ficam com o teste de partida.
- Que o corte continua bom depois: repita periodicamente. O intervalo está **A DEFINIR**.
