# Placa T2: primeira energização

> **Só para bancada, com carga artificial. Não ligar em pessoas, em nenhuma etapa.**
> Este roteiro nunca foi executado: nenhuma placa foi fabricada. Os valores esperados são de **cálculo ou simulação**, com margem. Os limites da fonte e os critérios marcados com [P] são propostas do projeto. Passar por todas as etapas não prova que a placa é segura.

A placa é ligada por partes. Os conversores são soldados à mão, por último, para que o controle e cada ilha sejam provados antes, separados e com pouca energia.

| Etapa | O que recebe energia | Saídas |
|---|---|---|
| 1 | nada (o controle, só ao repetir por causa de um pino soldado depois) | vazias |
| 2 | só o controle | vazias |
| 3 | uma ilha por vez, por fonte externa | vazias |
| 4 | conversores, um de cada vez | vazias |
| 5 | controle, para gravar o programa | vazias |
| 6 | tudo, no teste de partida | vazias |
| 7 | tudo, armado e sem pulsos | vazias |
| 8 | tudo, com pulsos | resistor em um canal |
| 9 | tudo, com pulsos, comandado pelo PC. Só se for usar a porta J5 | resistor em um canal |

**Não pule etapa. Só passe adiante se todas as leituras estiverem na faixa.**

## Material

- Fonte de bancada com limite de corrente ajustável, de 0 a 32 V e 1,5 A ou mais, com a **saída flutuante**: o − não pode estar ligado ao terra da tomada.
- Multímetro a pilha.
- Para a etapa 8: osciloscópio a bateria com duas pontas, ou ponta diferencial. Sem isso, pare na etapa 7.
- Gravador ST-Link.
- [Botão de parada](../../mecanica/caixa-t2/README.md#botão-de-parada) com retenção e contato NF: Metaltex P20AKR-R-1B, com o bloco de contato trocado pelo M20-1B/D.
- Resistor de 470 ohm, 1%, 0,5 W ou mais. Só resistor: sem capacitor.
- Haste de plástico para o botão PAREAR.
- 4 pés de silicone adesivos, com 5 mm ou mais de altura, e uma base isolante, seca e limpa.
- Ferro de solda, solda, fio fino isolado, paquímetro e um conector de alavanca de 2 vias separadas. O tipo mais comum junta todos os fios e não serve aqui.
- Computador com o OpenOCD e o programa já compilado.
- Celular com Android 12 ou mais novo e o aplicativo instalado.
- Para a etapa 9, se for usar o PC: adaptador USB-serial de **3,3 V** e computador com Windows e o [programa do PC](../../app-pc/README.md#compilar-e-abrir) já compilado.

## Regras de todas as etapas

1. **Desligue antes de mexer.** Prenda ou solde fios, troque a carga e mude ligações só com a fonte desligada e depois de 15 s. Com a placa ligada, só encoste a ponta do multímetro. As únicas exceções estão nas etapas 8 e 9.
2. **Meça uma região por vez.** O fio preto vai no terra da região medida: no controle, um dos pinos GND (J9 ou J10); na ilha, o pino GND ILHA dela. Nunca ligue uma ilha a outra nem ao controle.
3. Comece com a saída da fonte desligada. Ajuste tensão e limite de corrente, **confira a polaridade com o multímetro** e só então ligue.
4. **Desligue na hora** se a fonte ficar presa no limite de corrente por mais de 1 s, se houver cheiro ou fumaça, ou se uma leitura sair da faixa. Não aumente o limite para ver se passa, salvo a única tentativa descrita na etapa 4. Ache a causa antes de ligar de novo.
5. Anote cada leitura na tabela do fim.

Ponto de medição com dois algarismos: veja a tabela em [circuito.md](circuito.md#medição). Aqui, x é o número do canal: TPx01 é TP101, TP201 ou TP301.

## Etapa 1: placa sem energia

Antes de começar, estão soldados: bornes, os pinos de J3 e J5, os pinos de medir e os de TP109, TP209 e TP309. **Os conversores U101, U201 e U301 ainda não.** O módulo Bluetooth U6, se não veio montado, entra depois da etapa 2.

Cole os quatro pés nos círculos PE do verso antes de apertar qualquer borne. Apoie a placa só em superfície isolante, **nunca em metal nem em manta condutiva**: os pinos saem por baixo e juntariam as ilhas. Nos furos H1 a H4, só plástico.

**Com os olhos, de preferência com lupa:**

- Pino 1 de U5 no lugar certo. O visualizador da JLCPCB não tem o desenho dele.
- Y1, o cristal, com o lado comprido paralelo ao lado de U5 que fica junto dele. Meia volta não faz mal; com um quarto de volta, ele não funciona.
- Ponto do pino 1 nos 18 optoacopladores LTV-817S. Eles encaixam também ao contrário.
- Lado do + em C1, C103, C203 e C303; catodo de D1 e D2.
- Nenhuma ponte de solda, peça solta ou sobra de fio. Faixas de isolação limpas.

**Com o multímetro em resistência.** Espere a leitura parar de subir, porque os capacitores carregam.

| Entre | Esperado | Pare se |
|---|---|---|
| TP1 e GND do controle | mais de 1 k | menos de 100 ohm |
| TP2 e GND do controle | mais de 100 ohm | menos de 100 ohm |
| TP4 e GND do controle | mais de 100 ohm | menos de 100 ohm |
| TP3 e GND do controle | mais de 1 k | menos de 100 ohm |
| TPx01 e GND da ilha x | mais de 400 ohm | menos de 400 ohm |
| TPx02 e GND da ilha x | mais de 100 ohm | menos de 100 ohm |
| A e B da saída, em cada canal | perto de 100 k | menos de 50 k |
| GND do controle e GND de cada ilha | aberto | qualquer leitura |
| GND de uma ilha e GND de outra, nos três pares | aberto | qualquer leitura |

As duas últimas linhas só acham um contato indevido. **Não são ensaio de isolação.**

**Só se você soldou um pino mais tarde:** com tudo desligado, nada em J2, J3, J5 nem nas saídas, e sem os fios provisórios da etapa 4, repita as conferências acima. Com os conversores já soldados, em TP3 vale mais de 100 ohm, como na etapa 4. Se todas passarem, ligue a fonte em 12,0 V, com limite de 200 mA [P], e confira TP3 e o pino 2 de J2: menos de 0,3 V nos dois. Uma ponte de solda em J7 poderia anular a parada.

## Etapa 2: só o controle

Sem conversores, sem nada em J2, sem gravador. Fonte em J1: **12,0 V, limite de 100 mA [P]**.

| Medir, com o preto em J9 ou J10 (GND) | Esperado |
|---|---|
| Corrente da fonte | perto de 10 mA; pare acima de 40 mA [P] |
| Solda do lado do + de C1, que é o mesmo ponto de TP1 | de 11,4 a 11,9 V |
| TP2 | de 4,9 a 5,4 V |
| TP4 | de 3,2 a 3,4 V |
| J2, pino 1 (o mais perto de J1) | igual a TP2 |
| J2, pino 2 | menos de 0,3 V |
| TP3 | menos de 0,3 V |
| TP5, com o módulo U6 | menos de 0,3 V [P] |
| TP5, sem o módulo U6 | até cerca de 2,8 V, caindo devagar: é carga presa em C31. Pare se ficar parado entre 3,2 e 3,4 V |
| Luz LIGADO | acesa |

**Com a placa ligada, não meça em TP1.** Ele fica a 0,45 mm de C301, que está na linha de 5 V das ilhas. Se a ponta tocar os dois, os 12 V entram nessa linha e podem estragar o STM32 e, na etapa 6, também os conversores.

**Botão de parada.** Com a fonte desligada, confira o botão solto do circuito: solto, conduz; apertado, abre e continua aberto até ser destravado. Ligue-o em J2 e religue a fonte:

| Botão | J2, pino 2 | TP3 |
|---|---|---|
| Solto | igual ao pino 1 | menos de 0,3 V |
| Apertado | menos de 0,3 V | menos de 0,3 V |

Ao soltar o botão com a placa ligada, TP3 pode saltar até perto de 1 V e cair em cerca de 1 s (calculado). Leia depois de 3 s. Se TP3 continuar acima de 0,3 V, a chave das ilhas liga sozinha: **não continue.** O mesmo vale nas etapas 6 e 7.

Desligue, tire o botão de J2 e, se for o caso, solde o módulo U6. Repita a etapa 2 depois de soldar.

## Etapa 3: cada ilha sozinha

Prova a ilha sem conversor e sem controle. **Nada em J1 nem em J2.** Uma ilha por vez.

1. Com tudo desligado, prenda um fio com garra isolada no pino 24V (Jx05), ou solde um fio fino em TPx01, que é o mesmo ponto. Ele é o +. O − é o pino GND ILHA da mesma ilha.
2. Ajuste **24,0 V, limite de 60 mA [P]**. Confira a polaridade: invertida, ela estraga a ilha.
3. Ligue e meça, com o preto no pino GND ILHA:

| Medir | Esperado |
|---|---|
| Corrente da fonte | de 28 a 38 mA |
| Luz ARMADO da ilha | acende em até 1 s |
| TPx02 (8 V) | de 7,7 a 8,3 V |
| TPx04 (VREF) | de 2,45 a 2,55 V |
| TPx08 (FAULT_N) | perto de 8 V |
| TPx06 (RUN) | perto de 8 V |
| TPx03 (VSET) | menos de 0,15 V |
| TPx07 (IS) | menos de 0,02 V |

**Na ilha 3, o ponto 07 não está ao lado do número.** Com o texto da placa em pé, é o círculo dourado 3,3 mm à direita e 3,9 mm acima dele. Os contatos junto do número são terra e dariam 0 V sem medir nada.

Aqui a luz ARMADO só diz que a ilha está liberada. O aparelho não está armado.

4. **Corte de tensão alta.** O teste de partida não percebe se este corte estiver morto, por isso ele é provado aqui. Suba a fonte devagar, **sem passar de 32,0 V** e sem ficar mais de alguns segundos acima de 28 V:

| Fazer | Deve acontecer |
|---|---|
| Subir de 24 V | a luz ARMADO apaga entre 28,9 e 31,2 V; TPx08 cai para menos de 0,5 V |
| Voltar a 24 V | a luz **continua apagada** |
| Baixar para 17 V e voltar a 24 V | a luz acende de novo |

Se a luz não apagar até 32,0 V, baixe a fonte: o corte não funciona. Não use a placa.

5. Desligue, espere 15 s, confira menos de 1 V em TPx01 e **retire o fio**. Meça a resistência entre TPx01 e TPx02: perto de 500 ohm; pare abaixo de 400 ohm, porque é ponte de solda. Na ilha 3, meça também entre TP301 e TP308: pare abaixo de 1 k. Repita a etapa nas outras duas ilhas.

## Etapa 4: conversores, um por vez

O teste de partida do programa só passa com as três ilhas prontas. Por isso cada conversor é provado antes, com uma ligação provisória que leva os 5 V direto às ilhas.

> **A ligação provisória passa por cima do botão de parada e da chave.** Só vale nesta etapa, com as saídas vazias e o STM32 ainda sem programa. A parada aqui é desligar a fonte.

1. Com tudo desligado e **nada em J2**, solde um fio em TP2 e outro em TP3 e una os dois.
2. Confira em cada conversor o código **H0524S-2WR2 da YLPTEC**. Antes de soldar, meça o corpo com o paquímetro e encaixe-o sem solda: ele não pode encostar nas peças vizinhas. No desenho sobram só 0,31 mm até o optoacoplador ao lado de U101 e de U201. Se encostar, não solde. Solde só o U101, com o pino 1 na ilha quadrada.
3. Multímetro em resistência: TP3 e GND do controle, mais de 100 ohm; TP101 e GND da ilha 1, mais de 400 ohm; GND do controle e GND da ilha 1, aberto.
4. Fonte em J1: **12,0 V, com o limite da tabela [P]**. Ligue e meça:

| Conversores soldados | Limite da fonte | Corrente esperada |
|---|---|---|
| U101 | 0,3 A | de 0,1 a 0,15 A |
| U101 e U201 | 0,5 A | de 0,2 a 0,3 A |
| os três | 0,7 A | de 0,3 a 0,45 A |

| Medir, uma região por vez | Esperado |
|---|---|
| TP2, no controle | de 4,9 a 5,4 V |
| TPx01 de cada ilha com conversor | de 22 a 27,5 V |
| Luz ARMADO dessas ilhas | acesa |

5. Desligue, espere 15 s e repita com o U201 e depois com o U301.

**Se a fonte ficar presa no limite**, desligue, anote e pare.

**Se TP2 ou a corrente oscilar, ou a luz ARMADO não firmar**, pode ser só falta de corrente na partida (calculado). Isso não condena o conversor. Só neste caso, desligue, espere 15 s e tente **uma vez** com limite de 1,0 A para dois conversores ou 1,5 A para três [P]. Depois que partir, volte ao limite da tabela. Se oscilar de novo, desligue, anote e pare. A corrente de partida do conversor está **A DEFINIR**.

6. **Retire os dois fios provisórios.** Com a fonte em 12,0 V e 100 mA, confira de novo TP3: menos de 0,3 V. Um fio esquecido aqui anula a parada.

## Etapa 5: gravar o programa

Nada nas saídas e nada em J2. Fonte em J1: **12,0 V, limite de 200 mA [P]**.

1. Com a fonte desligada, ligue o gravador em J3: DIO, CLK, RST e GND. O pino 3V3 é só para o gravador medir a tensão. Se o seu gravador **fornece** 3,3 V nesse pino, não o ligue.
2. Ligue a fonte e confira TP4: de 3,2 a 3,4 V. Grave primeiro a chave e depois o programa, como em [firmware/t2](../../firmware/t2/README.md#gravar-nunca-feito).
3. Desligue a fonte e **tire o gravador**. Ele liga o terra do controle ao computador. O mesmo vale para um cabo em J5 (PC). Nas etapas 1 a 8, nada em J5.
4. Ligue a fonte e confira:

| Medir | Esperado |
|---|---|
| Corrente da fonte | menos de 100 mA [P]; o consumo do módulo está A DEFINIR |
| Luz do Bluetooth (BT na placa, BLUETOOTH na caixa) | um toque curto a cada 2 s |
| TP3 | menos de 0,3 V |
| TP5 | 3,2 a 3,4 V, sem cair |

- Luz com **dois toques por segundo**: a placa está em falha. Aqui há duas causas prováveis. Uma é o cristal Y1, que não partiu ou parou: o aplicativo mostra isso, se conseguir conectar. Confira a solda de Y1, C37 e C38. A outra é TP3, que está, ou esteve, acima de 0,3 V. Meça TP3 com a fonte ainda ligada. Depois desligue, espere 15 s e procure o fio da etapa 4 ou uma ponte de solda em TP3. Não continue.
- TP5 que cai por 1 s e volta, sem parar: o módulo Bluetooth não respondeu. O programa que vem de fábrica no PB-03F ainda não foi confirmado. Sem ele o celular não comanda a placa, e este roteiro usa o celular até a etapa 8: pare aqui.

## Etapa 6: teste de partida

Botão de parada em J2 e **nada nas saídas**. Fonte em J1: **12,0 V, limite de 1,0 A [P]**. Com menos, a partida dos três conversores pode derrubar os 12 V.

1. Ligue e confira outra vez: TP3 com menos de 0,3 V, botão solto e botão apertado.
2. No [aplicativo](../../app-android), leia o código QR do arquivo `chave-ID.svg`, criado na etapa 5, ou digite o de `chave-ID.txt`, e conecte. Esse código é a chave do aparelho: não mande a ninguém. O QR impresso no verso da placa é outro, só com o endereço do projeto. Quando o aplicativo pedir, segure PAREAR por 3 s com a haste de plástico.
3. Em "Aparelho", "Manutenção", toque em "Mostrar os números" e compare com o multímetro:

| Número no aplicativo | Onde medir |
|---|---|
| Entrada | solda do lado do + de C1, como na etapa 2 |
| PAR, tensão depois do botão de parada | J2, pino 2 |
| SAI, tensão que vai para os canais | TP3 |

4. Olhe as três saídas: vazias. Espere 10 s depois de ligar e faça o teste de partida. No passo 4, aperte e solte a parada quando o aplicativo pedir.

Se o teste não passar, siga a seção "Teste de partida" de [regras-do-programa.md](regras-do-programa.md#teste-de-partida). **Nos passos 1, 2 e 3: aperte a parada e tire os 12 V. No passo 4: se você apertou e soltou o botão e o aplicativo não percebeu, tire os 12 V e não use a placa.** Só refaça se você demorou mais de 60 s para apertar ou para soltar.

## Etapa 7: armada, sem pulsos

Saídas vazias. Escolha o programa "Personalizado" com os valores da etapa 8 e arme, **sem iniciar**. A placa desarma sozinha depois de 60 s; arme de novo para cada região.

| Medir | Esperado |
|---|---|
| Corrente da fonte | de 0,3 a 0,5 A |
| TP3, no controle | de 4,5 a 5,0 V |
| J2, pino 2, menos TP3 | de 0,2 a 0,5 V |
| TP101, TP201 e TP301, cada um na sua ilha | de 22 a 27,5 V |

- TP3 abaixo de 4,5 V: não continue.
- Correção da diferença entre PAR e SAI: faça agora, como em [regras-do-programa.md](regras-do-programa.md#vigiar-enquanto-estiver-armado). Ela é gravada com a placa parada.
- **Aperte a parada com a placa armada.** As três luzes ARMADO apagam e TP3 cai para menos de 0,3 V. Solte: **nada pode religar sozinho.**
- Repita com "Parar todos" no aplicativo.

## Etapa 8: primeiros pulsos, em um resistor

Um canal por vez. Os valores abaixo servem só para medir com resistor. **Não são valores de tratamento.**

| Ajuste | Valor [P] |
|---|---|
| Frequência | 20 Hz |
| Duração de cada fase | 200 µs |
| Intervalo entre as fases | 80 µs |
| Tempo ligado e repouso | 20 s e 0 s |
| Rampas de subida e descida | 0 s, para a corrente ficar constante |
| Duração da sessão | 5 min |
| Canais incluídos | só o que está sendo medido |
| Área do eletrodo | qualquer valor: com resistor, não significa nada |

Aos 5 min a sessão termina sozinha e os pulsos somem. Se isso acontecer no meio de uma prova de parada, a prova não valeu: repita.

O programa esquece o teste de partida quando a placa é desligada, e o teste exige as saídas vazias. Por isso o resistor entra **depois** do teste, com a parada apertada:

1. Com os 12 V desligados, prenda dois fios curtos em A e B do canal 1, cada um numa via do conector de alavanca vazio. Os fios não podem se tocar.
2. Ainda desligado, prenda as pontas: a diferencial nos dois fios, ou duas pontas comuns do osciloscópio **a bateria**, uma em A e outra em B, com as duas garras no pino GND ILHA 1. Olhe se nenhuma garra encosta na peça ao lado do pino: R127 na ilha 1, R227 na ilha 2, D312 na ilha 3. Leia a primeira menos a segunda. **Garra nunca em A nem em B**, e nada ligado nas outras ilhas.
3. Ligue os 12 V e faça o teste de partida com o conector vazio.
4. **Aperte a parada e deixe apertada.** Confira: as três luzes ARMADO apagadas e TP3 com menos de 0,3 V. Espere 15 s e encaixe o resistor no conector.
5. Solte a parada, arme e inicie. Suba a corrente aos poucos e meça:

| Corrente pedida | Tensão esperada no resistor, em cada fase |
|---|---|
| 5 mA | 2,4 V |
| 10 mA | 4,7 V |
| 20 mA | 9,4 V |

Corrente real = tensão dividida por 470. A conta entre pedido e corrente nunca foi medida: anote a diferença. **Pare se a corrente real passar do pedido em mais de 3 mA [P].** Não passe de 20 mA nesta primeira vez.

**Se o canal zerar com o resistor bem preso, não suba de novo.** Ele zera porque o circuito avisou que a corrente pedida não saiu. O aplicativo mostra "Eletrodo solto" mesmo que o defeito seja da placa, e a cada nova subida saem uns 5 pulsos fortes. Faça nesta ordem:

- **a)** Aperte a parada, desligue os 12 V e espere 15 s. Olhe se uma garra do osciloscópio encostava na peça ao lado do pino. Depois tire o resistor e as pontas. Se era a garra, volte ao passo 2 do começo da etapa.
- **b)** Ache Qx16: abra a placa, [fes-t2.kicad_pcb](fes-t2.kicad_pcb), no KiCad 10 e procure (Ctrl+F) Q116, Q216 ou Q316, conforme o canal, porque nem toda peça tem o nome escrito nela. Confira com lupa a solda dos três pinos.
- **c)** Meça com o multímetro, ainda com a placa desligada. O fio preto fica no pino GND ILHA do canal, sem a garra encostar na peça ao lado do pino, e só a ponta vermelha muda de lugar:

  | Ponta vermelha em | Placa boa | Se der diferente |
  |---|---|---|
  | TPx07 | perto de 33 ohm | bem menos: Rx26, Rx27 ou Rx28 em curto. Bem mais: um deles sem solda |
  | TPx03 | de 20 a 32 k | menos de 15 k: Rx38 em curto. Perto de 1 M: Rx35, Rx36 ou Rx37 sem solda |
  | A da saída; depois B | mais de 100 k | menos de 10 k em um deles: solda entre a saída e o terra da ilha |

  Na ilha 3, o ponto 07 não está ao lado do número: é o círculo dourado 3,3 mm à direita e 3,9 mm acima dele, como na etapa 3. Junto do número só há terra, que dá perto de zero.
- **d) Se achou um defeito,** conserte com a placa desligada, meça de novo as três linhas da tabela e volte ao passo 2 do começo da etapa. O teste de partida sozinho não prova este conserto. Se o canal zerar outra vez, não o use.
- **e) Se não achou,** confira, ainda com a placa desligada, se o resistor é mesmo de 470 ohm e se os fios estão firmes. Se um deles estava errado, corrija e volte ao passo 2 do começo da etapa. Se estava tudo certo, faça só o teste de partida, com o conector vazio:
  - **Parou com "Teste, passo 7: o canal X deu avisos errados" (motivo 49):** pode ser mau contato em Qx16. Aperte a parada, desligue os 12 V, espere 15 s, refaça a solda dos três pinos e volte ao passo 2 do começo da etapa, mesmo que o teste passe numa segunda tentativa. Se parar ali outra vez, não use a placa.
  - **Passou: não use este canal.** Há defeitos, como Qx09 em curto, que nem o teste nem estas medidas acham.

Esse aviso não pega tudo: canal que não zera não prova que a corrente está certa. Quem mostra isso é a tensão medida no resistor.

Confira também na tela do osciloscópio:

- duas fases por pulso, uma positiva e uma negativa, com a mesma altura;
- cada fase com 188 a 207 µs (calculado: erro dos optoacopladores; o cristal quase não erra), e as duas quase iguais;
- de 75 a 95 µs entre as fases, pelo mesmo erro;
- 50 ms de um pulso ao seguinte. Com diferença de mais de 1% [P], o relógio não é o do cristal: pare.

**Prove as paradas com pulso na tela, uma de cada vez, a 10 mA:**

| Fazer | Os pulsos somem em |
|---|---|
| Apertar o botão de parada | alguns milésimos de segundo |
| Tocar em "Parar todos" | logo depois do toque |
| Desligar o Bluetooth do celular | até 1,5 s |
| Desligar os 12 V | menos de 1 s [P] |

Depois de cada uma, nada pode voltar sozinho. Depois de desligar os 12 V, recomece do passo 3 do começo da etapa, com o conector vazio.

**Saída vazia.** Aperte a parada e deixe apertada. Como no passo 4 do começo da etapa, confira as três luzes ARMADO apagadas e TP3 com menos de 0,3 V, espere 15 s e só então tire o resistor. Solte, arme, inicie e suba aos poucos, até 8 mA no máximo: o aplicativo deve mostrar "Eletrodo solto" e zerar o canal. Pela simulação, isso acontece entre 4 e 5 mA. **Se zerar com 3 mA ou menos, pare: é sinal de defeito na placa, e vale a lista acima.** Na tela, a tensão entre A e B não pode passar de 30 V [P]. **Nunca tire nem encaixe o resistor com pulso ativo.**

Repita tudo no canal 2 e depois no canal 3. Antes de passar as garras para outra ilha, desligue os 12 V.

## Etapa 9: comandar pelo PC, se for usar

Só depois das etapas 1 a 8 completas, nos três canais, pelo celular. Até aqui, **nada em J5**.

1. Com os 12 V desligados, prenda no canal 1 os dois fios com o conector vazio e as pontas, como nos passos 1 e 2 da etapa 8. Com a placa ligada só se encaixa o resistor, no passo 4. Ligue o adaptador de **3,3 V** em J5, como em [circuito.md](circuito.md#porta-serial-do-pc-j5). Com esse cabo, meça só com ponta diferencial, ou com osciloscópio a bateria sem cabo USB.
2. Feche o aplicativo do celular. Ligue os 12 V, com o conector vazio, abra o [programa do PC](../../app-pc/README.md#usar) e escolha a porta do adaptador. Compare Entrada, PAR e SAI com o multímetro, como na etapa 6.
3. Escolha a chave, clique em "Comandar por este PC", segure PAREAR por 3 s e faça o teste de partida pelo PC.
4. Ponha o resistor de 470 ohm no canal 1, como nos passos 4 e 5 da etapa 8, e suba até 10 mA.

**Prove as paradas com pulso na tela do osciloscópio, uma de cada vez, a 10 mA:**

| Fazer | Os pulsos somem em |
|---|---|
| Apertar o botão de parada | alguns milésimos de segundo |
| Clicar em PARAR TUDO | logo depois do clique |
| Apertar Esc, com a janela na frente | logo depois da tecla |
| Puxar o USB do adaptador | até 1,5 s |
| Encerrar o programa pelo Gerenciador de Tarefas | até 1,5 s |
| Suspender o computador | até 1,5 s |
| Com o celular no comando, clicar em PARAR TUDO no PC | logo depois do clique |

Depois de cada uma, nada pode voltar sozinho, nem com o cabo de volta, nem com o computador acordado. Se alguma falhar, não use o PC para comandar. Ao terminar, desligue os 12 V e tire o cabo de J5.

## O que este roteiro não prova

- Os tetos de 100 mA e 40 V. A lista do que falta está em "O que falta provar", no [README principal](../../README.md#o-que-falta-provar).
- TP3 e TPx01 com os três canais em pulso. Essa medida continua obrigatória antes de usar os três juntos, como em [circuito.md](circuito.md#controle): abaixo de 4,5 V em TP3, não siga.
- O corte do capacitor, que tem um [programa de bancada](../../firmware/t2/bancada/README.md) próprio, para depois deste roteiro.
- O corte de corrente e o limitador da chave de 5 V.
- Curto na saída, carga aberta no meio do pulso e falhas de peça.
- Aquecimento com a caixa fechada e isolação.
- Funcionamento com capacitor na carga. Ele pede a regra dos 220 ohm de [circuito.md](circuito.md#regra-da-carga-artificial).

Depois daqui vêm os [testes de bancada](regras-do-programa.md#teste-de-bancada-antes-do-primeiro-uso-e-periódico).

## Anotações

Uma tabela por placa. Escreva o número da placa, a data e os instrumentos usados.

| Etapa | Leitura | Esperado | Canal 1 | Canal 2 | Canal 3 |
|---|---|---|---|---|---|
| 1 | resistência TPx01 e GND da ilha | mais de 400 ohm | | | |
| 1 | resistência entre A e B | perto de 100 k | | | |
| 3 | corrente a 24 V | 28 a 38 mA | | | |
| 3 | TPx02 | 7,7 a 8,3 V | | | |
| 3 | TPx04 | 2,45 a 2,55 V | | | |
| 3 | tensão em que a luz apaga | 28,9 a 31,2 V | | | |
| 4 | TPx01 com o conversor | 22 a 27,5 V | | | |
| 7 | TPx01 armada | 22 a 27,5 V | | | |
| 8 | corrente real a 5 mA | 5 mA | | | |
| 8 | corrente real a 10 mA | 10 mA | | | |
| 8 | corrente real a 20 mA | 20 mA | | | |

| Etapa | Leitura do controle | Esperado | Valor |
|---|---|---|---|
| 2 | corrente da fonte | perto de 10 mA | |
| 2 | TP2 | 4,9 a 5,4 V | |
| 2 | TP4 | 3,2 a 3,4 V | |
| 5 | corrente com o Bluetooth ligado | A DEFINIR | |
| 7 | TP3 armada | 4,5 a 5,0 V | |
| 7 | J2, pino 2, menos TP3 | 0,2 a 0,5 V | |
| 7 | correção gravada | A DEFINIR | |
