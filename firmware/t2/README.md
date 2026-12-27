# Programa da placa T2

STM32F030C8T6, 48 MHz pelo cristal de 16 MHz, C11, sem bibliotecas de fora.

> **Só rodou no computador.** Nenhuma placa existe ainda. Nada aqui foi medido, e a placa é só para carga artificial.
> Os tetos de 100 mA e 40 V cabem ao circuito, não a este programa, e ainda não estão provados: a simulação tem casos que passam deles. Os casos estão em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).

## Pastas

| Pasta | O que tem |
|---|---|
| [nucleo](nucleo) | tudo o que decide: estados, pulsos, vigilância, teste de partida, protocolo pelo Bluetooth e pelo cabo do PC. Não conhece o chip |
| [placa](placa) | pinos, temporizadores, conversor, serial e memória do STM32 |
| [bancada](bancada) | **outro programa**, só para resistor: testa o corte do capacitor. Não faz parte do programa normal |
| [testes](testes) | placa, celular e PC simulados, com defeitos injetados |
| [testes/emulador](testes/emulador) | emulador do processador, que executa o programa compilado |
| [ferramentas](ferramentas) | gera a chave de cada aparelho |

Todos os limites e tempos estão em [nucleo/ajustes.h](nucleo/ajustes.h), com a origem de cada um. As mensagens estão em [../../protocolo](../../protocolo).

## Compilar e testar

```bash
./testar.sh
```

Precisa de CMake, Ninja, GCC e arm-none-eabi-gcc, todos no PATH. No Windows, rode no Git Bash, que vem com o Git. O pacote WinLibs (`winget install BrechtSanders.WinLibs.POSIX.UCRT`) traz os três primeiros. O quarto vem na Arm GNU Toolchain.

Os testes do aplicativo também usam este programa: `testes/placa_viva.c` é a placa simulada que responde ao [app](../../app-android) e ao [programa do PC](../../app-pc).

Depois, para rodar o programa compilado para o STM32 num processador emulado (de 1 a 2 minutos):

```bash
testes/emulador/rodar.sh
```

## O que o emulador mostrou

Números do programa real num STM32 emulado, com a placa simplificada. **Não são medições.** Os tempos dos pinos podem errar cerca de 1 µs.

| O quê | Resultado |
|---|---|
| Diferença entre as duas fases | nenhuma; quem marca é o temporizador |
| Intervalo entre as fases, pedindo 80 µs | 82,6 a 83,4 µs |
| Pulsos perdidos a 100 Hz nos três canais, com ordens chegando | nenhum, nem com as maiores mensagens uma atrás da outra sem parar, no celular ou no PC, e a outra ligação cheia de lixo (200 rodadas de cada caso) |
| Por toque, três canais a 100 Hz, com contração de 3 s | um toque dá uma contração do tamanho pedido, com 824 a 826 pulsos ao todo, conforme a hora do toque; nenhum pulso é pulado, nem com toques ou ordens de corrente chegando sem parar; soltar termina na rampa de descida |
| PARAR colado ao toque, antes ou depois dele | sem pulso depois do PARAR; ARMAR cai em até 0,8 ms |
| Parada física até desarmar | até 1,1 ms; até 1,4 ms com uma ou com as duas ligações cheias de mensagens |
| PARAR do celular ou do PC até desarmar, depois que a mensagem chega ao STM32 | até 0,8 ms; até 1,3 ms com uma ou com as duas ligações cheias |
| PARAR pelo cabo, sem chave, com o celular no comando | até 1,1 ms |
| Celular ou PC mudo | para em até 1,5 s da última mensagem que ele provou ter ouvido |
| Laço travado | reinício em 66 a 133 ms, conforme o relógio interno. Nada religa sozinho |
| Cristal que não parte | espera 100 ms, segue no relógio interno, o celular vê o motivo 29 e toda ordem de testar ou armar é recusada |
| Cristal que para em sessão, depois que o chip percebe | LIGA apaga na hora, pelo próprio chip; ARMAR cai 4 µs depois; reinício em 79 a 133 ms, com o motivo 29. Nada religa sozinho |
| SAUDE aceso até o primeiro pulso | 55 ms ou mais (a regra pede 50) |
| Sinal de volta (ECO) preso num canal | o teste de partida para com o motivo 46, no canal certo |
| Processador ocupado em sessão | cerca de 16% |

## Como funciona

1. **Ligar.** Tudo apagado por 200 ms. Nada é armado sozinho. O primeiro teste só é aceito 10 s depois, porque pode ter havido uma trava antes de desligar.
2. **Teste de partida**, por ordem da pessoa e sem nada ligado nas saídas. Faz os 9 passos de [regras-do-programa.md](../../hardware/placa-t2/regras-do-programa.md). No passo 4 a pessoa aperta e solta a parada.
3. **Programa**: frequência, fases, rampas, ciclo, canais, e se cada contração vem sozinha ou espera um toque. Fora da faixa, é recusado inteiro.
4. **Armar**, depois **iniciar**. As correntes começam em zero e a pessoa sobe uma a uma, até 2 mA por ordem e 5 mA por segundo.
5. **Parar**: pelo aplicativo, pelo PC, pela parada física, por perda de quem comanda ou por falha. Corta na hora, sem rampa. Só o fim normal da sessão desce com rampa.
6. Depois de falha: reconhecer e refazer o teste de partida.
7. **Sem o cristal**, o aparelho só avisa: fica em falha (motivo 29) e não testa nem arma até ser desligado. Se o cristal para em uso, tudo apaga e o programa reinicia em falha. As regras estão em [regras-do-programa.md](../../hardware/placa-t2/regras-do-programa.md#cristal). No programa de bancada, a luz treme e pisca 12 vezes.

**Programa por toque:** iniciar não solta nenhum pulso. Cada toque da pessoa, no celular ou no PC, faz uma contração com a forma do programa. Depois vem um descanso que ninguém pula. O canal que estava contraindo e não foi pedido solta pela rampa. A corrente só sobe durante a contração. Se a contração acaba, ou é solta, no meio de uma subida, fica a corrente do pulso mais forte que saiu desde a última vez que a pessoa baixou, ou zero se nem 1 mA saiu. O próximo toque começa nela, e só sobe com ordem nova do celular ou do PC.

Contração curta demais é recusada com o programa. Subida e tempo firme precisam somar 0,5 s, senão a corrente não teria tempo de sair do zero. E o relógio dos pulsos não recomeça com o toque: para sempre haver um pulso com a força inteira, o tempo firme precisa ser de pelo menos 1 segundo dividido pela frequência, mais 0,1 s. Sem isso, dois toques iguais podiam sair com força diferente. Está conferido na placa simulada, com programas ao acaso de 1 a 100 Hz.

Os [programas dos estudos](../../programas) ficam no aplicativo e no PC. A placa recebe só os números, confere todos e não sabe de que estudo vieram.

Os três canais nunca pulsam juntos. Um pulso que atrasa é pulado, nunca acumulado.

**Eletrodo solto:** se o canal satura numa corrente que antes era entregue, ou nunca entregou nada, ele é zerado e só volta com nova subida da pessoa, pedida depois que a placa contou o aviso ao celular ou ao PC. Uma ordem de baixar que já vinha a caminho não religa o canal. Mau contato que vai e volta também zera. Se falta tensão numa corrente nova, a corrente escolhida volta para 95% do maior valor já entregue, o canal avisa e não deixa subir; nada é compensado.

Com pouquíssimos pulsos por ciclo (1 a 5 Hz ligado por até 2 s) isso pode demorar muito ou não acontecer. Nenhum programa de estudo usa menos de 20 Hz.

**Abaixo de 7 mA pedidos**, o aviso apagado não prova que o eletrodo está preso. Aceso, vale: depois de 5 pulsos o canal é zerado, com o mesmo aviso de eletrodo solto. Assim o canal também para quando a placa estraga e passa a mandar corrente demais com qualquer pedido, como com Qx16 sem solda ou com Rx26, Rx27, Rx28 ou Rx38 em curto. Não pega tudo: com 4 mA ou menos, há defeitos que deixam uma das fases sair sem controle sem acender o aviso. Estão nas [regras do programa](../../hardware/placa-t2/regras-do-programa.md#pulso), com os números.

- **Se o canal zerar com 3 mA ou menos escolhidos, sem você ter acabado de baixar a corrente, o defeito é da placa. Se zerar com o fio bem preso, pode ser.** Nos dois casos não suba de novo: a cada nova subida ainda saem uns 5 pulsos fortes, de até 68 mA na simulação. Pare tudo, desligue e procure o defeito como na [etapa 8 da primeira energização](../../hardware/placa-t2/primeira-energizacao.md#etapa-8-primeiros-pulsos-em-um-resistor): primeiro medir com a placa desligada, depois refazer o teste de partida.
- O teste de partida acha Qx16 solto e Rx38 em curto, mas não acha Rx26, Rx27 ou Rx28 em curto. Esses se acham medindo TPx07 contra GND ILHA com a placa desligada: perto de 33 ohm.
- Com capacitor na carga de teste e fase longa, uma placa boa também pode zerar, a partir de 5 mA.

**Celular ou PC:** toda ordem, menos parar, prova que é recente. Sem prova nova por 1,5 s, para. Só um comanda por vez. O PC entra pela porta J5, só na bancada, com a mesma chave e o botão PAREAR; a permissão dele some ao desligar. PARAR pelo cabo vale sempre. A luz do Bluetooth fica acesa com o celular no comando, e acesa com um apagão curto por segundo com o PC.

## Gravar (nunca feito)

Este programa é só para a placa de 22/12/2026, com ECO_3 no pino PB15. **Não o use numa placa feita com arquivos anteriores:** ali PB15 não tem ligação. No emulador, com o pino parado em 0 ou em 1, o teste de partida para no canal 3 (motivo 46 ou 47), mas não conte com isso.

Na primeira vez, siga a [primeira energização](../../hardware/placa-t2/primeira-energizacao.md). Grave com a placa **sem nada nas saídas**. Primeiro a chave, numa pasta fora do projeto. Cada arquivo serve uma única vez; se o chip for apagado, gere outro:

O Python que vem com o KiCad serve:

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" ferramentas/gera_chave.py C:/chaves-fes
```

Esse é o caminho do KiCad instalado só para um usuário. Instalado para todos, ele costuma ficar em `C:\Program Files\KiCad\10.0\bin`. Qualquer Python 3 também serve: o gerador só usa o que já vem com o Python.

```powershell
openocd -f interface/stlink.cfg -f target/stm32f0x.cfg -c "program C:/chaves-fes/chave-ID.bin 0x0800EC00 verify exit"
```

Depois o programa:

```powershell
openocd -f interface/stlink.cfg -f target/stm32f0x.cfg -c "program build/stm32/fes_t2.elf verify reset exit"
```

O gerador também faz o código QR da etiqueta. **O arquivo da etiqueta contém a chave**: quem o tiver pode comandar o aparelho. Guarde fora do projeto e não mande a ninguém.

Quem abrir a caixa e ligar um gravador consegue ler a chave. Proteção de leitura do chip: **A DEFINIR**.

## Falta definir ou medir na bancada

| Item | Por que importa |
|---|---|
| Relação entre CORR e corrente real | a conta em `ajustes.h` é calculada. A placa não mede a corrente |
| Diferença PAR menos SAI de cada placa | a margem da regra de 0,6 V é quase toda o erro de leitura. Ordem CALIBRAR |
| Corte do capacitor de bloqueio | este programa não consegue testá-lo. O [programa de bancada](bancada/README.md) está escrito, mas nunca rodou numa placa |
| Descarga do módulo Bluetooth (1 s, proposto) | se for pouco, o módulo não reinicia |
| Firmware que vem no PB-03F e como ele divide os blocos | com outro firmware não há comunicação |
| Partida do cristal na placa | o limite de 100 ms é decisão de projeto: a folha do STM32 dá 2 ms típicos, medidos com 8 MHz, e nenhum máximo |
| Tempo que o chip leva para perceber que o cristal parou | não confirmado: não aparece no DS9773 nem no RM0360. O emulador supõe 10 µs. Até perceber, LIGA fica como estava; se demorar, quem corta a fase longa é o circuito |
| Exatidão do relógio interno com a temperatura | ±5% típico. Só importa sem o cristal: a serial pode falhar, e aí o celular não conecta e não vê o motivo 29 |
| Limite de carga por área de eletrodo | falta fonte clínica |
| SATUROU com a saída aberta, de 3 a 10 mA e em fases de 120 µs | é ele que mostra o eletrodo solto. Vêm de simulação os limites de 7 mA e 120 µs, e também que com 3 mA ou menos ele só acende com a placa estragada |
| Tempo para os 5 V das ilhas sumirem ao desarmar | se passar de uns 0,3 s, armar logo depois de parar pode acusar chave em curto sem ela estar |
| Valores marcados [P] em `ajustes.h` | são propostas do projeto, não requisitos aprovados |
