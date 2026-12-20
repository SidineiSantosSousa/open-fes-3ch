# Programa da placa T2

STM32F030C8T6, 48 MHz, C11, sem bibliotecas de fora.

> **Só rodou no computador.** Nenhuma placa existe ainda. Nada aqui foi medido, e a placa é só para carga artificial.
> Os tetos de 100 mA e 40 V cabem ao circuito, não a este programa, e ainda não estão provados: a simulação tem casos que passam deles. Os casos estão no [README da placa](../../hardware/placa-t2/README.md).

## Pastas

| Pasta | O que tem |
|---|---|
| [nucleo](nucleo) | tudo o que decide: estados, pulsos, vigilância, teste de partida, protocolo. Não conhece o chip |
| [placa](placa) | pinos, temporizadores, conversor, serial e memória do STM32 |
| [bancada](bancada) | **outro programa**, só para resistor: testa o corte do capacitor. Não faz parte do programa normal |
| [testes](testes) | placa e celular simulados, com defeitos injetados |
| [testes/emulador](testes/emulador) | emulador do processador, que executa o programa compilado |
| [ferramentas](ferramentas) | gera a chave de cada aparelho |

Todos os limites e tempos estão em [nucleo/ajustes.h](nucleo/ajustes.h), com a origem de cada um. As mensagens estão em [../../protocolo](../../protocolo).

## Compilar e testar

```bash
./testar.sh
```

Precisa de CMake, Ninja, GCC e arm-none-eabi-gcc.

Os testes do aplicativo também usam este programa: `testes/placa_viva.c` é a placa simulada que responde ao [app](../../app-android).

Depois, para rodar o programa compilado para o STM32 num processador emulado (cerca de 1 minuto):

```bash
testes/emulador/rodar.sh
```

## O que o emulador mostrou

Números do programa real num STM32 emulado, com a placa simplificada. **Não são medições.** Os tempos dos pinos podem errar cerca de 1 µs.

| O quê | Resultado |
|---|---|
| Diferença entre as duas fases | nenhuma; quem marca é o temporizador |
| Intervalo entre as fases, pedindo 80 µs | 82,9 a 83,4 µs |
| Pulsos perdidos a 100 Hz nos três canais, com ordens chegando | nenhum |
| Parada física até desarmar | até 1,1 ms; até 2,5 ms com o rádio cheio de mensagens |
| PARAR do celular até desarmar, depois que a mensagem chega ao STM32 | até 1 ms |
| Celular mudo | para em até 1,5 s da última mensagem que ele provou ter ouvido |
| Laço travado | reinício em 66 a 133 ms, conforme o relógio interno. Nada religa sozinho |
| SAUDE aceso até o primeiro pulso | 55,5 ms ou mais (a regra pede 50) |
| Processador ocupado em sessão | cerca de 15% |

## Como funciona

1. **Ligar.** Tudo apagado por 200 ms. Nada é armado sozinho. O primeiro teste só é aceito 10 s depois, porque pode ter havido uma trava antes de desligar.
2. **Teste de partida**, por ordem da pessoa e sem nada ligado nas saídas. Faz os 9 passos de [regras-do-programa.md](../../hardware/placa-t2/regras-do-programa.md). No passo 4 a pessoa aperta e solta a parada.
3. **Programa**: frequência, fases, rampas, ciclo e canais. Fora da faixa, é recusado inteiro.
4. **Armar**, depois **iniciar**. As correntes começam em zero e a pessoa sobe uma a uma, até 2 mA por ordem e 5 mA por segundo.
5. **Parar**: pelo aplicativo, pela parada física, por perda do celular ou por falha. Corta na hora, sem rampa. Só o fim normal da sessão desce com rampa.
6. Depois de falha: reconhecer e refazer o teste de partida.

Os três canais nunca pulsam juntos. Um pulso que atrasa é pulado, nunca acumulado.

**Eletrodo solto:** se o canal satura numa corrente que antes era entregue, ou nunca entregou nada, ele é zerado e só volta com nova subida da pessoa. Mau contato que vai e volta também zera. Se falta tensão numa corrente nova, a corrente escolhida volta para 95% do maior valor já entregue, o canal avisa e não deixa subir; nada é compensado.

Com pouquíssimos pulsos por ciclo (1 a 5 Hz ligado por até 2 s) isso pode demorar muito ou não acontecer. Abaixo de 7 mA o circuito não avisa com certeza que o eletrodo soltou.

**Celular:** toda ordem, menos parar, prova que é recente. Sem prova nova por 1,5 s, para.

## Gravar (nunca feito)

Na primeira vez, siga a [primeira energização](../../hardware/placa-t2/primeira-energizacao.md). Grave com a placa **sem nada nas saídas**. Primeiro a chave, numa pasta fora do projeto. Cada arquivo serve uma única vez; se o chip for apagado, gere outro:

O Python que vem com o KiCad serve:

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" ferramentas/gera_chave.py C:/chaves-fes
```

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
| Exatidão do relógio interno com a temperatura | ±5% típico. Muda a frequência dos pulsos e pode atrapalhar a serial |
| Limite de carga por área de eletrodo | falta fonte clínica |
| SATUROU com a saída aberta, de 5 a 10 mA e em fases de 120 µs | é ele que mostra o eletrodo solto. Os limites de 7 mA e 120 µs vêm de simulação |
| Tempo para os 5 V das ilhas sumirem ao desarmar | se passar de uns 0,3 s, armar logo depois de parar pode acusar chave em curto sem ela estar |
| Valores marcados [P] em `ajustes.h` | são propostas do projeto, não requisitos aprovados |
