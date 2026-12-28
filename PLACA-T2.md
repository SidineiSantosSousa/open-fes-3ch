# Placa FES T2: estimulador elétrico de 3 canais isolados

> **Somente bancada, com carga artificial (resistores, no lugar de uma pessoa). Não ligar em pessoas.**
>
> A T2 ainda não foi fabricada nem medida: todos os números abaixo são de desenho, cálculo ou simulação. Não é um produto médico e não tem certificação.
>
> O processador da placa, o STM32, vem sem programa. O [firmware](firmware/t2), o [aplicativo](app-android) e o [programa do PC](app-pc) estão aqui, mas nunca foram usados com uma placa de verdade.
>
> Antes de energizar, leia as [notas do circuito](hardware/placa-t2/circuito.md) e os [testes de bancada](hardware/placa-t2/regras-do-programa.md). **Só energize seguindo a [primeira energização](hardware/placa-t2/primeira-energizacao.md), etapa por etapa.** Esse roteiro nunca foi executado, e os testes ainda têm valores em aberto.

![Placa T2 em 3D](imagens/3d.png)

Imagem gerada no computador. O modelo 3D dos bornes azuis é do [SnapMagic](https://www.snapeda.com/). Os três conversores pretos, o módulo Bluetooth e o botão PAREAR são blocos simplificados.

A T2 é a versão anterior à [T3](README.md) e não lê o músculo. **É a primeira a montar:** é mais simples, foi mais conferida e tem um guia próprio de primeira energização.

O que vale para as duas placas está na página principal: [controle de corrente](README.md#controle-de-corrente), [fonte de 12 V](README.md#fonte-de-12-v), [programas e protocolo](README.md#programas-protocolo-e-placas), [o que falta provar](README.md#o-que-falta-provar), [cuidados na bancada](README.md#cuidados-na-bancada) e [licença](README.md#licença).

- [Topologia](#topologia)
- [Números da corrente na T2](#números-da-corrente-na-t2)
- [Caixa](#caixa)
- [Ligação dentro da caixa](#ligação-dentro-da-caixa)
- [O que ajuda a montar certo](#o-que-ajuda-a-montar-certo)
- [Processo de desenvolvimento](#processo-de-desenvolvimento)
- [Arquivos de fabricação](#arquivos-de-fabricação)

## Topologia

Uma parte de controle manda em três ilhas. Cada ilha é um estimulador com energia e limites próprios. Nenhum fio de cobre liga uma ilha à outra nem ao controle.

![Diagrama: a fonte e o controle à esquerda, três ilhas isoladas à direita](imagens/topologia.png)

Linha escura cheia é energia; azul, mensagens e ordens por fio ou rádio. O amarelo é a barreira: só passam o conversor isolado e seis sinais por luz em cada canal, as linhas tracejadas. As escuras levam três ordens a cada ilha, e as verdes trazem três avisos.

A [energia](README.md#energia), a forma do pulso, os limitadores e os cinco cortes são iguais nas duas placas: veja [Dentro de cada ilha](README.md#dentro-de-cada-ilha).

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

## Números da corrente na T2

O circuito que dosa e corta a corrente é o mesmo nas duas placas, peça por peça. Como ele funciona, a conta do pedido e as proteções estão em [Controle de corrente](README.md#controle-de-corrente). Os detalhes, com o nome de cada peça, estão nas [notas do circuito](hardware/placa-t2/circuito.md#ilha) e no [esquema da T2](hardware/placa-t2/README.md). Na simulação, a T2 e a T3 dão números quase iguais:

| Pedido e carga | T2 | T3 |
|---|---|---|
| 1 mA em 100 ohm | 2,5 mA | quase 3 mA |
| 5 mA em 100 ohm | 6,1 mA | cerca de 6,5 mA |
| 50 mA em 100 ohm | 48,7 mA | 48,7 mA |
| 20 mA em 900 ohm, sem aviso | 17,4 mA | 17,3 mA |
| 10 mA em 3000 ohm, sem aviso | 6,4 mA | 6,3 mA |
| 20 mA em 1000 ohm, com aviso | 16 mA | 16 mA |
| 20 mA em 1 ohm, com Qx14 em curto | 68 mA, cortados em 66 µs | 67 mA, cortados em 66 µs |

Os números são de cálculo e simulação, com peças de valor exato. **Nada foi medido.**

![Gráfico da corrente contra a resistência da carga na T2, para pedidos de 10, 20, 30 e 50 mA: cada curva é plana e depois cai](imagens/corrente-carga.png)

A corrente se mantém até as mesmas cargas da T3: cerca de 1800 ohm com 10 mA, 750 ohm com 20 mA, 400 ohm com 30 mA e 120 ohm com 50 mA.

![Gráfico no tempo, na T2: com pedido de 20 mA, o transistor entra em curto, a corrente sobe para 68 mA e a trava corta 66 milionésimos de segundo depois](imagens/corrente-defeito.png)

## Caixa

| Fechada | Com as tampas transparentes |
|---|---|
| ![Caixa fechada, com o botão vermelho à esquerda](imagens/caixa-fechada.png) | ![Caixa com as tampas transparentes, mostrando a placa](imagens/caixa-aberta.png) |

O botão de parada fica à esquerda e é acionado com a palma. A caixa mede 179,1 x 144,8 mm, com 52,8 mm de altura na torre do botão e 28,4 mm na parte da placa, sem contar o botão, e sai da impressora 3D em três peças: base, tampa e torre. Foi desenhada, mas não impressa. De 97 testes de montagem no modelo 3D, 66 passaram, 24 pedem atenção, 6 falharam e 1 não dá para medir no modelo: veja [o resumo](mecanica/caixa-t2/README.md#testes-de-montagem-no-modelo-3d).

Os arquivos para imprimir (STL e 3MF) e para editar (STEP e SolidCraft) estão em [mecanica/caixa-t2](mecanica/caixa-t2). O [botão de parada](mecanica/caixa-t2/README.md#botão-de-parada) é um Metaltex P20AKR-R-1B com o bloco de contato M20-1B/D. Cabos e insertos ainda têm medidas provisórias: leia antes [o que falta definir](mecanica/caixa-t2/README.md#a-definir-antes-de-imprimir-a-versão-final). Antes da caixa toda, imprima a [peça de teste](mecanica/caixa-t2/impressao/teste/LEIA-ME.md): quatro pedaços pequenos, cerca de 29 g, que mostram se as folgas passam na sua impressora.

![Corte da caixa](imagens/caixa-corte.png)

No corte, a placa fica apoiada em pinos de plástico, com 5 mm livres acima da peça mais alta.

## Ligação dentro da caixa

O desenho mostra a ligação completa. **Na primeira vez não é assim:** siga a [primeira energização](hardware/placa-t2/primeira-energizacao.md), com a placa fora da caixa e uma fonte de bancada com limite de corrente. As saídas ficam vazias até a etapa 8 e, nela, a carga entra num canal por vez. E, toda vez que ligar a placa, faça antes o teste de partida com as saídas vazias. A carga entra depois, como no passo 4 da etapa 8 do guia. Esse passo mede TP3, que não se alcança com a caixa fechada: abra a tampa da placa antes de ligar os 12 V.

![Fios dentro da caixa, vista de cima](imagens/ligacao.png)

| Borne | O que liga | Cuidado |
|---|---|---|
| J1, fundo à esquerda | Fonte de 12 V: + em cima, − embaixo | J2, logo abaixo, tem um borne igual, e 12 V nele podem estragar os conversores: guie-se pelo + e pelo − escritos ao lado de J1. O fio passa por fora da parede em L (a guia), longe da ilha 3 |
| J2, em frente ao botão | Dois fios no contato NF do botão: o que conduz com o botão sem apertar e abre quando ele é apertado | Não há lado certo. Fio solto equivale a parar |
| J104, J204 e J304 | Carga artificial dos canais 1, 2 e 3, fios A e B | Cada canal sai por um furo próprio |

Os blocos escuros são ancoragens: uma abraçadeira segura cada cabo, para o puxão não chegar ao borne. Os fios não foram testados no modelo 3D.

## O que ajuda a montar certo

São defesas, não garantia. A montagem só fica provada com a conferência e os ensaios na placa real.

| Erro possível | O que existe contra ele | O que depende de quem monta |
|---|---|---|
| Ligar no borne errado | Função de cada borne escrita na placa; canal com número e símbolo na tampa | Os cinco bornes são iguais: **nada impede a troca** |
| Inverter os 12 V | Diodo na entrada | Conferir + e − antes de ligar |
| Peça girada na montagem da JLCPCB, a fábrica que faz a placa e solda as peças | Giros conferidos no visualizador deles em 22/12/2026, menos o de U5 | Conferir o pino 1 de U5 na confirmação do pedido |
| Conversor de outra marca | Código exato na lista: C7468875 | Não aceitar troca: há um de mesmo nome com pinos invertidos |
| Parafuso de metal na barreira | Aviso na placa; a caixa usa pinos de plástico | Nunca trocar os pinos por parafusos |
| Solda entre A ou B e o terra da ilha | Quase nada: a corrente sai sem controle, o teste de partida pode não achar, a trava nem sempre corta e, com até 4 mA pedidos, o aviso SATUROU não acende | Com a placa desligada, medir em cada canal A e depois B contra o pino GND ILHA do mesmo canal: mais de 100 k. **Com menos, não ligar.** Contra a ilha de outro canal a medida não serve: dá aberto mesmo com a solda. A etapa 1 do guia ainda não pede essa medida: faça junto com as outras |
| Canal ou botão com defeito | Teste de partida, que o programa exige antes de armar e que inclui apertar a parada | Fazer o teste com as saídas vazias. Ele não percebe tudo: veja [Dentro de cada ilha](README.md#dentro-de-cada-ilha) |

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
10. **Placa T3.** Em 24/12/2026 nasceu a versão seguinte, com um leitor de músculo em cada canal. Ela está na [página principal](README.md). A T2 ficou como estava.
11. **Próximo passo.** Montar a T2, medir um canal com carga artificial e só depois os outros.

| Simulação da ilha | Resultado |
|---|---|
| Uso normal, 432 combinações de pedido, carga, tensão e temperatura | nenhum corte indevido; até 65,5 mA e 27,1 V |
| Uso normal com o circuito de hoje, 216 pulsos | nenhum corte indevido; até 59,7 mA e 26,1 V |
| Falhas simples com o circuito de hoje, 4.208 casos | até 68 mA e 32,1 V. No pior instante achado, com a ilha em 29,9 V, 37,2 V |
| Abrir a carga no meio do pulso, 18 casos | até 33 V |

As 432 combinações são de antes da mudança de três peças por canal (Cx19, Rx86 e Rx87). Depois dela, 144 casos de uso normal foram repetidos: nenhum corte indevido, até 65,6 mA e 27,1 V. Em 21/12/2026 ainda mudaram dois resistores por canal, e C17, do controle, deixou de ser montado. Os 216 pulsos e as falhas simples já são com o circuito de hoje, nas mesmas contas da T3. A lista antiga, de 2.257 casos, dava até 71,8 mA e cerca de 34 V, mas a simulação dela tinha um erro no modelo de uma peça, o CJ431. Os 18 casos de abrir a carga usaram essa mesma simulação e ainda não foram refeitos.

| Frente | Verso |
|---|---|
| ![Frente da placa T2](imagens/frente.png) | ![Verso da placa T2, com o QR que leva a este projeto, o nome do projeto e o do autor](imagens/verso.png) |

## Arquivos de fabricação

Estes são os da T2, nas pastas `jlcpcb` e `lcsc` da raiz. Os da T3 estão em [hardware/placa-t3/fabricacao](hardware/placa-t3/fabricacao).

| Pasta | Arquivo | Para quê |
|---|---|---|
| `jlcpcb` | `gerber.zip` | fabricar a placa |
| `jlcpcb` | `BOM.xlsx` | lista de peças que a JLCPCB monta |
| `jlcpcb` | `CPL.xlsx` | posição e giro de cada peça |
| `lcsc` | `BOM.xlsx` | peças compradas na LCSC, a loja de peças, e soldadas à mão |

### Placa, na JLCPCB

1. Envie `gerber.zip`: 4 camadas, 1,6 mm, 100 x 100 mm, cobre de 1 oz fora e 0,5 oz dentro. Há três rasgos e um recorte na borda, com corte fresado. Escolha vias cobertas (Plugged ou Tented), máscara verde ou outra cor escura e tinta branca. A cor é para o QR do verso poder ser lido: ele só leva a este projeto, e a placa não depende dele. Peça também a conferência do arquivo de produção (Confirm Production file) e, antes de aprovar, veja se as vias ficaram cobertas e as ilhas de solda, limpas.
2. Escolha a montagem só na frente (Top Side) e envie `BOM.xlsx` e `CPL.xlsx`.
3. O serviço Economic não monta o módulo Bluetooth U6. Nesse caso, siga sem ele e solde à mão. O serviço Standard monta, custa mais e acrescenta trilhos de 5 mm em dois lados.
4. Peça a confirmação de posicionamento (Confirm Parts Placement), marque "Do not confirm automatically" e responda em até 72 horas: depois disso o site pode aprovar sozinho. Confira o pino 1 de U5: o visualizador do site não tem o desenho dele. Os outros giros foram vistos ali em 22/12/2026, com o `BOM.xlsx` e o `CPL.xlsx` da pasta `jlcpcb`, e bateram com o projeto. Depois disso só mudou a tinta do verso, em `gerber.zip`. Se você mudar algum arquivo, confira tudo de novo.

Não troque estas peças por parecidas, porque os pinos 1 e 2 podem vir invertidos:

- CJ431 (C3113): o CD431 tem outra ordem de pinos.
- Conversor YLPTEC H0524S-2WR2 (C7468875): não use o H0524S-2W da marca rlt (C20598679). Os pinos 1 e 2 são invertidos, e ele só aceita 1 uF na saída.

### Peças soldadas à mão, na LCSC

As quantidades de `lcsc/BOM.xlsx` são para **2 placas montadas**, já nas quantidades que a LCSC vende. A coluna "Por placa" serve para outras quantidades. O módulo Bluetooth tem 1 de reserva. Em 22/12/2026 a LCSC tinha todas as peças em estoque, mas só 26 conversores. O pedido mínimo é de 50 pinos soltos, 20 barras de 4 pinos, 20 barras de 5 pinos e 5 bornes.

- Bornes: entrada do fio para fora da placa.
- Conversores: pino 1 no contato quadrado (a ilha de solda quadrada). **Solde por último**, um de cada vez, na etapa 4 da [primeira energização](hardware/placa-t2/primeira-energizacao.md).
- Módulo U6: antena para fora, sobre o recorte da borda. Se for soldado à mão, solde depois da etapa 2 da primeira energização e repita essa etapa.
- Barra J3, para gravar o programa: solde antes da etapa 1.
- Pinos soltos (J6 a J11 e, em cada ilha, 24V, 8V e GND ILHA) e barra J5 do PC: a placa funciona sem eles, mas a primeira energização precisa dos pinos de medir. Solde-os antes da etapa 1. O que é cada um está em [circuito.md](hardware/placa-t2/circuito.md#pinos-para-a-ponta-de-prova).

Faltam nessa lista, por placa, porque não têm código da LCSC no projeto:

- 1 [fonte de 12 V](README.md#fonte-de-12-v) Mean Well GSM25B12-P1J, ligada em J1, com cabo de tomada e adaptador para fios.
- 1 [botão de parada](mecanica/caixa-t2/README.md#botão-de-parada) Metaltex P20AKR-R-1B, com o bloco de contato trocado pelo M20-1B/D, ligado em J2. Sem ele, as ilhas não ligam.
- 4 pinos de plástico de 3 mm para os furos H1 a H4. **Nunca use metal**: os furos ficam nas faixas de isolação.
- 4 pés de silicone adesivos, com até 6 mm de diâmetro e 5 mm ou mais de altura, nos círculos PE do verso.

Esses pinos e pés são para a placa fora da caixa, como na primeira energização. **Tire os dois antes de pôr a placa na caixa:** ela tem pinos e apoios próprios nos mesmos lugares.

Para a primeira energização é preciso mais: uma fonte de bancada com limite de corrente, que ali fica no lugar da Mean Well, instrumentos, resistores de teste e um conector de 2 vias separadas, que não junta os fios. A lista está em [Material](hardware/placa-t2/primeira-energizacao.md#material).

Preços e estoques mudam: confira antes de comprar.
