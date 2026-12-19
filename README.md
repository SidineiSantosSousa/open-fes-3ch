# Placa FES T2: estimulador elétrico de 3 canais isolados

> **Somente bancada, com carga artificial. Não ligar em pessoas.**
> A T2 ainda não foi fabricada nem medida: todos os números abaixo são de desenho, cálculo ou simulação. Não é um produto médico e não tem certificação.
> O STM32 vem sem programa. Esta pasta não traz o programa, o esquema nem os testes de bancada. **Sem eles, não energize a placa.**

![Placa T2 em 3D](imagens/3d.png)

- [Topologia](#topologia)
- [Processo de desenvolvimento](#processo-de-desenvolvimento)
- [Arquivos de fabricação](#arquivos-de-fabricação)
- [O que falta provar](#o-que-falta-provar)
- [Cuidados na bancada](#cuidados-na-bancada)

## Topologia

Uma parte de controle manda em três ilhas. Cada ilha é um estimulador com energia e limites próprios. Nenhum fio de cobre liga uma ilha à outra nem ao controle.

```mermaid
flowchart LR
    F["Fonte externa<br/>12 V"] --> B["Fusível, diodo e<br/>conversor para 5 V"]
    B --> S["STM32F030<br/>comanda e vigia"]
    B --> P["Parada física<br/>contato NF"]
    P --> Q["Chave dos 5 V<br/>das ilhas"]
    C["Celular"] -. Bluetooth .-> R["Módulo<br/>PB-03F"]
    R --- S
    S -. libera .-> Q
    Q ==>|"conversor isolado"| I1["Ilha 1"] --> O1["Saída 1"]
    Q ==>|"conversor isolado"| I2["Ilha 2"] --> O2["Saída 2"]
    Q ==>|"conversor isolado"| I3["Ilha 3"] --> O3["Saída 3"]
    S <-. "6 sinais por luz" .-> I1
    S <-. "6 sinais por luz" .-> I2
    S <-. "6 sinais por luz" .-> I3
```

### Energia

1. A fonte externa de 12 V passa por fusível e diodo. O TPS54202 baixa para 5,17 V.
2. Os 5 V das ilhas passam pelo botão de parada e por uma chave. Ela só conduz com a parada fechada, uma ordem de armar e um sinal que o programa precisa repetir sem parar.
3. Em cada ilha, um conversor isolado H0524S-2WR2 leva os 5 V a cerca de 24 V.

### Dentro de cada ilha

- Uma ponte inverte o sentido da corrente. O programa pede duas fases iguais e opostas, para a carga ficar perto de zero. Os optoacopladores podem mudar a largura de cada fase em alguns microssegundos.
- Dois limitadores seguram a corrente perto de 68 mA. Capacitores em série bloqueiam corrente contínua.
- Cinco cortes travam a ilha sem depender do programa: tensão alta, desequilíbrio de carga, corrente acima do pedido, fase longa e repetição alta. O corte de corrente só age em pedidos de até cerca de 50 mA; acima disso, quem segura são os limitadores. O teste de partida não percebe se os cortes de tensão, de carga ou de corrente estiverem mortos.
- Seis optoacopladores LTV-817S fazem a conversa: três levam ordens e três trazem avisos.

O programa nunca pulsa dois canais ao mesmo tempo. O circuito não impede isso: depende do programa.

Os tetos de engenharia, por canal, são 100 mA e 40 V entre os eletrodos. Eles não são valores de tratamento.

### Isolação

| O que atravessa | Peça | Isolação declarada |
|---|---|---|
| Energia, uma por canal | H0524S-2WR2 | 6 kV em corrente contínua |
| Sinais, seis por canal | LTV-817S | 5 kV |

No desenho, o cobre de regiões diferentes fica a 8,03 mm ou mais. A exceção são os pinos de cada conversor, a 6,02 mm em linha reta; um rasgo leva o caminho pela superfície a cerca de 10,4 mm. O corpo do optoacoplador e o do conversor podem ter um caminho menor que esses. São medidas do arquivo, **não um ensaio de isolação**.

### Por que esta topologia

| Opção estudada | Canais isolados | Custo estimado por placa, lote de 5 |
|---|---|---|
| Projeto anterior: três ilhas com processador e relé em cada | sim | US$ 103 |
| Saída única, repartida entre os três canais | não | US$ 16 |
| **T2: três ilhas sem processador, conversor de 6 kV** | **sim** | **US$ 33** |

Manter os canais isolados foi uma decisão do projeto, mesmo com uma opção mais barata. A conta é de 19/12/2026, sem frete, imposto, fonte nem botão de parada.

## Processo de desenvolvimento

1. **Requisitos.** Três canais, placa de até 100 x 100 mm, Bluetooth, parada física que não depende do celular e limites também por circuito, não só pelo programa.
2. **Projeto anterior.** Placa com três ilhas e um processador em cada. O projeto ficou completo, mas custaria cerca de US$ 103 por placa.
3. **Estudo de topologias.** Seis opções comparadas em custo, isolação e falhas. A T2 saiu desse estudo.
4. **Simulação.** Ilha e controle simulados em uso normal e com peças em falha. Os defeitos achados mudaram o circuito: por exemplo, dois resistores de 100 ohm por canal entraram para conter a ponta de tensão ao abrir a carga no meio do pulso.
5. **Esquema e placa, no KiCad 10.** Quatro camadas, peças só na frente. Regras elétricas sem avisos e regras da placa sem problemas. As 292 redes conferem com uma lista de ligações escrita à parte.
6. **Programa do STM32.** Testado no computador com placa e celular simulados: 18 de 18 grupos passam. Também rodou num STM32 emulado.
7. **Aplicativo Android.** Em desenvolvimento.
8. **Fabricação.** Arquivos lidos pelo site da JLCPCB, com 52 tipos de peça encontrados e os giros conferidos no visualizador, menos o de U5.
9. **Próximo passo.** Montar, medir um canal com carga artificial e só depois os outros.

| Simulação da ilha | Resultado |
|---|---|
| Uso normal, 432 combinações de pedido, carga, tensão e temperatura | nenhum corte indevido; até 65,5 mA e 27,1 V |
| Falhas simples, 2257 casos com resultado | até 71,8 mA e cerca de 34 V |
| Abrir a carga no meio do pulso, 18 casos | até 33 V |

As 432 combinações e as falhas simples são de antes da última mudança do circuito. Depois dela, 144 casos de uso normal foram repetidos: nenhum corte indevido, até 65,6 mA e 27,1 V. As falhas simples não foram repetidas, e outros 83 casos não terminaram: continuam sem resposta.

| Frente | Verso |
|---|---|
| ![Frente da placa](imagens/frente.png) | ![Verso da placa](imagens/verso.png) |

## Arquivos de fabricação

| Pasta | Arquivo | Para quê |
|---|---|---|
| `jlcpcb` | `gerber.zip` | fabricar a placa |
| `jlcpcb` | `BOM.xlsx` | lista de peças que a JLCPCB monta |
| `jlcpcb` | `CPL.xlsx` | posição e giro de cada peça |
| `lcsc` | `BOM.xlsx` | peças compradas na LCSC e soldadas à mão |

### Placa, na JLCPCB

1. Envie `gerber.zip`: 4 camadas, 1,6 mm, 100 x 100 mm, cobre de 1 oz fora e 0,5 oz dentro. Há três rasgos e um recorte na borda, com corte fresado.
2. Escolha a montagem só na frente (Top Side) e envie `BOM.xlsx` e `CPL.xlsx`.
3. O serviço Economic não monta o módulo Bluetooth U6. Nesse caso, siga sem ele e solde à mão. O serviço Standard monta, custa mais e acrescenta trilhos de 5 mm em dois lados.
4. Peça a confirmação de posicionamento (Confirm Parts Placement) e confira o pino 1 de U5: o visualizador do site não tem o desenho dele. Os outros giros foram vistos ali em 19/12/2026 e bateram com o projeto.

Não troque estas peças por parecidas, porque os pinos 1 e 2 podem vir invertidos:

- CJ431 (C3113): o CD431 tem outra ordem de pinos.
- Conversor YLPTEC H0524S-2WR2 (C7468875): não use o H0524S-2W da marca rlt (C20598679). Os pinos 1 e 2 são invertidos, e ele só aceita 1 uF na saída.

### Peças soldadas à mão, na LCSC

As quantidades de `lcsc/BOM.xlsx` são para **2 placas montadas**. A coluna "Por placa" serve para outras quantidades. O módulo Bluetooth tem 1 de reserva, e o pedido mínimo da barra de pinos é de 20 unidades.

- Bornes: entrada do fio para fora da placa.
- Conversores: pino 1 na ilha quadrada.
- Módulo U6: antena para fora, sobre o recorte da borda.

Faltam nessa lista, por placa, porque não têm código da LCSC no projeto:

- 1 fonte externa de 12 V, ligada em J1 (modelo a definir).
- 1 botão de parada com retenção e contato NF, ligado em J2 (modelo a definir). Sem ele, as ilhas não ligam.
- 4 pinos de plástico de 3 mm para os furos H1 a H4. **Nunca use metal**: os furos ficam nas faixas de isolação.
- 4 pés de silicone adesivos, com até 6 mm de diâmetro e 5 mm ou mais de altura, nos círculos PE do verso.
- 3 argolas de fio rígido em TP109, TP209 e TP309, para a garra de terra do osciloscópio.

Preços e estoques mudam: confira antes de comprar.

## O que falta provar

- **O teto estrito ainda está em aberto.** Com um fio da saída em curto com o terra ou a alimentação da ilha, a simulação ainda mostra uma ponta muito curta de até 106 mA, acima do teto de 100 mA. O valor depende do cabo e da placa.
- **Uma falha só também pode passar de 40 V.** Se o resistor R186 ou R187, ou o equivalente dos canais 2 e 3, abrir, desligar a carga no meio do pulso gera uma ponta de 116 V na simulação, e nenhum teste da placa avisa. Mesmo com a placa boa, o teto de 40 V ao abrir a carga ainda precisa ser medido.
- Duas falhas ao mesmo tempo também podem passar de 40 V: um caso simulado deu 42 V.
- Isolação, aquecimento e corrente real: nada foi ensaiado.
- O programa que vem de fábrica no PB-03F e a homologação dele na Anatel não foram confirmados.

## Cuidados na bancada

- **Carga de teste:** todo capacitor precisa de 220 ohm ou mais em série.
- **Não ligue nem desligue a carga com pulso ativo.** Ao ligar, a simulação chega a 72 mA mesmo com pedido baixo.
- **Osciloscópio:** meça uma ilha por vez, com ponta diferencial ou osciloscópio a bateria. Nunca ligue as garras de terra em duas ilhas, nem numa ilha e no controle: num osciloscópio comum elas são ligadas entre si e à tomada. Na ilha, a garra vai só no GND da ilha, nunca num fio da saída.
- **Parada:** um toque curto, de menos de 100 ms, pode religar as ilhas sozinho. Quem evita isso é o programa.
- **Sobrecarga parcial:** um defeito que puxe de 1,1 a 1,4 A dos 5 V das ilhas aquece R33 e R34 sem prazo. Só o programa desliga.
- **Tensão dos conversores:** com os três canais em pulso, meça TP3. Abaixo de 4,5 V, não siga.
