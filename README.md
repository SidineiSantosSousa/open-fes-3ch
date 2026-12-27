# Placa FES T2: estimulador elétrico de 3 canais isolados

> **Somente bancada, com carga artificial. Não ligar em pessoas.**
> A T2 ainda não foi fabricada nem medida: todos os números abaixo são de desenho, cálculo ou simulação. Não é um produto médico e não tem certificação.
> O STM32 vem sem programa. O [firmware](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/firmware/t2), o [aplicativo](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/app-android) e o [programa do PC](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/app-pc) estão aqui, mas nunca foram usados com uma placa de verdade. Antes de energizar, leia as [notas do circuito](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/circuito.md) e os [testes de bancada](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/regras-do-programa.md). **Só energize seguindo a [primeira energização](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/primeira-energizacao.md), etapa por etapa.** Esse roteiro nunca foi executado, e os testes ainda têm valores em aberto.

![Placa T2 em 3D](imagens/3d.png)

Imagem gerada no computador. O modelo 3D dos bornes azuis é do [SnapMagic](https://www.snapeda.com/). Os três conversores pretos, o módulo Bluetooth e o botão PAREAR são blocos simplificados.

- [Topologia](#topologia)
- [Controle de corrente](#controle-de-corrente)
- [Caixa](#caixa)
- [Ligação dentro da caixa](#ligação-dentro-da-caixa)
- [O que ajuda a montar certo](#o-que-ajuda-a-montar-certo)
- [Processo de desenvolvimento](#processo-de-desenvolvimento)
- [Arquivos de fabricação](#arquivos-de-fabricação)
- [Fonte de 12 V](#fonte-de-12-v)
- [Programas, protocolo e placa](#programas-protocolo-e-placa)
- [Placa T3, com leitura do músculo](#placa-t3-com-leitura-do-músculo)
- [O que falta provar](#o-que-falta-provar)
- [Cuidados na bancada](#cuidados-na-bancada)
- [Licença](#licença)

## Topologia

Uma parte de controle manda em três ilhas. Cada ilha é um estimulador com energia e limites próprios. Nenhum fio de cobre liga uma ilha à outra nem ao controle.

![Diagrama: a fonte e o controle à esquerda, três ilhas isoladas à direita](imagens/topologia.png)

Linha cheia é energia; tracejada é sinal. O amarelo é a barreira: só passam o conversor isolado e seis sinais por luz em cada canal.

### Energia

1. A fonte externa de 12 V entra no borne J1. É uma [fonte de classe médica](#fonte-de-12-v), a Mean Well GSM25B12-P1J. O aparelho não liga direto na tomada. A entrada tem fusível de 1,5 A e um diodo: com os fios trocados, a placa não deve ligar. O TPS54202 baixa para 5,17 V.
2. Os 5 V das ilhas passam pelo botão de parada e por uma chave. Ela só conduz com a parada fechada, uma ordem de armar e um sinal que o programa precisa repetir sem parar.
3. Em cada ilha, um conversor isolado H0524S-2WR2 leva os 5 V a cerca de 24 V.

### Dentro de cada ilha

![Forma do pulso: duas fases iguais e opostas](imagens/pulso.png)

- Uma ponte inverte o sentido da corrente. O programa pede duas fases iguais e opostas, para a carga ficar perto de zero. Os optoacopladores podem mudar a largura de cada fase em alguns microssegundos.
- Dois limitadores seguram a corrente perto de 68 mA. Capacitores em série bloqueiam corrente contínua.
- Cinco cortes travam a ilha sem depender do programa: tensão alta, desequilíbrio de carga, corrente acima do pedido, fase longa e repetição alta. O corte de corrente só age em pedidos de até cerca de 50 mA; acima disso, quem segura são os limitadores. O teste de partida não percebe se os cortes de tensão, de carga ou de corrente estiverem mortos.
- Seis optoacopladores LTV-817S fazem a conversa: três levam ordens e três trazem avisos.

O programa nunca pulsa dois canais ao mesmo tempo. O circuito não impede isso: depende do programa.

Os tetos de engenharia, por canal, são 100 mA e 40 V entre os eletrodos. Eles não são valores de tratamento.

### Isolação

A placa tem quatro regiões separadas. As faixas amarelas não têm cobre em nenhuma camada.

<img src="imagens/isolamento.png" width="620" alt="Placa com o controle e as três ilhas marcados, separados por faixas sem cobre">

| O que atravessa | Peça | Isolação declarada |
|---|---|---|
| Energia, uma por canal | H0524S-2WR2 | 6 kV em corrente contínua |
| Sinais, seis por canal | LTV-817S | 5 kV |

No desenho, o cobre de regiões diferentes fica a 8,03 mm ou mais. A exceção são os pinos de cada conversor, a 6,02 mm em linha reta; um rasgo leva o caminho pela superfície a cerca de 11,2 mm entre eles e a cerca de 9,6 mm até o cobre mais perto do outro lado. O corpo do optoacoplador e o do conversor podem ter um caminho menor que esses. São medidas do arquivo, **não um ensaio de isolação**.

### Por que esta topologia

| Opção estudada | Canais isolados | Custo estimado por placa, lote de 5 |
|---|---|---|
| Projeto anterior: três ilhas com processador e relé em cada | sim | US$ 103 |
| Saída única, repartida entre os três canais | não | US$ 16 |
| **T2: três ilhas sem processador, conversor de 6 kV** | **sim** | **US$ 33** |

Manter os canais isolados foi uma decisão do projeto, mesmo com uma opção mais barata. A conta é de 19/12/2026, sem frete, imposto, fonte nem botão de parada.

## Controle de corrente

Quem escolhe a corrente é o celular, ou o PC na bancada. Quem a mantém é um circuito dentro de cada ilha, sem ajuda do programa durante o pulso. Se a resistência da carga muda, o circuito ajusta a tensão na carga para a corrente ficar perto da pedida, até onde os 24 V da ilha alcançam.

Os números desta parte são de cálculo e simulação. **Nada foi medido.**

### O caminho do pedido

![Diagrama do controle de corrente: o pedido sai do celular, passa pelo STM32 e pela barreira e chega ao comparador, que ajusta o transistor até o resistor de medida dar o valor certo](imagens/corrente-malha.png)

O x é o número do canal: Qx14 é Q114, Q214 ou Q314.

1. O celular, ou o PC, manda o pedido em mA. O STM32 aceita até 50 mA. Um pedido maior sobe no máximo 5 mA por segundo; um pedido menor vale na hora, e a corrente acompanha em cerca de um décimo de segundo. Depois, a cada ciclo de estímulo, a corrente volta ao valor pedido no tempo da rampa do programa, que pode ser zero.
2. O STM32 pisca o sinal CORR cerca de mil vezes por segundo. Quanto maior o pedido, mais tempo ele fica aceso em cada piscada.
3. Um optoacoplador leva esse sinal por luz até a ilha. Dois filtros transformam o tempo aceso numa tensão, VSET.
4. A corrente da carga volta por um resistor de 33,3 ohm (três de 100 ohm em paralelo). A tensão nele mostra a corrente que está passando.
5. O comparador Ux11 olha as duas tensões e deixa passar mais ou menos corrente pelo transistor Qx14 até elas combinarem. Essa é a realimentação, em azul no diagrama.
6. Outros dois sinais cuidam do pulso: LIGA diz quando ele começa e termina, e POL diz para que lado a corrente passa.

### Do pedido à corrente

![Três pedidos, 10, 30 e 50 mA: o sinal CORR fica aceso 17,2%, 42,7% e 68,1% do tempo, e VSET vale 0,43 V, 1,07 V e 1,70 V](imagens/corrente-pedido.png)

A conta, sem as tolerâncias das peças:

- VSET = parte do tempo em que CORR fica aceso × 2,5 V
- corrente em mA = 1000 × (1,047 × VSET − 0,117 V) ÷ 33,3 ohm

Exemplo com 20 mA: 0,299 × 2,5 V = 0,75 V, e 1000 × (1,047 × 0,75 − 0,117) ÷ 33,3 dá cerca de 20 mA.

O desconto de 0,117 V é de propósito: sem ele, o pedido zero poderia deixar passar um resto de corrente.

Na simulação, com peças de valor exato e carga de 100 ohm, a corrente fica a até cerca de 1,3 mA do pedido entre 10 e 50 mA. Com 50 mA, por exemplo, sairiam uns 48,7 mA. Com 5 mA o erro pesa mais: sairiam cerca de 6,1 mA. As tolerâncias das peças não entram nessa conta. Falta medir na placa.

### Até onde a corrente se mantém

![Gráfico da corrente contra a resistência da carga, para pedidos de 10, 20, 30 e 50 mA: cada curva é plana e depois cai](imagens/corrente-carga.png)

Para manter a corrente numa carga maior, é preciso mais tensão, e a ilha só tem 24 V. Uma parte fica no próprio circuito.

| Pedido | Na simulação, mantém a corrente até cerca de |
|---|---|
| 10 mA | 1800 ohm |
| 20 mA | 750 ohm |
| 30 mA | 400 ohm |
| 50 mA | 120 ohm |

A tabela é para 24 V exatos. Essa tensão não é regulada e deve ficar perto de 23 V com os três canais ligados. Aí a corrente começa a cair um pouco antes.

Depois desse ponto a corrente cai, porque os 24 V já estão todos em uso. A placa **não** sobe os 24 V, não alonga os pulsos e não os repete mais vezes para compensar. Quando falta bastante corrente, o aviso SATUROU pode acender. Depois de alguns pulsos com aviso, mesmo que não sejam seguidos, o programa baixa o pedido para um pouco menos do maior pedido que tinha passado sem aviso. Ele não mede a corrente, então esse valor ainda pode ser maior do que a carga recebe. Se continuar ruim, ou se nenhum pedido tinha passado sem aviso, zera o canal.

### Quem segura a corrente se algo falhar

![Gráfico no tempo: com pedido de 20 mA, o transistor entra em curto, a corrente sobe para 68 mA e a trava corta 66 milionésimos de segundo depois](imagens/corrente-defeito.png)

No exemplo, o transistor Qx14 entra em curto no meio do pulso e deixa de dosar a corrente. O limitador alto segura a corrente perto de 68 mA, e a trava desliga a ponte. A carga aqui é quase um curto, de 1 ohm. É um caso em que o corte age rápido; nem sempre é assim, como mostra a tabela.

| Proteção | O que faz | Depende do programa? |
|---|---|---|
| Teto do pedido | não aceita mais de 50 mA | sim |
| Limite do próprio Qx14 | segura perto de 68 mA, mesmo com o comparador travado no máximo | não |
| Limitador alto | segura perto de 68 mA, com referência própria, mesmo com Qx14 em curto | não |
| Corte de corrente | trava a ilha se a corrente passa **bastante** do pedido: pela conta, acima de 27 mA para um pedido de 20, e de 62 mA para um pedido de 50. Quanto maior o pedido, mais demora. Com pedido alto ou carga de resistência maior, pode não agir, e aí só o limitador alto segura | não, mas compara com o pedido: se o programa pedir demais, não age |
| Cortes de fase longa e de repetição | travam a ilha se o pulso dura demais ou se repete demais | não |

### O que este controle não faz

- **A placa não manda a corrente medida para o celular nem para o PC.** O número em mA na tela é um pedido, não uma medida.
- **O aviso SATUROU deixa passar faltas, e em pedidos baixos até faltas grandes.** Na simulação, 20 mA em 900 ohm entregou 17,4 mA sem avisar, e 10 mA em 3000 ohm entregou só 6,4 mA sem avisar. Com 20 mA em 1000 ohm, entregou 16 mA e avisou. Com menos de 7 mA pedidos, o aviso apagado não prova nada; aceso em 5 pulsos, o programa zera o canal.
- **Os limitadores não provam o teto de 100 mA.** Há um defeito simulado, com um fio da saída em curto, que passa dele por um instante. Veja [o que falta provar](#o-que-falta-provar).

Os detalhes, com o nome de cada peça, estão nas [notas do circuito](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/circuito.md#ilha) e no [esquema](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/README.md).

## Caixa

| Fechada | Com as tampas transparentes |
|---|---|
| ![Caixa fechada, com o botão vermelho à esquerda](imagens/caixa-fechada.png) | ![Caixa com as tampas transparentes, mostrando a placa](imagens/caixa-aberta.png) |

O botão de parada fica à esquerda e é acionado com a palma. A caixa mede 179,1 x 144,8 mm, com 52,8 mm de altura na torre do botão e 28,4 mm na parte da placa, sem contar o botão, e sai da impressora 3D em três peças: base, tampa e torre. Foi desenhada, mas não impressa. Uma bateria de testes no modelo 3D conferiu a montagem: veja [o resumo](mecanica/caixa-t2/README.md#testes-de-montagem-no-modelo-3d).

Os arquivos para imprimir (STL e 3MF) e para editar (STEP e SolidCraft) estão em [mecanica/caixa-t2](mecanica/caixa-t2). O [botão de parada](mecanica/caixa-t2/README.md#botão-de-parada) é um Metaltex P20AKR-R-1B com o bloco de contato M20-1B/D. Cabos e insertos ainda têm medidas provisórias: leia antes [o que falta definir](mecanica/caixa-t2/README.md#a-definir-antes-de-imprimir-a-versão-final). Antes da caixa toda, imprima a [peça de teste](mecanica/caixa-t2/impressao/teste/LEIA-ME.md): quatro pedaços pequenos, cerca de 29 g, que mostram se as folgas passam na sua impressora.

![Corte da caixa](imagens/caixa-corte.png)

No corte, a placa fica apoiada em pinos de plástico, com 5 mm livres acima da peça mais alta.

## Ligação dentro da caixa

![Fios dentro da caixa, vista de cima](imagens/ligacao.png)

| Borne | O que liga | Cuidado |
|---|---|---|
| J1, fundo à esquerda | Fonte de 12 V: + em cima, − embaixo | Passa por fora da guia, longe da ilha 3 |
| J2, em frente ao botão | Dois fios no contato NF do botão | Não há lado certo. Fio solto equivale a parar |
| J104, J204 e J304 | Carga artificial dos canais 1, 2 e 3, fios A e B | Cada canal sai por um furo próprio |

Os blocos escuros são ancoragens: uma abraçadeira segura cada cabo, para o puxão não chegar ao borne. Os fios não foram testados no modelo 3D.

## O que ajuda a montar certo

São defesas, não garantia. A montagem só fica provada com a conferência e os ensaios na placa real.

| Erro possível | O que existe contra ele | O que depende de quem monta |
|---|---|---|
| Ligar no borne errado | Função de cada borne escrita na placa; canal com número e símbolo na tampa | Os cinco bornes são iguais: **nada impede a troca** |
| Inverter os 12 V | Diodo na entrada | Conferir + e − antes de ligar |
| Peça girada na montagem da JLCPCB | Giros conferidos no visualizador deles em 22/12/2026, menos o de U5 | Conferir o pino 1 de U5 na confirmação do pedido |
| Conversor de outra marca | Código exato na lista: C7468875 | Não aceitar troca: há um de mesmo nome com pinos invertidos |
| Parafuso de metal na barreira | Aviso na placa; a caixa usa pinos de plástico | Nunca trocar os pinos por parafusos |
| Canal ou botão com defeito | Teste de partida, que o programa exige antes de armar e que inclui apertar a parada | Fazer o teste com as saídas vazias. Ele não percebe tudo: veja [Dentro de cada ilha](#dentro-de-cada-ilha) |

## Processo de desenvolvimento

1. **Requisitos.** Três canais, placa de até 100 x 100 mm, Bluetooth, parada física que não depende do celular e limites também por circuito, não só pelo programa.
2. **Projeto anterior.** Placa com três ilhas e um processador em cada. O projeto ficou completo, mas custaria cerca de US$ 103 por placa.
3. **Estudo de topologias.** Seis opções comparadas em custo, isolação e falhas. A T2 saiu desse estudo.
4. **Simulação.** Ilha e controle simulados em uso normal e com peças em falha. Os defeitos achados mudaram o circuito: por exemplo, dois resistores de 100 ohm por canal entraram para conter a ponta de tensão ao abrir a carga no meio do pulso.
5. **Esquema e placa, no KiCad 10.** Quatro camadas, peças só na frente. Regras elétricas sem avisos e regras da placa sem problemas. As 300 redes conferem com uma lista de ligações escrita à parte.
6. **Programa do STM32.** Testado no computador com placa, celular e PC simulados: 64 de 64 grupos passam (30 do programa, 17 deles repetidos com o PC no comando e 17 do programa de bancada). Também rodou num STM32 emulado.
7. **Aplicativo Android.** Escrito e testado no emulador do Android, contra o programa da placa rodando no computador. Uma versão anterior, sem a barra de corrente e o modo por toque, também rodou num Redmi Note 14 5G. Nunca conversou por Bluetooth com a placa.
8. **Programa do PC.** Janela em Rust, para Windows, que mostra os dados e comanda a placa pelo cabo em J5, só na bancada. Testado contra o programa da placa rodando no computador. Nunca abriu uma porta serial nem falou com uma placa.
9. **Fabricação.** A primeira versão foi lida pelo site da JLCPCB em 19/12/2026, com 52 tipos de peça. Em 21/12/2026 entrou o cristal de 16 MHz do STM32, e a lista passou a 53 tipos. Em 22/12/2026 entraram pinos para medir, uma barra para a serial do PC e quatro resistores de valores que já estavam na lista. No mesmo dia, o site leu os arquivos novos: achou os 53 tipos, e no visualizador as peças estão no lugar e com o giro certo, menos U5, que ele não desenha.
10. **Placa T3.** Em 24/12/2026, uma segunda placa, com um leitor de músculo em cada canal, e depois o programa dela. [Só existe no computador](#placa-t3-com-leitura-do-músculo).
11. **Próximo passo.** Montar a T2, medir um canal com carga artificial e só depois os outros.

| Simulação da ilha | Resultado |
|---|---|
| Uso normal, 432 combinações de pedido, carga, tensão e temperatura | nenhum corte indevido; até 65,5 mA e 27,1 V |
| Falhas simples, 2257 casos com resultado | até 71,8 mA e cerca de 34 V |
| Abrir a carga no meio do pulso, 18 casos | até 33 V |

As 432 combinações e as falhas simples são de antes da última mudança do circuito. Depois dela, 144 casos de uso normal foram repetidos: nenhum corte indevido, até 65,6 mA e 27,1 V. As falhas simples não foram repetidas, e outros 83 casos não terminaram: continuam sem resposta.

| Frente | Verso |
|---|---|
| ![Frente da placa](imagens/frente.png) | ![Verso da placa, com o QR que leva a este projeto, o nome do projeto e o do autor](imagens/verso.png) |

## Arquivos de fabricação

Estes são os da T2. Os da T3 estão na [pasta dela](hardware/placa-t3/README.md).

| Pasta | Arquivo | Para quê |
|---|---|---|
| `jlcpcb` | `gerber.zip` | fabricar a placa |
| `jlcpcb` | `BOM.xlsx` | lista de peças que a JLCPCB monta |
| `jlcpcb` | `CPL.xlsx` | posição e giro de cada peça |
| `lcsc` | `BOM.xlsx` | peças compradas na LCSC e soldadas à mão |

### Placa, na JLCPCB

1. Envie `gerber.zip`: 4 camadas, 1,6 mm, 100 x 100 mm, cobre de 1 oz fora e 0,5 oz dentro. Há três rasgos e um recorte na borda, com corte fresado. Escolha vias cobertas (Plugged ou Tented), máscara verde ou outra cor escura e tinta branca. A cor é para o QR do verso poder ser lido: ele só leva a este projeto, e a placa não depende dele. Peça também a conferência do arquivo de produção (Confirm Production file) e, antes de aprovar, veja se as vias ficaram cobertas e as ilhas de solda, limpas.
2. Escolha a montagem só na frente (Top Side) e envie `BOM.xlsx` e `CPL.xlsx`.
3. O serviço Economic não monta o módulo Bluetooth U6. Nesse caso, siga sem ele e solde à mão. O serviço Standard monta, custa mais e acrescenta trilhos de 5 mm em dois lados.
4. Peça a confirmação de posicionamento (Confirm Parts Placement) e confira o pino 1 de U5: o visualizador do site não tem o desenho dele. Os outros giros foram vistos ali em 22/12/2026, com o `BOM.xlsx` e o `CPL.xlsx` da pasta `jlcpcb`, e bateram com o projeto. Depois disso só mudou a tinta do verso, em `gerber.zip`. Se você mudar algum arquivo, confira tudo de novo.

Não troque estas peças por parecidas, porque os pinos 1 e 2 podem vir invertidos:

- CJ431 (C3113): o CD431 tem outra ordem de pinos.
- Conversor YLPTEC H0524S-2WR2 (C7468875): não use o H0524S-2W da marca rlt (C20598679). Os pinos 1 e 2 são invertidos, e ele só aceita 1 uF na saída.

### Peças soldadas à mão, na LCSC

As quantidades de `lcsc/BOM.xlsx` são para **2 placas montadas**, já nas quantidades que a LCSC vende. A coluna "Por placa" serve para outras quantidades. O módulo Bluetooth tem 1 de reserva. Em 22/12/2026 a LCSC tinha todas as peças em estoque, mas só 26 conversores. O pedido mínimo é de 50 pinos soltos, 20 barras de 4 pinos, 20 barras de 5 pinos e 5 bornes.

- Bornes: entrada do fio para fora da placa.
- Conversores: pino 1 na ilha quadrada. **Solde por último**, um de cada vez, na etapa 4 da [primeira energização](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/primeira-energizacao.md).
- Módulo U6: antena para fora, sobre o recorte da borda.
- Pinos soltos (J6 a J11 e, em cada ilha, 24V, 8V e GND ILHA) e barra J5 do PC: só servem para medir e para o computador. A placa funciona sem eles. O que é cada um está em [circuito.md](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/circuito.md#pinos-para-a-ponta-de-prova).

Faltam nessa lista, por placa, porque não têm código da LCSC no projeto:

- 1 [fonte de 12 V](#fonte-de-12-v) Mean Well GSM25B12-P1J, ligada em J1, com cabo de tomada e adaptador para fios.
- 1 [botão de parada](mecanica/caixa-t2/README.md#botão-de-parada) Metaltex P20AKR-R-1B, com o bloco de contato trocado pelo M20-1B/D, ligado em J2. Sem ele, as ilhas não ligam.
- 4 pinos de plástico de 3 mm para os furos H1 a H4. **Nunca use metal**: os furos ficam nas faixas de isolação.
- 4 pés de silicone adesivos, com até 6 mm de diâmetro e 5 mm ou mais de altura, nos círculos PE do verso.

Preços e estoques mudam: confira antes de comprar.

## Fonte de 12 V

Mean Well **GSM25B12-P1J**, escolhida pelo [catálogo](https://www.meanwell.com/Upload/PDF/GSM25B/GSM25B-SPEC.PDF). Ainda não foi testada com a placa.

- **Saída:** 12 V ± 3 % (11,64 a 12,36 V) e 2,08 A. A placa pede até cerca de 0,9 A (calculado).
- **Isolação, pelo catálogo:** Classe II, sem pino de terra, 2 × MOPP e corrente de toque abaixo de 50 µA. Isso vale para a fonte e **não torna o aparelho um equipamento médico**.
- **Cabo de tomada:** a entrada é IEC 320-C8, o "oitinho". O cabo é vendido à parte e precisa ter plugue brasileiro.
- **Ligação em J1:** a saída é um plugue de 5,5 × 2,1 mm. Use um adaptador fêmea com dois fios. Antes de ligar na placa, confira com o multímetro qual fio é o + e se a tensão está entre 11,6 e 12,4 V.
- **Risco que continua:** com defeito, a fonte pode passar de 12 V e só se desligar entre 12,6 e 17,2 V. A proteção D2 é de 15 V e pode esquentar nesse caso. O conversor de 5 V aceita até 28 V.
- **Não use no lugar dela:** fonte comum de 12 V, sem isolação médica declarada, nem um pack de lítio de 4 células ligado direto, que chega a 16,8 V.

A primeira energização não usa esta fonte: usa uma fonte de bancada com limite de corrente.

## Programas, protocolo e placa

| Pasta | O que é |
|---|---|
| [firmware/t2](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/firmware/t2) | programa do STM32F030C8T6, em C, com placa simulada, defeitos provocados e emulador do processador |
| [app-android](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/app-android) | aplicativo em Kotlin para Android 12 ou mais novo |
| [app-pc](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/app-pc) | programa do PC, em Rust, para Windows: mostra os dados e comanda a placa pelo cabo, só na bancada |
| [programas](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/programas) | 15 programas copiados de estudos publicados, cada um com um desenho da posição dos eletrodos. O aplicativo e o PC leem os números daqui |
| [protocolo](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/protocolo) | mensagens entre a placa e quem comanda, o aplicativo ou o PC, versão 1 |
| [hardware/placa-t2](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/hardware/placa-t2) | esquema e layout em KiCad 10, notas do circuito, primeira energização e testes de bancada |
| [hardware/placa-t3](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/hardware/placa-t3) | a T3, a placa com leitor de músculo: esquema e layout em KiCad 10, notas do circuito e arquivos para fabricá-la. Para ligar e testar, os guias são os da T2: leia antes a [tabela de diferenças](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) |
| [firmware/t3](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/firmware/t3) | programa da T3: o da T2 mais a leitura do músculo |

O celular e a placa conversam por Bluetooth com mensagens assinadas por uma chave própria de cada aparelho. O PC usa o cabo em J5, com a mesma chave e as mesmas travas. Só um comanda por vez, mas a ordem de parar vale sempre pelo cabo, mesmo sem chave. Sem ouvir por 1,5 s quem está no comando, a placa para. Nada volta sozinho depois de parada, falha ou queda. As mensagens mudaram em 23/12/2026: placa, aplicativo e programa do PC precisam ser todos desta data ou mais novos.

No aplicativo e no PC, cada canal tem uma barra deslizante de corrente, de 0 a 50 mA. Para cima, a corrente vai atrás aos poucos, no máximo 5 mA por segundo e só durante a contração. Para baixo, muda na hora. As contrações podem se repetir sozinhas ou vir uma a cada toque da pessoa.

Os programas são registros de estudos publicados, **não recomendações de tratamento**. Eles foram conferidos duas vezes por inteligência artificial e ainda por nenhuma pessoa. [Veja a lista com os desenhos](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/programas/LISTA.md). Alguns comentários do código citam a pasta `docs`, que não está publicada.

## Placa T3, com leitura do músculo

A T3 é a T2 com um leitor do sinal do músculo em cada canal. Ela lê pelos mesmos dois eletrodos do choque, mais um fio de referência, o R. Um toque abre alguns segundos de escuta; se vier uma força, a placa começa **uma** contração do programa. O esforço nunca muda a corrente.

![Placa T3 em 3D](hardware/placa-t3/imagens/3d.png)

> **Só existe no computador.** Nada foi fabricado nem medido, e o leitor nunca viu o sinal de um músculo de verdade. Ela está também menos conferida que a T2: os arquivos de montagem ainda não foram vistos no site da JLCPCB. **Não ligue em pessoas, nem só para ler o músculo:** prender os fios em alguém já é ligar a placa numa pessoa.

| | T2 | T3 |
|---|---|---|
| Tamanho | 100 x 100 mm | 100 x 108 mm |
| Borne de cada canal | 2 vias: A e B | 3 vias: A, B e R |
| Peças por placa | 623 | 773 |
| Caixa | [desenhada, ainda não impressa e com medidas a definir](mecanica/caixa-t2/README.md) | ainda não tem, e a da T2 não serve |
| Primeira energização | [guia próprio](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t2/primeira-energizacao.md) | o guia da T2, com uma [tabela de diferenças](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) |

Comece pela T2. Para a T3, leia nesta ordem: a [página da placa](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t3/README.md), o [circuito](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t3/circuito.md) e o [programa](https://github.com/SidineiSantosSousa/open-fes-3ch/tree/main/firmware/t3). O aplicativo, o programa do PC e o protocolo são os mesmos para as duas placas.

## O que falta provar

- **O teto estrito ainda está em aberto.** Com um fio da saída em curto com o terra ou a alimentação da ilha, a simulação ainda mostra uma ponta muito curta de até 106 mA, acima do teto de 100 mA. O valor depende do cabo e da placa.
- **Uma falha só também pode passar de 40 V.** Se o resistor R186 ou R187, ou o equivalente dos canais 2 e 3, abrir, desligar a carga no meio do pulso gera uma ponta de 116 V na simulação, e nenhum teste da placa avisa. Mesmo com a placa boa, o teto de 40 V ao abrir a carga ainda precisa ser medido.
- Duas falhas ao mesmo tempo também podem passar de 40 V: um caso simulado deu 42 V.
- Isolação, aquecimento com a caixa fechada e corrente real: nada foi ensaiado.
- A fonte e o botão de parada foram escolhidos pelo catálogo. Nenhum dos dois foi testado com a placa.
- Uso em pessoas é outra etapa, com avaliação de engenharia, clínica e regulatória.
- **Tudo isto vale também para a T3, e nela há mais.** Se o fio R encostar no terra da ilha, a corrente deixa de obedecer ao pedido: na simulação, até 68 mA, com pontas de até 221 mA, por até 0,14 us. Com uma peça do leitor estragada, a tensão entre R e um eletrodo pode passar de 40 V. A lista está em [circuito.md](https://github.com/SidineiSantosSousa/open-fes-3ch/blob/main/hardware/placa-t3/circuito.md#falta-provar).
- O programa que vem de fábrica no PB-03F e a homologação dele na Anatel não foram confirmados.

## Cuidados na bancada

- **Carga de teste:** todo capacitor precisa de 220 ohm ou mais em série.
- **Uma carga separada para cada canal,** nunca um fio comum entre duas saídas. Os tetos são de cada canal, e o circuito não impede que dois pulsem juntos: quem evita isso é só o programa.
- **Não ligue nem desligue a carga com pulso ativo.** Ao ligar, a simulação chega a 72 mA mesmo com pedido baixo.
- **Osciloscópio:** meça uma ilha por vez, com ponta diferencial ou osciloscópio a bateria. Nunca ligue as garras de terra em duas ilhas, nem numa ilha e no controle: num osciloscópio comum elas são ligadas entre si e à tomada. Na ilha, a garra vai só no GND da ilha, nunca num fio da saída. Antes disso, tire os cabos de J3 e J5: eles ligam o controle ao computador, e um osciloscópio USB no mesmo computador juntaria os dois terras. Para medir com o PC no comando, com o cabo em J5: só ponta diferencial, ou osciloscópio a bateria sem nenhum cabo USB.
- **Computador:** o gravador (J3) e o adaptador serial (J5) ligam o terra do controle ao computador. Use só na bancada, com adaptador de 3,3 V, e tire o cabo depois. A porta J5 mostra dados e recebe ordens de um PC, com as mesmas travas do celular; o botão de parada continua obrigatório.
- **Parada:** um toque curto, de menos de 100 ms, pode religar as ilhas sozinho. Quem evita isso é o programa.
- **Sobrecarga parcial:** um defeito que puxe de 1,1 a 1,4 A dos 5 V das ilhas aquece R33 e R34 sem prazo. Só o programa desliga.
- **Tensão dos conversores:** com os três canais em pulso, meça TP3. Abaixo de 4,5 V, não siga.

## Licença

[MIT](LICENSE). Ela vale para os textos, as imagens, as placas, a caixa, os arquivos de fabricação, o firmware, o aplicativo e o programa do PC. Você pode usar, mudar e vender, desde que mantenha o aviso de autoria e o texto da licença. Não há garantia de nenhum tipo.

A licença não muda o aviso do começo: a placa é só para bancada, não foi ensaiada e não tem certificação.

Estas partes são de terceiros e seguem a licença delas:

| Parte | Licença |
|---|---|
| Símbolos e encapsulamentos que vêm do KiCad ou partem dele, em [hardware/placa-t2](hardware/placa-t2) e [hardware/placa-t3](hardware/placa-t3) | [CC BY-SA 4.0, com a exceção do KiCad para projetos](https://www.kicad.org/libraries/license/) |
| Gradle Wrapper: `gradlew`, `gradlew.bat` e `gradle-wrapper.jar`, em [app-android](app-android) | [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0) |

As bibliotecas que o aplicativo e o programa do PC baixam ao compilar não estão aqui e têm as próprias licenças. O aplicativo e o programa já compilados levam essas bibliotecas dentro: quem passar um deles adiante precisa mandar junto os avisos e os textos das licenças delas.
