# Placa T3: a T2 com leitura do sinal do músculo

> **Só para bancada, com carga artificial. Não ligar em pessoas.**

A T3 é a T2 com um leitor de sinal do músculo dentro de cada canal. O controle, a fonte, a ponte de saída, os cortes, a trava e a isolação entre canais são os mesmos: leia primeiro o [circuito da T2](../placa-t2/circuito.md). Aqui está só o que é novo.
**x é o número do canal:** RMx05 é RM105, RM205 ou RM305. Os números são de cálculo ou simulação; **nada foi medido**. Onde está escrito "revisor", é uma inteligência artificial que não participou do desenho. Nenhuma pessoa conferiu ainda.

## O borne de saída

Passou de duas para três vias. Olhando de frente a entrada dos fios, da esquerda para a direita, nos três canais:

| Via | Escrito | Para que serve |
|---|---|---|
| 1 | A | eletrodo do choque e da leitura |
| 2 | B | eletrodo do choque e da leitura |
| 3 | R | referência da leitura: um fio a mais por canal |

A leitura usa **os mesmos dois eletrodos do choque**. Só o fio R é novo.

Regras do fio R na bancada:

- **Nunca ligar o R de um canal no R de outro.** Isso junta as duas ilhas e anula a isolação.
- Com o canal ligado, R fica sempre preso: junto de B ou, com dois resistores em série no lugar da carga, na emenda entre eles. Não deixar solto.
- R não é terra. Não prender nele a garra de terra de nenhum instrumento.
- TPx10 se mede contra TPx09 do mesmo canal, que é o terra da ilha. Parado, dá perto de 2,5 V.

## O que mudou no circuito da T2

- **50 peças novas por canal**, todas com M no nome: um amplificador quádruplo (UMx01, OPA4991IPWR), três transistores (QMx01 a QMx03), quatro diodos (DMx01 a DMx04), 27 resistores e 15 capacitores.
- **Rx57**, em série com a luz do opto de SATUROU, passou de 4,7 para 2,2 kohm. **Rx81**, no lado do controle, passou de 10 para 2,2 kohm. Com isso o mesmo opto passa também o sinal do músculo.
- **O amplificador tem alimentação própria, de 8,2 V**: RMx21 e o zener DMx04, direto dos 24 V da ilha. Um curto dentro dele não derruba os 8 V que alimentam os cortes e os avisos.
- **RMx22 e RMx27** separam a porta de QMx02 do sinal OFF_G, que comanda os cortes de fase longa e de repetição. Com QMx02 em curto, os dois cortes agem no mesmo tempo de uma placa boa (simulado).
- **TPx10** é um ponto de medição novo: o sinal já ampliado.
- Nenhum opto a mais: a barreira de 8 mm tem as mesmas seis passagens por canal, mais o conversor.

## Como lê

1. **Entrada.** De cada lado, 44 kohm em série (RMx01 e RMx02 no A, RMx03 e RMx04 no B) e 100 pF. Durante o choque são esses resistores que protegem o amplificador: com 40 V no eletrodo, entra menos de 1 mA.
2. **Primeiro ganho, 103 vezes.** Duas partes de UMx01 amplificam a diferença entre A e B. CMx03, em série com RMx08, não deixa a tensão parada do eletrodo ser ampliada. CMx11 e CMx12 deixam essas duas partes firmes.
3. **Segundo ganho, 10 vezes.** A terceira parte tira o que é comum aos dois lados e filtra.
4. **Referência.** A quarta parte junta o que é comum a A e B, inverte e devolve por R, com 102 kohm e um capacitor de 100 nF em série. Isso puxa o corpo para a mesma tensão da ilha e derruba o ruído da rede elétrica. RMx24 e CMx13 não deixam a carga que sobra nos eletrodos travar essa parte.
5. **Saída.** QMx01 transforma o sinal em corrente na luz do opto de SATUROU. No STM32, o sinal chega nos pinos PA3, PA4 e PA5, que também são entradas analógicas (ADC_IN3, 4 e 5).
6. **Grampo do fio R.** Se R ficar solto, DMx01, DMx02 e o zener DMx03 fazem R acompanhar A ou B, com 10 kohm em cada lado (RMx25 e RMx26). CMx14 e CMx15, de 1 nF, deixam o grampo rápido: sem eles, a capacidade do próprio cabo segurava R para trás. Com R ligado na carga e cabo curto, o grampo fica parado. Com cabo de 500 pF ele conduz por um instante no começo de cada fase, para carregar o cabo: até 20 mA no borne R, com eletrodo R de 2 kohm (simulado, ilha em 29,9 V). A corrente que passa pelo próprio eletrodo está em [O choque continua igual?](#o-choque-continua-igual)

## Quando lê e quando não lê

O leitor fala quando **LIGA está apagado, POL está aceso e a ilha não está travada**. Quem faz isso são QMx02 e QMx03, sem depender do programa, desde que essas duas peças estejam boas. Ao ligar a placa, o sinal já passa antes de a ilha ser liberada: a leitura só vale com SAUDE aceso.

| LIGA | POL | O que SATUROU mostra |
|---|---|---|
| aceso | qualquer | o aviso de sempre: corrente pedida alcançada ou não |
| apagado | apagado | apagado, como na T2 |
| apagado | aceso | o sinal do músculo, em volta da tensão de repouso |
| ilha travada | qualquer | apagado, sem leitura |

O leitor fala também logo antes de cada pulso e no intervalo entre as duas fases. O programa da T2 não se confunde, porque só usa SATUROU no fim da fase, com LIGA aceso, ou com POL apagado. Um revisor rodou esse programa num STM32 simulado, ligado a um modelo da T3, e não achou leitura errada: ele roda na T3 sem mudança, só que sem usar a leitura. O modelo só tinha SATUROU aceso ou apagado e era de uma versão anterior do circuito. Falta provar com SATUROU no meio do caminho entre aceso e apagado, e em fase curta.

## Números

Quase todos os números simulados deste guia foram refeitos e conferidos por um programa, que não está publicado.

| O quê | Valor | Origem |
|---|---|---|
| Ganho até TPx10 | 930 vezes, de 22,5 a 384 Hz com os valores da etiqueta. Contando a perda dos capacitores com sinal pequeno, a faixa começa perto de 30 Hz | simulado; os 30 Hz, por um revisor |
| Ganho até o STM32 | 280 vezes em 100 Hz com opto de 200% (na folha, sai dele o dobro da corrente que acende a luz). De 260 a 1.290 conforme a peça, a 25 °C; a 70 °C, a partir de cerca de 185 | simulado e calculado, com as curvas das folhas do opto |
| Tensão de repouso no STM32 | 2,9 V com opto de 200%. De 1,2 a 2,95 V conforme a peça, a 25 °C; até 3,05 V a 70 °C | simulado e calculado |
| Ruído próprio, visto na entrada | 1,0 a 1,15 uV | simulado, com o ruído da folha do OPA4991 |
| Maior sinal entre A e B que passa sem cortar | em TPx10, cerca de 2 mV de pico. No STM32, o mesmo com opto de 200%; com o opto mais forte da classe, menos de 1 mV | simulado em TPx10, calculado no STM32 |
| Deformação do sinal no STM32 | 9% com 1 mV de pico e 18% com 2 mV; menos de 1% até 0,1 mV | simulado, opto de 200% |
| Volta a ler depois do último choque | abaixo de 100 uV em 70 a 100 ms, de 10 uV em 110 a 130 ms e de 5 uV em 210 a 260 ms | simulado sem a rede elétrica: 12 pares pedidos em 20 mA, a 35 e a 20 Hz com eletrodos de 0,5 uF e a 35 Hz com eletrodos de 5 uF. Passaram de 14 a 19 mA, em média |
| POL aceso só depois do choque | abaixo de 5 uV em 62 a 109 ms, contados de POL | simulado, POL aceso 200 ms depois |
| Malha da referência | margem de 76 graus; 49 graus com 1 nF entre a ilha e o corpo. Quanto maior, mais longe de oscilar; o costume é pedir 45 ou mais | simulado |

**O opto muda muito de peça para peça.** Por isso o programa mede a tensão de repouso de cada canal e usa esse valor na conta do sinal. Só foi conferido na simulação.

### A sobra da rede elétrica

Com 127 V e 60 Hz e um modelo simples do corpo, a sobra na entrada depende da **diferença entre os dois eletrodos** (simulado):

| Eletrodos A e B | Sobra de 60 Hz (valor eficaz) |
|---|---|
| iguais | 1 a 3 uV |
| 2 k e 1 k | 10 a 13 uV |
| 10 k e 5 k | cerca de 50 uV |
| 20 k e 5 k | cerca de 135 uV |
| 50 k e 5 k | cerca de 290 uV |
| um fio solto | de 220 a 1.110 uV, conforme as capacidades supostas |

Nas contas, um esforço fraco vale de 5 a 20 uV. É um valor de partida suposto, ainda sem fonte conferida. **A sobra da rede pode ser do tamanho do sinal fraco ou bem maior**: por isso o programa tira os 60 Hz e recusa a leitura quando a sobra é alta.

Depois do choque também fica carga nos capacitores da saída. Com 0,3 V de sobra, a leitura volta ao normal em cerca de 0,2 s; com 0,7 V, em 0,3 s; com 1,5 V, em cerca de 0,5 s (simulado).

## O choque continua igual?

As duas placas foram comparadas na simulação, com os mesmos 216 pulsos (pedidos de 2 a 60 mA, seis cargas, 21 e 28 V, três temperaturas):

- nenhum corte indevido em nenhuma das duas;
- a corrente de cada fase muda no máximo 0,63 mA da T2 para a T3. No pedido de 2 mA isso chega a 31,5%: num dos casos a corrente passa de 1,97 para 2,59 mA;
- maior tensão entre A e B: 25,9 V na T3 e 26,1 V na T2;
- corrente pelo fio R durante o choque: pontas de até 0,9 mA, por menos de 0,3 us, na virada das fases; mantida por 1 us, até 0,3 mA. Com cabo de 500 pF e eletrodo R de 100 ohm, a carga do próprio cabo também passa por R no começo de cada fase: até 18 mA com cabo nos três fios, ou até 30 mA com cabo só em R, e acaba em cerca de 1 us (simulado, ilha em 29,9 V);
- em 10 mA, com capacitor na carga e 28 V, a corrente pedida não se sustenta até o fim da fase de 300 us, e SATUROU acende perto do fim, nas duas placas. Quando o programa lê, 10 us antes do fim, o pino está em 0,1 V na T3 e de 0,74 a 1,07 V na T2. Zero volt é aceso; perto de 1 V o STM32 pode ler um ou outro.

Depois do pulso, com resistor e capacitor na carga, a T3 descarrega o eletrodo mais depressa, pelos resistores da leitura: de 1,6 a 2 vezes no primeiro milissegundo, perto de 1,5 vez até 5 ms e só 1,1 vez depois. No modelo de pele é quase igual à T2 (simulado).

Com VBUS no mínimo (20,5 V) e optos no máximo da classe, os 8 V caem até 6,1 V na T3 e 6,2 V na T2, e uma fase presa é cortada em até 1,04 ms, contra 1,00 ms (simulado). Isso passa da faixa de 0,68 a 0,97 ms escrita nas regras do programa da T2, que não conta essa condição.

O modelo não tem o limite de entrada do LM358. Por isso ele não mostra um problema que a T2 também tem: com resistor e capacitor na carga e VBUS alto, o amplificador que vigia o capacitor em série pode sair da faixa dele, e um canal bom pode travar sozinho. É para o lado seguro, porque o canal para, mas parece defeito (conta).

## Se uma peça da leitura estragar

Foram simulados 178 defeitos, um de cada vez, com quatro cargas e de dois jeitos: a peça já estragada antes do pulso e a peça estragando no meio dele. São 1.424 casos, com VBUS de 24 e 28 V e sem contar a capacidade do cabo. Todos terminaram.

| Maior valor nos 1.424 casos | Valor | Quando |
|---|---|---|
| Corrente em A ou B | 54,5 mA | R em curto com o terra ou com os 24 V da ilha, pedido de 60 mA |
| Corrente pelo fio R | 11,7 mA | R em curto com o terra da ilha |
| Tensão entre A e B | 25,5 V | carga aberta |
| Tensão entre R e um eletrodo, com uma peça estragada | 35,3 V | DMx02 em curto no meio do pulso, carga aberta |
| Tensão entre R e um eletrodo, com uma solda em R | **48,0 V** | R em curto com o terra da ilha, capacitor na carga |

Esses casos usam cargas de 200 e 500 ohm e eletrodo R de 2 kohm. As correntes são as mantidas por 1 us; as tensões são de pico. Com outras cargas a corrente é maior: veja [Corrente: R no terra da ilha tira o controle](#corrente-r-no-terra-da-ilha-tira-o-controle).

- **Estragos que param o canal:** curto na alimentação própria do amplificador (DMx04, CMx10) ou na entrada de referência dele. Se acontece no meio de um pulso, a trava age em até 0,22 ms.
- **RMx21 em curto** põe os 24 V direto no zener DMx04, que é de 0,2 W: ele passa a gastar de 5 a 11 W e queima (simulado com uma fonte de 20 ohm; quanto o conversor dá em curto ainda não foi medido). A tensão da ilha cai e ela desarma em até cerca de 0,2 s. Nesse meio tempo, uma fase presa é cortada em até 1,0 ms com a ilha em 24 V e em até 1,45 ms com 20,5 V (simulado por um revisor). Se o zener abrir antes disso, a ilha não desarma e **nada avisa**: o amplificador fica com os 24 a 30 V da ilha, e TPx10 pode chegar a 29 V durante os pulsos. O choque e o corte de fase longa continuam funcionando. Mas a luz do opto de SATUROU leva de 13 a 21 V ao contrário (a folha dá 6 V) e a porta de QMx01 passa dos 20 V da folha: as duas peças podem estragar, e SATUROU deixa de ser confiável (simulado por um revisor).
- **DMx01 ou DMx02 em curto** deixa passar corrente contínua pela carga enquanto há pulsos. Com 100 Hz, fases de 500 us, 20 mA, 500 ohm e 28 V, no começo são de 32 a 35 uA com DMx01 e de 26 a 31 uA com DMx02, contra até 5 uA na placa boa. Conforme o capacitor em série carrega, caem para perto de 21 uA. Com DMx01, a trava age quando ele chega perto de 2,1 V: durante os pulsos ela dispara antes dos 3,2 V, porque a virada das fases mexe na medida. Com DMx02 ele para em 1,8 V (2,0 V com a ilha em 24 V), e **nada avisa**. Com menos pulsos, DMx01 também não é avisado: a 35 Hz o capacitor para em 1,0 V, com 9 uA passando (simulado por revisores).
- **LIGA presa acesa:** com qualquer outro defeito de peça, a fase longa continua cortada em até 1,0 ms. Só não corta com OFF_G encostado nos 8 V, defeito de solda que a T2 também tem.
- **QMx02 em curto ou com a porta aberta:** o programa pode ler "sem contato" com eletrodo bom, e parar o canal em até cerca de 0,3 s a 35 Hz.

### Com a placa parada

**Peças da leitura e soldas no fio R.** Foram 356 casos, cada defeito com POL aceso e apagado. Corrente que fica passando pela carga:

| Defeito | Corrente parada |
|---|---|
| uma peça da leitura | até 9 uA entre A e B; logo depois do defeito, até 57 uA, caindo para 24 uA em cerca de 16 ms, com uma ponta de até 0,5 mA por 0,3 us no primeiro instante |
| RMx14 ou RMx15 em curto | a referência oscila perto de 36 kHz: 16 uA eficazes e 22 uA de pico em R, com média abaixo de 1 uA. Um revisor achou 27 e 44 uA na versão anterior |
| solda ligando R aos 8 V da ilha | 19 uA em R |
| solda ligando R aos 24 V da ilha | **0,73 mA** em R no primeiro milissegundo, 0,60 mA aos 20 ms e 0,45 mA depois de 2,5 s, dividida entre A e B |

Por isso o cobre de R fica a 1 mm ou mais de qualquer outro na mesma camada. A exceção é o outro lado do próprio CMx09, a 0,4 mm.

**Peças que já existiam na T2.** A leitura abre um caminho novo: 44 kohm de cada lado da ponte até o amplificador. No lado B esse caminho não passa pelo capacitor em série que barra a corrente contínua. Por isso as peças antigas também foram estragadas na simulação, uma de cada vez, com a placa parada: 948 casos em cada placa, nas duas posições de POL, sem o conversor Ux01, que não foi simulado (1 caso da T3 e 3 da T2 não terminaram). Seis peças passaram a pesar bem mais que na T2, e duas soldas também:

| Defeito | Na T3 | Na T2 |
|---|---|---|
| Qx03 ou Dx01 em curto, Rx85 ou Rx14 aberto | **0,3 mA** entre A e B; a trava corta em 0,33 a 0,42 s | até 0,04 mA, sem corte |
| Rx31 em curto | 0,14 mA, caindo para 0,07 mA; a trava corta em 1,1 s com POL aceso e em 1,6 s com POL apagado | até 0,03 mA |
| Qx01 em curto | uma ponta de até 3,7 mA por menos de 1 us e depois cerca de 0,5 mA, até o corte de fase, em 0,8 ms | a mesma ponta, de até 3,5 mA, e depois até 0,04 mA |
| qualquer outra peça | até 0,03 mA aos 20 ms e 0,015 mA depois | até 0,006 mA |
| solda ligando A aos 24 V da ilha | **0,34 mA, sem parar** | zero |
| solda ligando B aos 24 V da ilha | **0,33 mA**, caindo para 0,14 mA em 2,5 s | 0,04 mA |

Fora a linha de Qx01, que já é do primeiro milissegundo, os valores são de 20 ms depois do defeito em diante. De 0,1 a 1 ms a corrente é maior: até 0,54 mA com as peças da primeira linha, 0,22 mA com Rx31 e 0,59 mA com A ou B nos 24 V. Outras peças chegam a 0,56 mA (0,45 mA na T2), mas aí a trava corta em até 4 ms; sem corte, até 0,08 mA (simulado por um revisor). Antes de 0,1 ms há pontas: até 13 mA por 0,1 us com Qx03 em curto e até 1,3 mA por menos de 4 us com Rx85 aberto. O tamanho delas muda com o passo da conta.

**A trava não interrompe a corrente que vem direto dos 24 V**, por R, A ou B. Ela age em 0,32 a 0,42 s e a luz ARMADO apaga, mas a corrente continua. Só acaba quando o programa vê SAUDE apagado por 0,5 s e tira os 5 V da ilha.

Pôr 47 ou 100 kohm no lugar de 22 em RMx01 a RMx04 cortaria essas correntes para menos da metade ou para um quarto, com mais ruído na leitura (conta, não simulado). Ficou como está.

### Peças que já existiam na T2, durante o choque

Cada peça da ilha que veio da T2 também foi estragada na simulação: 526 defeitos em 165 peças, um de cada vez, nas duas placas. Foram quatro combinações de pedido e carga, com a peça já estragada antes do pulso e estragando no meio dele: 4.208 casos em cada placa, com a ilha em 28 V e sem contar a capacidade do cabo (simulado). Com cabo, a tensão entre R e um eletrodo é maior: veja Qx03 em [Tensão](#tensão).

| Maior valor | Na T3 | Na T2 |
|---|---|---|
| corrente em A ou B | 68 mA | 68 mA |
| tensão entre A e B | 26,3 V | 32,1 V |
| tensão entre R e um eletrodo, com R na carga | 27,9 V | não tem R |
| tensão entre R e um eletrodo, com os três fios soltos | 28,0 V | não tem R |

- Em 11 casos a T3 deixou passar de 1 a 14 mA a mais que a T2 antes de cortar, por até 15 us. Nenhum passou do valor pedido.
- Com Rx70 em curto ou Cx18 aberto e 2 mA pedidos, a T3 corta a segunda fase e a T2 não. Com Rx56 em curto no meio do pulso e capacitor na carga é o contrário: a T2 corta e a T3 não. A corrente fica no valor pedido.
- Com os pinos 6 e 7 de Ux12 em curto, cortar ou não cortar muda de um caso para outro nas duas placas.
- Com Rx79 em curto no meio do pulso e capacitor na carga, a T3 cortou até 69 us mais tarde que a T2, com cerca de 21 mA para 20 pedidos. Em três dos quatro instantes testados as duas cortaram juntas. Com Rx67 em curto e 60 mA, a T3 cortou 28 us mais tarde, com a mesma corrente.
- A maior tensão entre A e B depende do instante do defeito. Com Rx60 abrindo no fim da primeira fase e a saída aberta são **31,4 V na T3 e 34,7 V na T2** com a ilha em 28 V, e 33,6 e 37,2 V com 29,9 V. Nesse instante, os outros defeitos da T3 ficaram em até 28,5 V com 29,9 V (simulado por um revisor).
- Quatro casos da T3 e um da T2 só terminaram refeitos, em outro instante ou com passo menor.

Dois avisos do programa podem enganar:

- "Eletrodo solto" num canal com eletrodo bom: conferir QMx02.
- No ensaio de bancada, cinco piscadas com resistor bom também podem ser POL preso em aceso (Ux05, Qx10 a Qx13) ou QMx02 em curto.

## O fio R e os limites

### Corrente: R no terra da ilha tira o controle

O circuito mede e controla a corrente que volta por B. Se R encostar no terra ou nos 8 V da ilha, a corrente ganha outro caminho e **o valor pedido deixa de valer** (simulado, VBUS de 28 V, valor mantido por 1 us ou mais):

| Defeito | Pedido de 2 mA | Pedido de 60 mA, pior carga | Maior corrente no fio R |
|---|---|---|---|
| nenhum | saem 2,6 mA | 60 mA | 0,3 mA |
| R no terra da ilha | **saem de 13 a 68 mA** | 68 mA | 68 mA |
| R nos 8 V da ilha | **saem de 9 a 67 mA** | 68 mA | 67 mA |
| R nos 24 V da ilha | saem 2,4 mA | 60 mA | 47 mA |
| R com A ou com B | saem 2,6 mA | 60 mA | 29 mA |

A faixa depende do eletrodo R, de 2 kohm a 100 ohm, e da carga, de 500 a 20 ohm. Quem segura em 68 mA são os limitadores da ponte, os mesmos da T2. **Nenhum aviso acende com pouca corrente pedida.** Com 2 mA pedidos, o capacitor em série só corta depois de 16 a 29 pulsos; com 20 mA em resistor, não cortou em 60 (simulado, 35 Hz).

**Ponta quando R encosta no terra no meio do pulso.** Com 500 pF em cada fio, os cabos de A e B se descarregam pelo eletrodo R. O pior momento é de 2,5 a 5 us depois de começar uma fase. Com eletrodo R de 100 ohm, passam de 100 mA por um instante (simulado por revisores):

| Eletrodos A e B | Ilha em 24 V | Ilha em 29,9 V |
|---|---|---|
| 100 ohm | **146 mA**, 0,06 us acima de 100 mA | **185 mA**, até 0,13 us |
| 50 ohm | **175 mA**, até 0,08 us | **221 mA**, até 0,14 us |

Em A ou B a ponta vai até 123 mA por 0,07 us. O valor depende do modelo do cabo. É da mesma natureza da que está em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).

**A ou B no terra da ilha** também tira o controle, na T3 e na T2: numa das fases não sai corrente, e na outra sai sem controle, de 30 a 68 mA conforme a carga, com 2 mA pedidos. Com peças de valor exato, SATUROU não acende com 4 mA ou menos pedidos, e o programa não percebe. De 4,5 mA em diante ele acende, e o programa zera o canal depois de 5 pulsos e avisa falta de contato. Mas o pedido sobe no máximo 5 mA por segundo: até chegar a 4,5 mA passa pelo menos 0,7 s de pulsos sem controle, se a trava não cortar antes. E a trava nem sempre corta (simulado nas duas placas, 2 mA pedidos, 35 Hz):

| Solda | Carga de resistor, de 20 a 500 ohm | Carga com capacitor, como a pele |
|---|---|---|
| A no terra da ilha | corta no quinto par, em 0,11 s (com 20 mA pedidos, no sexto, em 0,14 s) | corta no quinto par, em 0,11 s |
| B no terra da ilha | corta do quinto ao décimo par, de 0,11 a 0,26 s | **não cortou em 16 pares (0,46 s)**. Pela conta, com 220 ohm e 100 nF cortaria em cerca de 2 s; com o modelo de pele, só depois de uns 7 s na T2 e talvez nunca na T3 |

Na ilha 3, TP309 fica a 0,6 mm de um contato de D312, que é cobre do lado A.

Por isso, antes de ligar pela primeira vez, medir com a placa desligada, em cada canal, R contra GND ILHA, contra os 8 V e contra os 24 V, e também A e B contra os 24 V e contra GND ILHA.

### Tensão

O limite do projeto é entre A e B. Nos casos simulados na T3, ali o maior valor foi 33,6 V, com a ilha em 29,9 V: Rx60 abrindo no fim da primeira fase, com a saída aberta. Na T2 o mesmo defeito dá 37,2 V. **Falta um caso, que pode ser pior:** a carga que se solta no meio do pulso não foi simulada na T3. Na T2, com Rx86 ou Rx87 aberto, isso dá uma ponta de 116 V, e nenhum teste avisa.

O fio R vai preso na mesma carga. Por isso conta também a tensão entre R e os eletrodos (simulado):

| Situação | Ilha em 24 V | Ilha em 29,9 V |
|---|---|---|
| R na carga, sem defeito, cabo curto | 24,3 V | 29,8 V |
| R na carga, sem defeito, cabo de 500 pF | 34,0 V | 38,2 V |
| R solto, sem defeito, cabo de até 150 pF | 32,0 V | 34,5 V |
| R solto, sem defeito, cabo de 500 pF | 33,8 V | 37,4 V |
| R solto e DMx03 em curto | 32,8 V | **41,8 V** |
| R solto e DMx02 em curto | 39,7 V | **44,0 V** |
| R solto e CMx14 aberto | **41,9 V** | **52,6 V** |
| R solto e DMx01 ou DMx03 aberto | **42,7 V** | **54,0 V** |
| R em curto com os 24 V da ilha | 32,5 V | **40,3 V** |
| R em curto com os 8 V da ilha | 33,1 V | **43,6 V** |
| R em curto com o terra da ilha | **41,1 V** | **51,5 V** |

São valores de pico, com eletrodo R de 2 kohm nas linhas de R na carga. As linhas com peça estragada contam cabo de até 500 pF. O zener DMx03 está no alto da faixa dele, 28,9 V, que dá os maiores valores; os curtos de R quase não mudam com ele. Os valores em negrito passam de 40 V na troca de sentido da corrente, quase sempre com capacitor na carga: por até 5,3 us com a ilha em 24 V e por perto de 38 us com 29,9 V.

A ilha trabalha perto de 24 V. Pelas contas da T2, o conversor dá até 25,6 V com as três ilhas e 27,5 V com uma só. Os 29,9 V são a beira do corte de tensão alta, de 30,0 V, que pode agir entre 28,9 e 31,2 V conforme as peças.

- **Prender R na carga não resolve quando há cabo.** Com eletrodo R de 2 kohm, R preso e cabo de 500 pF, CMx14 aberto dá 42,7 V com a ilha em 24 V e 52,4 V com 29,9 V, por até 1,1 us. DMx01 aberto dá 43,1 e 52,9 V, por até 1,3 us. Com cabo de 150 pF, CMx14 aberto ainda dá 48,6 V com 29,9 V, por 0,4 us (simulado por um revisor).
- **A ordem de POL conta.** A tabela é com POL aceso na primeira fase, como o programa normal sempre faz nas sessões. Na ordem contrária vale o espelho, entre R e B, com valores quase iguais: CMx15 no lugar de CMx14, DMx02 aberto no lugar de DMx01, e DMx01 em curto no lugar de DMx02. DMx03 em curto sobe para 44,2 V. O ensaio de bancada também inverte a ordem, mas só com resistor de 220 ohm: ali o maior valor foi 28,5 V, com a ilha em 29,9 V (simulado por revisores).
- Os curtos de R não têm proteção no circuito: o que os evita é a distância do cobre e a conferência antes de ligar.
- Um grampo aberto **não é avisado por nada**.
- Defeito numa peça que já existia na T2: o pior era o transistor do limitador alto (Qx03) em curto com **os três fios soltos**, que passava de 40 V. Com CMx14 e CMx15 fica em até 32,3 V, com a ilha em 29,9 V e o zener no alto da faixa.

O limite de 100 mA e 40 V continua sendo **requisito, não resultado provado**: vale o que está em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).

## O que o programa precisa respeitar

O [programa da T3](../../firmware/t3/README.md) já faz tudo isto. **Só rodou no computador:** tempos e limites vêm da simulação, e falta confirmar cada um na bancada.

- **Ler o músculo.** PA3, PA4 e PA5 como entradas analógicas só enquanto lê, com 1.200 leituras por segundo em cada uma.
- **Voltar os pinos a digital** antes do teste de partida e de qualquer pulso. Em modo analógico eles leem zero, e o programa entende zero como SATUROU aceso.
- **Manter POL aceso** com LIGA apagado durante toda a leitura. O programa da T2 não serve para isso: apaga POL em até 2 ms.
- **Jogar fora a leitura** por 0,5 s depois do último pulso e por 0,25 s depois de acender POL. Na simulação, 0,3 s bastam para até 0,7 V de sobra nos capacitores, o que cobre os choques em que a corrente pedida foi alcançada, e 0,5 s bastam para 1,5 V. O programa espera sempre 0,5 s.
- **POL aceso na primeira fase** de cada par, como o programa da T2 já faz. Quase tudo foi simulado assim. Na ordem contrária a leitura volta no mesmo tempo (12 pares de 20 mA, simulado), mas os defeitos do grampo trocam de lado.
- **Eletrodo solto.** O programa mede os 60 Hz antes do filtro. Acima de 200 uV (proposta, limite **A DEFINIR** na bancada), ou com o sinal cortado por meio segundo, ele fecha a janela, avisa e não libera a contração.
- **Ler só com SAUDE aceso e com os três canais parados.** A isolação não impede que o choque de um canal chegue pelo corpo na leitura do outro.
- **Um toque, uma janela, no máximo uma contração.** O músculo tem de relaxar antes, e o esforço **nunca** aumenta a corrente.
- **Teste de partida da leitura.** O programa da T2 não avisa os defeitos dela. O da T3 prova QMx02 no passo 7: um pulso de 400 us com pedido zero e POL aceso, lendo SATUROU **como tensão** de 40 a 160 us antes do fim (conta). O leitor precisa estar acordado há 250 ms: com POL aceso só 0,2 ms antes, o defeito não aparece (simulado). Peça boa dá 3,30 V. Com dreno e fonte em curto, ou com a porta aberta, dá perto de 2,7 V com opto de 400%, 3,0 V com 200% e 3,2 V com 80% (simulado no circuito atual). Com opto fraco a diferença é de só 0,1 V: o limite tem de ficar perto de 98% dos 3,3 V, a confirmar na bancada. Lido só como aceso ou apagado, o teste não enxerga o defeito. Porta em curto com o dreno dá de 3,26 a 3,30 V, como a peça boa: este teste não pega.

## Falta provar

- **Tudo na bancada.** Ruído, volta depois do choque, opto, rede elétrica, referência e grampo só existem na simulação.
- **CMx06 com valor errado.** Se for montado com 1 nF, a faixa sobe para perto de 1.460 Hz e nada avisa (simulado). Para achar: com SAUDE e POL acesos e LIGA apagado, gerador isolado do osciloscópio, até 0,3 mV de pico entre A e B, R preso em B, e medir TPx10 contra TPx09 em 100 Hz e em 1 kHz. Com POL apagado a medida não vale. O programa da T3 mantém POL aceso durante o aprendizado, por uns 30 s: dá tempo de medir. Com sinal maior que 0,3 mV ele pode fechar a leitura antes (conta). O valor em 1 kHz dividido pelo de 100 Hz deve dar perto de 0,34 (de 0,31 a 0,37). Perto de 0,85, CMx06 está com 1 nF; perto de 1, está aberto. Essa medida não acha CMx07 trocado.
- **O opto.** As folhas do LTV-817S não concordam sobre o ganho com pouca corrente. Primeira medida a fazer: a tensão parada em PA3, PA4 e PA5, com POL aceso e LIGA apagado.
- **A demora do opto: A DEFINIR.** Segunda medida: com POL aceso e pedido zero, quanto PA3, PA4 e PA5 demoram para subir a 98% dos 3,3 V depois que LIGA acende. Dá para ver no osciloscópio no passo 7 do teste de partida, um pulso em cada canal. O programa só espera de 240 a 360 us (conta). O gráfico típico da folha, em outra condição, dá perto de 55 us até 90% na peça de maior ganho, ou uns 25 us de constante de tempo (conta). Na simulação do programa, a peça boa com o opto mais forte passa com até 70 us e começa a ser reprovada com 80 us. **Se o opto da placa for mais lento que isso, o teste acusa defeito numa peça boa (motivo 55) e a placa não arma:** é seguro, mas não dá para usar. O conserto é alongar esse pulso no programa.
- **SATUROU em fase curta.** Com fase de 120 us, 20 a 40 mA, 100 Hz e carga boa, medir em cada canal se SATUROU passa de 2,31 V antes de 110 us. Se não passar, aumentar a fase mínima.
- **R contra os eletrodos acima de 40 V.** Os casos em negrito da tabela de tensão não têm proteção nem aviso.
- **Corrente contínua com DMx01 ou DMx02 em curto.** Perto de 0,03 mA no começo e 0,02 mA depois, durante os pulsos, sem aviso no caso de DMx02 e, a 35 Hz, também no de DMx01. Medir na bancada, com resistor.
- **Corrente sem controle com R no terra da ilha.** Também sem aviso com pouca corrente pedida, e com uma ponta acima de 100 mA se R encostar no meio do pulso.
- **Choque de eletricidade estática no fio R.** R só tem 102 kohm, o capacitor e o grampo. A DEFINIR.
- **Interferência do Bluetooth e do conversor.** O conversor de cada ilha deixa um ruído rápido nas entradas do amplificador. A simulação não mostra se ele vira sinal falso.
- **Capacitores que viram microfone.** Os de cerâmica de 1 e 10 uF podem gerar sinal quando a placa é batida.
- **Eletrodo que demora a acalmar.** O modelo não tem a parte lenta do eletrodo de verdade: a volta depois do choque pode ser mais demorada.
- **Firmeza do amplificador.** A folha dá a margem de fase só como valor típico. As contas usam esse valor.
- **Benefício.** O choque disparado pelo músculo não está provado como melhor que o choque comum: [o maior estudo encontrado](https://pmc.ncbi.nlm.nih.gov/articles/PMC5048487/) não viu diferença. E nem todo músculo dá sinal: em [30 pessoas com AVC crônico grave](https://pubmed.ncbi.nlm.nih.gov/29993449/), 22 tinham o suficiente. Isto é só informação: esta placa não é para uso em pessoas.
