# Placa FES T3: estimulador elétrico de 3 canais isolados, com leitura do músculo

> **Somente bancada, com carga artificial (resistores, no lugar de uma pessoa). Não ligar em pessoas, nem só para ler o músculo.** Prender os fios em alguém já é ligar a placa numa pessoa.
>
> A T3 só existe no computador. Nada foi fabricado nem medido: todos os números abaixo são de desenho, cálculo ou simulação, e o leitor nunca viu o sinal de um músculo de verdade. Não é um produto médico e não tem certificação.
>
> O processador da placa, o STM32, vem sem programa. O [firmware](firmware/t3), o [aplicativo](app-android) e o [programa do PC](app-pc) estão aqui, mas nunca foram usados com uma placa de verdade.
>
> Antes de energizar, leia as [notas do circuito](hardware/placa-t3/circuito.md) e os [testes de bancada](hardware/placa-t2/regras-do-programa.md). **Só energize seguindo a [primeira energização](hardware/placa-t2/primeira-energizacao.md), etapa por etapa, com a [tabela de diferenças da T3](hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) ao lado.** Esse roteiro nunca foi executado, e os testes ainda têm valores em aberto.

![Placa T3 em 3D](hardware/placa-t3/imagens/3d.png)

Imagem gerada no computador. Os bornes azuis partem de um modelo 3D do [SnapMagic](https://www.snapeda.com/). Os três conversores pretos, o módulo Bluetooth e o botão PAREAR são blocos simplificados.

FES é a sigla em inglês de estimulação elétrica funcional: pulsos de corrente que fazem um músculo contrair. A T3 manda esses pulsos por três canais isolados entre si. Em cada canal ela também lê o sinal elétrico do músculo, e a contração pode começar quando a pessoa faz força. A versão anterior, a [T2](PLACA-T2.md), não lê o músculo. As duas estão aqui, e **a primeira a montar é a T2**: veja [Qual placa fazer primeiro](#qual-placa-fazer-primeiro).

Onde este texto fala da pessoa, é o que o programa espera, não uma instrução de uso.

- [Topologia](#topologia)
- [Leitura do músculo](#leitura-do-músculo)
- [Controle de corrente](#controle-de-corrente)
- [Ligação na bancada](#ligação-na-bancada)
- [O que ajuda a montar certo](#o-que-ajuda-a-montar-certo)
- [Processo de desenvolvimento](#processo-de-desenvolvimento)
- [Arquivos de fabricação](#arquivos-de-fabricação)
- [Fonte de 12 V](#fonte-de-12-v)
- [Programas, protocolo e placas](#programas-protocolo-e-placas)
- [Qual placa fazer primeiro](#qual-placa-fazer-primeiro)
- [O que falta provar](#o-que-falta-provar)
- [Cuidados na bancada](#cuidados-na-bancada)
- [Licença](#licença)

## Topologia

Uma parte de controle manda em três ilhas. Cada ilha é um estimulador com energia, limites e leitor próprios. Nenhum fio de cobre liga uma ilha à outra nem ao controle.

![Diagrama: a fonte e o controle à esquerda e três ilhas isoladas à direita, cada uma com um leitor do músculo e os fios A, B e R](imagens/topologia-t3.png)

Em verde estão o leitor do músculo, que é a novidade da T3, e os sinais que voltam das ilhas. Em azul, as mensagens e ordens por fio ou rádio. O amarelo é a barreira: só passam o conversor isolado e seis sinais por luz em cada canal. O leitor não abriu passagem nova: quando não há pulso, ele usa a luz do SATUROU, o aviso de que a corrente pedida não saiu no pulso.

### Energia

1. A fonte externa de 12 V entra no borne J1. É uma [fonte de classe médica](#fonte-de-12-v), a Mean Well GSM25B12-P1J. O aparelho não liga direto na tomada. A entrada tem fusível de 1,5 A e um diodo: com os fios trocados, a placa não deve ligar. O TPS54202 baixa para 5,17 V.
2. Os 5 V das ilhas passam pelo botão de parada e por uma chave. Ela só conduz com o botão de parada sem apertar, depois da ordem de armar, que libera as ilhas, e enquanto o programa repetir um sinal sem parar.
3. Em cada ilha, um conversor isolado H0524S-2WR2 leva os 5 V a cerca de 24 V. O leitor do músculo tira daí uma alimentação só dele, de 8,2 V.

### Dentro de cada ilha

![Forma do pulso: duas fases iguais e opostas](imagens/pulso.png)

- Uma ponte inverte o sentido da corrente. O programa pede duas fases iguais e opostas, para quase não sobrar carga elétrica. Os optoacopladores podem mudar a largura de cada fase em alguns microssegundos.
- Dois limitadores seguram a corrente perto de 68 mA. Capacitores em série bloqueiam corrente contínua.
- Cinco cortes travam a ilha sem depender do programa: tensão alta, desequilíbrio de carga elétrica, corrente acima do pedido, fase longa e repetição alta. O corte de corrente é lento: com pedido alto, de 40 a 50 mA, ele pode não agir, e quem segura são os limitadores. O teste de partida, que o programa exige antes de armar, não percebe se os cortes de tensão, de carga elétrica ou de corrente estiverem mortos.
- Seis optoacopladores LTV-817S fazem a conversa: três levam ordens e três trazem avisos. Um deles, o SATUROU, traz também o sinal do músculo.

O programa nunca pulsa dois canais ao mesmo tempo. O circuito não impede isso: depende do programa.

Os tetos de engenharia, por canal, são 100 mA e 40 V entre os eletrodos. Eles não são valores de tratamento, e [ainda não estão provados](#o-que-falta-provar).

### Isolação

A placa tem quatro regiões separadas. As faixas amarelas não têm cobre em nenhuma camada. O leitor do músculo fica dentro da ilha do canal dele.

<img src="imagens/isolamento-t3.png" width="620" alt="Placa T3 com o controle e as três ilhas marcados, separados por faixas sem cobre, e o leitor do músculo dentro de cada ilha">

| O que atravessa | Peça | Isolação declarada |
|---|---|---|
| Energia, uma por canal | H0524S-2WR2 | 6 kV em corrente contínua |
| Sinais, seis por canal | LTV-817S | 5 kV |

No desenho, o cobre de regiões diferentes fica a 8,0 mm ou mais, na mesma camada. A exceção é cada conversor: 6,02 mm em linha reta entre os pinos 2 e 5, e 7,07 mm entre o pino 2 e o terra da ilha. Um rasgo na placa alonga o caminho pela superfície para cerca de 11,2 mm no primeiro caso e 9,6 mm no segundo. O corpo do optoacoplador e o do conversor podem ter um caminho menor que esses. São medidas do arquivo, **não um ensaio de isolação**.

O fio R também faz parte da ilha. **Ligar o R de um canal no R de outro junta as duas ilhas e anula a isolação.**

### Por que esta topologia

As ilhas sem processador vêm da T2, escolhida numa [comparação de custo e isolação](PLACA-T2.md#por-que-esta-topologia): US$ 33 estimados por placa, contra US$ 103 do projeto anterior. Havia uma opção de US$ 16, sem isolação entre os canais. Manter os canais isolados foi uma decisão do projeto. A T3 custa mais que a T2, e falta o orçamento completo dela.

## Leitura do músculo

Um músculo que faz força gera na pele um sinal elétrico muito pequeno, de milionésimos de volt (µV). A T3 amplia esse sinal, mede o tamanho dele e usa a medida para uma coisa só: saber quando começar uma contração. **O esforço nunca muda a corrente.**

As figuras desta parte são desenhos ou simulações, com sinais inventados no computador. Nenhum músculo foi medido.

### Os três fios

![À esquerda, a contração: a corrente passa entre os eletrodos A e B e o fio R fica de fora. À direita, a escuta: o sinal do músculo sobe por A e B, e R devolve o zumbido invertido](imagens/leitura-fios.png)

- **A e B** são os dois eletrodos do choque. A leitura usa os mesmos dois, mas nunca durante um pulso: o circuito separa o leitor do aviso SATUROU enquanto há pulso, e o programa só lê com os três canais parados.
- **R** é o fio novo, a referência. A placa pega o que chega igual em A e em B, que é quase todo zumbido da rede elétrica, inverte e devolve por R. Sobra menos zumbido para tirar.
- **R quase não leva corrente no choque.** Na simulação passam por ele pontas de até 0,9 mA, por menos de 0,3 µs. Com um cabo de 500 pF, a corrente que enche o próprio cabo pode chegar a 30 mA, por cerca de 1 µs.

### O caminho do sinal

![O caminho do sinal em blocos e três gráficos: o que chega pelos fios, o sinal sem o zumbido e a força do músculo passando do ponto de disparo](imagens/leitura-caminho.png)

- **Na ilha,** um amplificador quádruplo, o OPA4991, compara A com B. O que é igual nos dois quase some. A diferença sai ampliada 930 vezes, na faixa de cerca de 22 a 384 Hz.
- **Na barreira,** o sinal passa por luz, no mesmo optoacoplador do aviso SATUROU.
- **No STM32,** o programa lê cada canal 1.200 vezes por segundo e tira o que se repete a cada volta da rede elétrica. Só serve para rede de 60 Hz. A cada 50 ms ele calcula a força do sinal nos últimos 0,3 s, sem os dois pedaços mais fortes. Assim, batida do coração e tranco no fio contam pouco.

O zumbido da rede pode ser bem maior que o sinal. Quando ele passa de 200 µV (valor eficaz, uma espécie de média: no gráfico seriam pontas de uns 280 µV), a placa entende que há um fio ou eletrodo solto, avisa e não começa a contração. Esse limite é uma proposta, **A DEFINIR** na bancada.

### Depois do choque, ela espera

![Gráfico: depois do último choque, a sobra na leitura cai abaixo de 5 µV em cerca de um quarto de segundo, e a placa só começa a ler aos 500 ms](imagens/leitura-espera.png)

O choque deixa no leitor uma sobra bem maior que o sinal do músculo. Na simulação ela cai abaixo de 5 µV em cerca de um quarto de segundo. Quando sobra mais tensão nos capacitores da saída, a leitura demora perto de meio segundo para voltar ao normal, e é esse o tempo que o programa espera. Com um eletrodo de verdade pode demorar mais: falta medir.

### Como ela aprende o sinal de cada pessoa

![Gráfico: três esforços no aprendizado, o ponto de disparo entre o repouso e o esforço, e uma escuta em que a força começa uma contração](firmware/t3/imagens/aprendizado.png)

- **Aprender, sem choque.** A pessoa relaxa e faz força três vezes, com a placa contando o tempo. Leva de 31 a 45 s.
- **Achar o ponto de disparo.** É a força de sinal que vai começar a contração. Ele fica entre o repouso e o esforço, no meio do caminho em proporção: com 2 µV no repouso e 18 µV no esforço, dá 6 µV. Se o esforço não chega a 1,5 vez o repouso, a placa diz que o sinal não deu, e a contração segue por toque.
- **Experimentar, sem choque.** A pessoa faz força, e a placa só responde se passou do ponto.

### Na tela do celular

![Quatro telas do aplicativo: aprendendo, aprendeu, escutando com a barra perto do ponto de disparo, e contraindo](imagens/leitura-celular.png)

O programa do PC tem as mesmas etapas. Com uma placa de verdade, no celular ou no PC, quem faz o papel do músculo é um gerador de sinal, nunca uma pessoa. O ensaio com o gerador ainda não foi escrito. Nas duas telas valem sempre estas regras:

- Um toque abre uma escuta de 3 a 20 s, e uma escuta começa no máximo **uma** contração. Nada reabre sozinho.
- O músculo tem de relaxar antes de a força valer.
- O esforço nunca muda a corrente escolhida. Ela nunca sobe sozinha. Pode baixar ou zerar sozinha: se faltar tensão, se um eletrodo soltar ou se a contração acabar antes de a corrente chegar ao valor pedido.
- Sem força bastante, o tempo acaba e nada acontece.
- A contração por toque continua funcionando, sem depender da leitura.
- A placa não guarda nada da pessoa: o ponto de disparo fica no celular ou no PC.

Dá para ver a leitura funcionando sem placa nenhuma, com sinais inventados: o [aplicativo](app-android/README.md) tem uma demonstração, e o [programa do PC](app-pc/README.md) abre uma T3 simulada.

### O que a leitura não garante

- **Só viu sinais inventados.** Nas pessoas de mentira que passaram no aprendizado, ela percebeu 7.130 de 7.754 esforços (92%). A demora foi de meio segundo na metade dos casos e de até 1,1 s em nove de cada dez. Ela disparou sem força em 5 de 5.864 escutas de 10 s; com coração forte e fio balançando, em 28 de 1.890.
- **Espasmo conta como força.** A placa mede só o tamanho do sinal: não sabe se a pessoa quis, nem se o músculo é o certo ou o vizinho.
- **Não está provado que ajude mais.** [O maior estudo encontrado](https://pmc.ncbi.nlm.nih.gov/articles/PMC5048487/) não viu diferença entre o choque disparado pelo músculo e o comum.

O circuito, com o nome de cada peça, está nas [notas da T3](hardware/placa-t3/circuito.md#como-lê). As regras do aprendizado e as fontes delas estão no [programa da T3](firmware/t3/README.md#como-a-placa-aprende).

## Controle de corrente

Quem escolhe a corrente é o celular, ou o PC na bancada. Quem a mantém é um circuito dentro de cada ilha, sem ajuda do programa durante o pulso. Se a resistência da carga muda, o circuito ajusta a tensão na carga para a corrente ficar perto da pedida, até onde os 24 V da ilha alcançam.

O circuito que dosa e corta a corrente é igual ao da T2, peça por peça: só mudaram dois resistores do aviso SATUROU. Os números são de cálculo e de simulação da T3. **Nada foi medido.**

### O caminho do pedido

![Diagrama do controle de corrente: o pedido sai do celular, passa pelo STM32 e pela barreira e chega ao comparador, que ajusta o transistor até o resistor de medida dar o valor certo](imagens/corrente-malha.png)

O x é o número do canal: Qx14 é Q114, Q214 ou Q314.

1. O celular, ou o PC, manda o pedido em mA. O STM32 não aceita mais de 50 mA. Quando o pedido aumenta, a corrente sobe no máximo 5 mA por segundo; quando diminui, vale na hora, e a corrente acompanha em cerca de um décimo de segundo. Depois, a cada ciclo de estímulo, a corrente volta ao valor pedido no tempo da rampa do programa, que pode ser zero.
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

Na simulação, com peças de valor exato e carga de 100 ohm, a corrente fica a até cerca de 1,3 mA do pedido entre 10 e 50 mA. Com 50 mA, por exemplo, sairiam uns 48,7 mA. **Em pedidos pequenos sai mais do que o pedido:** com 5 mA, cerca de 6,5 mA; com 1 mA, quase 3 mA. Esses valores contam o caminho inteiro do pedido. As notas do circuito trazem números menores para pedidos pequenos, porque nelas o pedido entra direto na ilha. As tolerâncias das peças não entram nessa conta. Falta medir na placa.

### Até onde a corrente se mantém

![Gráfico da corrente contra a resistência da carga na T3, para pedidos de 10, 20, 30 e 50 mA: cada curva é plana e depois cai](imagens/corrente-carga-t3.png)

Para manter a corrente numa carga maior, é preciso mais tensão, e a ilha só tem 24 V. Uma parte fica no próprio circuito.

| Pedido | Na simulação, mantém a corrente até cerca de |
|---|---|
| 10 mA | 1800 ohm |
| 20 mA | 750 ohm |
| 30 mA | 400 ohm |
| 50 mA | 120 ohm |

A tabela é para 24 V exatos. Essa tensão não é regulada e deve ficar perto de 23 V com os três canais ligados. Aí a corrente começa a cair um pouco antes.

Depois desse ponto a corrente cai, porque os 24 V já estão todos em uso. A placa **não** sobe os 24 V, não alonga os pulsos e não os repete mais vezes para compensar. Quando falta bastante corrente, o aviso SATUROU pode acender. Depois de alguns pulsos com aviso, mesmo que não sejam seguidos, o programa baixa o pedido para um pouco abaixo do maior pedido que tinha passado sem aviso. Ele não mede a corrente, então esse valor ainda pode ser maior do que a carga recebe. Se continuar ruim, ou se nenhum pedido tinha passado sem aviso, zera o canal.

### Quem segura a corrente se algo falhar

![Gráfico no tempo, na T3: com pedido de 20 mA, o transistor entra em curto, a corrente sobe para 67 mA e a trava corta 66 milionésimos de segundo depois](imagens/corrente-defeito-t3.png)

No exemplo, o transistor Qx14 entra em curto no meio do pulso e deixa de dosar a corrente. O limitador alto segura a corrente perto de 67 mA, e a trava desliga a ponte. A carga aqui é quase um curto, de 1 ohm. É um caso em que o corte age rápido; nem sempre é assim, como mostra a tabela.

| Proteção | O que faz | Depende do programa? |
|---|---|---|
| Teto do pedido | não aceita mais de 50 mA | sim |
| Limite do próprio Qx14 | segura perto de 68 mA, mesmo com o comparador travado no máximo | não |
| Limitador alto | segura perto de 68 mA, com referência própria, mesmo com Qx14 em curto | não |
| Corte de corrente | trava a ilha se a corrente passa **bastante** do pedido: pela conta, acima de 27 mA para um pedido de 20, e de 62 mA para um pedido de 50. Quanto maior o pedido, mais demora. Com pedido alto ou carga de resistência maior, pode não agir, e aí só o limitador alto segura | não, mas compara com o pedido: se o programa pedir demais, não age |
| Cortes de fase longa e de repetição | travam a ilha se o pulso dura demais ou se repete demais | não |

### O que este controle não faz

- **A placa não manda a corrente medida para o celular nem para o PC.** O número em mA na tela é um pedido, não uma medida.
- **O aviso SATUROU deixa passar faltas, e em pedidos baixos até faltas grandes.** Na simulação, 20 mA em 900 ohm entregou 17,3 mA sem avisar, e 10 mA em 3000 ohm entregou só 6,3 mA sem avisar. Com 20 mA em 1000 ohm, entregou 16 mA e avisou. Com menos de 7 mA pedidos, o aviso apagado não prova nada; aceso em 5 pulsos, o programa zera o canal.
- **Com o fio R, A ou B no terra da ilha, a corrente deixa de obedecer ao pedido.** Com pouca corrente o aviso SATUROU não acende, e a trava nem sempre corta: quem acha é a medida com a placa desligada. Veja [o que falta provar](#o-que-falta-provar).
- **Os limitadores não provam o teto de 100 mA.** Há defeitos simulados, com um fio da saída em curto, que passam dele por um instante.

Os detalhes, com o nome de cada peça, estão nas [notas do circuito](hardware/placa-t2/circuito.md#ilha), que valem para as duas placas, e no [esquema da T3](hardware/placa-t3/esquema-placa-t3.pdf).

## Ligação na bancada

O desenho mostra a ligação completa, com as três cargas. **Na primeira vez não é assim:** siga a [primeira energização](hardware/placa-t2/primeira-energizacao.md), com as saídas sem carga até a etapa 8 e, nela, um canal por vez. E, toda vez que ligar a placa, faça antes o teste de partida sem carga. A carga entra depois, como no passo 4 da etapa 8: parada apertada, as três luzes ARMADO apagadas, os 5 V das ilhas (ponto TP3) abaixo de 0,3 V, 15 s de espera e a estática do corpo descarregada.

![Fios na bancada, com a placa vista de cima: fonte e botão de parada à esquerda, e uma carga separada em cada canal, com o fio R junto de B](imagens/ligacao-t3.png)

| Borne | O que liga | Cuidado |
|---|---|---|
| J1, à esquerda | Fonte de 12 V: + em cima, − embaixo | J2, logo abaixo, tem um borne igual, e 12 V nele podem estragar os conversores: guie-se pelo + e pelo − escritos ao lado de J1 |
| J2, abaixo de J1 | Dois fios no contato NF do botão de parada: o que conduz com o botão sem apertar e abre quando ele é apertado | Não há lado certo. Fio solto equivale a parar |
| J104, J204 e J304 | A e B: a carga artificial do canal. R: junto de B, num conector de alavanca | De frente para a entrada dos fios, a ordem é sempre A, B, R, da esquerda para a direita |

O bloco escuro maior, junto de cada carga, é outro conector, de 2 vias separadas. **Não use ali o tipo que junta os fios:** ele poria A em curto com B.

O fio R tem regras próprias:

- Com o canal ligado, R fica sempre preso: junto de B ou, com dois resistores em série no lugar da carga, na emenda entre eles. **Na bancada, com resistor, se R soltar nada avisa.**
- Nas medidas com a placa desligada, da etapa 1 da [primeira energização](hardware/placa-t2/primeira-energizacao.md), é o contrário: R fica solto.
- Nunca ligue o R de um canal no R de outro.
- R não é terra: não prenda nele a garra de nenhum instrumento.

A T3 ainda não tem caixa. A [da T2](PLACA-T2.md#caixa) não serve: a placa ficou 8 mm mais comprida, e os bornes de saída, 5 mm mais largos.

## O que ajuda a montar certo

São defesas, não garantia. A montagem só fica provada com a conferência e os ensaios na placa real.

| Erro possível | O que existe contra ele | O que depende de quem monta |
|---|---|---|
| Ligar no borne errado | Função de cada borne escrita na placa. Os de saída têm três vias; J1 e J2, duas | J1 e J2 são iguais, e os três de saída também: **nada impede a troca** |
| Inverter os 12 V | Diodo na entrada | Conferir + e − antes de ligar |
| Fio R, A ou B em curto com a ilha | O cobre de R fica a 1 mm ou mais das outras redes na mesma camada, menos no capacitor que o alimenta | Com a placa desligada e R solto, medir em cada canal, sempre na ilha do mesmo canal. R contra A, B, terra, 8 V e 24 V: tudo aberto. A e B contra o terra e contra os 24 V: mais de 40 k. **Se não der isso, não ligue:** o teste de partida não acha R no terra e pode não achar A ou B no terra |
| Peça girada na montagem da JLCPCB, a fábrica que faz a placa e solda as peças | Giros tirados da mesma regra da T2, que foi vista no visualizador deles | Os arquivos da T3 **ainda não foram vistos ali**: conferir a lista inteira na confirmação do pedido |
| Peça de outra marca | Código exato na lista | Não aceitar troca do conversor, do CJ431, do OPA4991 nem dos zeners da leitura |
| Parafuso de metal na barreira | Aviso na placa | Usar só pinos de plástico nos quatro furos |
| Canal, leitor ou botão com defeito | Teste de partida, que o programa exige antes de armar. Ele inclui apertar a parada e prova a peça que separa o leitor do aviso SATUROU | Fazer o teste sem carga e com R junto de B. Ele não percebe tudo: veja [Dentro de cada ilha](#dentro-de-cada-ilha) |

## Processo de desenvolvimento

1. **Requisitos.** Três canais isolados, Bluetooth, parada física que não depende do celular e limites também por circuito, não só pelo programa.
2. **Placa T2.** Um projeto anterior, com um processador em cada ilha, custaria cerca de US$ 103 por placa. A T2 saiu da comparação de seis opções. Dela vêm o circuito do choque, a isolação, o programa do STM32, o aplicativo e o programa do PC. O histórico está na [página dela](PLACA-T2.md#processo-de-desenvolvimento).
3. **Placa T3.** Em 24/12/2026 entrou um leitor de músculo em cada canal: 50 peças a mais por canal, um terceiro fio em cada saída e 8 mm a mais de placa. Esquema e placa no KiCad 10, em quatro camadas, com peças só na frente. As regras elétricas não dão avisos e as da placa não acham problemas. As 393 redes conferem com uma lista de ligações escrita à parte.
4. **Simulação.** O leitor, o choque e os defeitos foram simulados, e a T2 passou pelas contas que também servem para ela, para comparar. O resumo está na tabela abaixo.
5. **Revisão.** Inteligências artificiais que não participaram do desenho tentaram derrubar o circuito, a placa e os textos, e os [erros confirmados](hardware/placa-t3/README.md#conferido) foram corrigidos. **Nenhuma pessoa conferiu ainda.**
6. **Programas.** O da placa aprende o sinal de cada pessoa e espera o esforço. O aplicativo e o programa do PC ganharam as telas da leitura. Tudo isso só rodou no computador, com a placa simulada e sinais inventados.
7. **Próximo passo.** Montar a T2, medir um canal com carga artificial e só depois os outros. A T3 vem depois.

| Simulação da T3 | Resultado |
|---|---|
| Os mesmos 216 pulsos na T2 e na T3 | nenhum corte indevido; a corrente de cada fase muda no máximo 0,63 mA de uma placa para a outra; até 25,9 V entre A e B na T3 e 26,1 V na T2 |
| Uma peça da leitura estragada ou uma solda no fio R, 1.424 casos | até 54,5 mA e 25,5 V entre A e B. Com outras cargas, R no terra chega a 68 mA |
| Uma peça que veio da T2 estragada, 4.208 casos | até 68 mA e 26,3 V entre A e B. No pior instante achado, com a ilha em 29,9 V, 33,6 V |
| Carga que se solta no meio do pulso | **não foi simulada na T3** |

| Frente | Verso |
|---|---|
| ![Frente da placa T3](hardware/placa-t3/imagens/frente.png) | ![Verso da placa T3, com o QR que leva a este projeto, o nome do projeto e o do autor](hardware/placa-t3/imagens/verso.png) |

## Arquivos de fabricação

Os da T3 estão em [hardware/placa-t3/fabricacao](hardware/placa-t3/fabricacao):

| Arquivo | Para quê |
|---|---|
| `LEIA-ME.txt` | cuidados do pedido, da montagem e das primeiras medidas. **Leia antes** |
| `gerber.zip` | fabricar a placa |
| `BOM.xlsx` | lista de peças que a JLCPCB monta |
| `CPL.xlsx` | posição e giro de cada peça |
| `itens-manuais.xlsx` | peças soldadas à mão |
| `desenhos/montagem.pdf` | onde fica cada peça e o pino 1 de cada integrado |

> **As pastas `jlcpcb` e `lcsc`, na raiz, são da T2.** O pedido dela está em [Arquivos de fabricação da T2](PLACA-T2.md#arquivos-de-fabricação). Não misture os arquivos das duas placas.

### Pedido da T3 na JLCPCB

1. Envie `gerber.zip`: 4 camadas, 1,6 mm, 100 x 108 mm, cobre de 1 oz fora e 0,5 oz dentro. Há três rasgos e um recorte na borda, com corte fresado. Escolha vias cobertas (Plugged ou Tented), máscara verde ou outra cor escura e tinta branca, para o QR do verso poder ser lido. Peça a conferência do arquivo de produção (Confirm Production file) e, antes de aprovar, veja se as vias ficaram cobertas e as ilhas de solda, limpas.
2. Escolha a montagem só na frente (Top Side) e envie `BOM.xlsx` e `CPL.xlsx`.
3. O serviço Economic não monta o módulo Bluetooth U6. Nesse caso, siga sem ele e solde à mão. O serviço Standard monta, custa mais e acrescenta trilhos de 5 mm em dois lados.
4. Peça a confirmação de posicionamento (Confirm Parts Placement) e marque "Do not confirm automatically". Responda em até 72 horas. **Os arquivos da T3 ainda não foram vistos no site:** confira a lista inteira do `LEIA-ME.txt`, a começar pelo pino 1 de U5, UM101, UM201 e UM301 e pelo catodo de DM103, DM203 e DM303.

Com mais de 100 mm de um lado, a placa sai da promoção do site. Em 24/12/2026, cinco placas sem montagem custavam US$ 31,70, contra US$ 8,00 da T2, sem frete nem imposto. Falta o orçamento da montagem.

Não troque estas peças por parecidas:

- CJ431 (C3113): o CD431 tem outra ordem de pinos.
- Conversor YLPTEC H0524S-2WR2 (C7468875): o H0524S-2W da marca rlt (C20598679) tem os pinos 1 e 2 invertidos e só aceita 1 uF na saída.
- Amplificador OPA4991IPWR (C2873620), em UM101, UM201 e UM301: outro muda o ruído e a corrente de entrada, e as contas da leitura teriam de ser refeitas.
- Zeners da leitura: DM103, DM203 e DM303 são de 27 V (C2993022); DM104, DM204 e DM304, de 8,2 V (C523832). Nunca ponha um no lugar do outro.

### Peças soldadas à mão

- Bornes, com a entrada do fio para fora da placa: J1 e J2 de duas vias (C474881); J104, J204 e J304 de **três** vias (C474882).
- Conversores U101, U201 e U301: pino 1 no contato quadrado (a ilha de solda quadrada). **Solde por último**, um de cada vez, na etapa 4 da [primeira energização](hardware/placa-t2/primeira-energizacao.md).
- Módulo U6: antena para fora, sobre o recorte da borda. Se for soldado à mão, solde depois da etapa 2 da primeira energização e repita essa etapa.
- Barra J3, para gravar o programa: solde antes da etapa 1.
- Barra J5, do PC, e pinos soltos, para medir. A placa funciona sem eles, mas a primeira energização precisa dos pinos de medir: solde-os antes da etapa 1. J105 e J205 ficam a 0,33 mm do conversor: solde com a base de plástico reta, paralela à borda.

Compre pela `itens-manuais.xlsx`, que traz o código de cada peça soldada à mão na LCSC, a loja de peças. A lista da pasta `lcsc` é da T2 e não traz os bornes de três vias. Também é preciso, por placa:

- 1 [fonte de 12 V](#fonte-de-12-v) Mean Well GSM25B12-P1J, ligada em J1, com cabo de tomada e adaptador para fios.
- 1 [botão de parada](mecanica/caixa-t2/README.md#botão-de-parada) Metaltex P20AKR-R-1B, com o bloco de contato trocado pelo M20-1B/D, ligado em J2. Sem ele, as ilhas não ligam.
- 3 conectores de alavanca de 3 entradas, do tipo comum, que junta todos os fios: um por canal, para juntar R com B.
- 3 conectores de 2 vias separadas, um por canal, para prender a carga. **Não podem ser do tipo que junta os fios.**
- 4 pinos de plástico de 3 mm para os furos H1 a H4. **Nunca use metal**: os furos ficam nas faixas de isolação.
- 4 pés de silicone adesivos, com até 6 mm de diâmetro e 5 mm ou mais de altura, nos círculos PE do verso.

Para a primeira energização é preciso mais, como uma fonte de bancada com limite de corrente, instrumentos e resistores de teste: veja [Material](hardware/placa-t2/primeira-energizacao.md#material).

Preços e estoques mudam: confira antes de comprar.

## Fonte de 12 V

Mean Well **GSM25B12-P1J**, escolhida pelo [catálogo](https://www.meanwell.com/Upload/PDF/GSM25B/GSM25B-SPEC.PDF). Ainda não foi testada com nenhuma das placas.

- **Saída:** 12 V ± 3 % (11,64 a 12,36 V) e 2,08 A. A placa pede até cerca de 0,9 A (calculado, com a chave das ilhas no limite dela).
- **Isolação, pelo catálogo:** Classe II, sem pino de terra, dois meios de proteção do paciente (2 × MOPP) e corrente de toque abaixo de 50 µA. Isso vale para a fonte e **não torna o aparelho um equipamento médico**.
- **Cabo de tomada:** a entrada é IEC 320-C8, o "oitinho". O cabo é vendido à parte e precisa ter plugue brasileiro.
- **Ligação em J1:** a saída é um plugue de 5,5 × 2,1 mm. Use um adaptador fêmea com dois fios. Antes de ligar na placa, confira com o multímetro qual fio é o + e se a tensão está entre 11,6 e 12,4 V.
- **Risco que continua:** com defeito, a fonte pode passar de 12 V e só se desligar entre 12,6 e 17,2 V. A proteção D2 é de 15 V e pode esquentar nesse caso. O conversor de 5 V aceita até 28 V.
- **Não use no lugar dela:** fonte comum de 12 V, sem isolação médica declarada, nem um pack de lítio de 4 células ligado direto, que chega a 16,8 V.

A primeira energização não usa esta fonte: usa uma fonte de bancada com limite de corrente.

## Programas, protocolo e placas

| Pasta | O que é |
|---|---|
| [firmware/t3](firmware/t3) | programa da T3: o da T2 mais a leitura do músculo. **Não grave na T2** |
| [firmware/t2](firmware/t2) | programa da T2, para o STM32F030C8T6, em C, com placa simulada, defeitos provocados e emulador do processador. O da T3 é compilado junto com esta pasta |
| [app-android](app-android) | aplicativo em Kotlin para Android 12 ou mais novo. Serve para as duas placas |
| [app-pc](app-pc) | programa do PC, em Rust, para Windows: mostra os dados e comanda a placa pelo cabo, só na bancada. Serve para as duas placas |
| [programas](programas) | 15 programas copiados de estudos publicados, cada um com um desenho da posição dos eletrodos. O aplicativo e o PC leem os números daqui |
| [protocolo](protocolo) | mensagens entre a placa e quem comanda, o aplicativo ou o PC, versão 1 |
| [hardware/placa-t3](hardware/placa-t3) | a T3: esquema e layout em KiCad 10, notas do circuito e arquivos de fabricação. Para ligar e testar, os guias são os da T2: leia antes a [tabela de diferenças](hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) |
| [hardware/placa-t2](hardware/placa-t2) | a T2: esquema e layout em KiCad 10, notas do circuito, primeira energização e testes de bancada |
| [mecanica/caixa-t2](mecanica/caixa-t2) | caixa da T2, para impressora 3D, e o botão de parada |

O celular e a placa conversam por Bluetooth com mensagens assinadas por uma chave própria de cada aparelho. O PC usa o cabo em J5, com a mesma chave e as mesmas travas. Só um comanda por vez, mas a ordem de parar vale sempre pelo cabo, mesmo sem chave. Sem ouvir por 1,5 s quem está no comando, a placa para. Nada volta sozinho depois de parada, falha ou queda. As mensagens mudaram em 23/12/2026: placa, aplicativo e programa do PC precisam ser todos desta data ou mais novos. A leitura do músculo só entrou nelas em 25/12/2026: para usá-la, os três precisam ser dessa outra data ou mais novos.

No aplicativo e no PC, cada canal tem uma barra deslizante de corrente, de 0 a 50 mA. Para cima, a corrente vai atrás aos poucos, no máximo 5 mA por segundo e só durante a contração. Para baixo, muda na hora. As contrações podem se repetir sozinhas, vir uma a cada toque da pessoa ou, na T3, uma a cada toque seguido de esforço.

Os programas são registros de estudos publicados, **não recomendações de tratamento**. Eles foram conferidos duas vezes por inteligência artificial e ainda por nenhuma pessoa. [Veja a lista com os desenhos](programas/LISTA.md). Alguns comentários do código citam a pasta `docs`, que não está publicada.

## Qual placa fazer primeiro

**A T2.** Ela é mais simples, foi mais conferida, tem um guia próprio de primeira energização e uma caixa desenhada. O que a bancada mostrar nela ajuda na T3, porque o circuito do choque é o mesmo, mas não dispensa os ensaios na T3: as ilhas dela foram desenhadas de novo. Quem for direto para a T3 deve montar poucas: nada nela foi provado em peça real.

| | T2 | T3 |
|---|---|---|
| Leitura do músculo | não tem | uma por canal |
| Tamanho | 100 x 100 mm | 100 x 108 mm |
| Borne de cada canal | 2 vias: A e B | 3 vias: A, B e R |
| Peças por placa | 623 | 773 |
| Cinco placas em 24/12/2026, sem montagem, frete nem imposto | US$ 8,00 | US$ 31,70 |
| Arquivos vistos no site da JLCPCB | sim, em 22/12/2026 | ainda não |
| Caixa | [desenhada, ainda não impressa e com medidas a definir](mecanica/caixa-t2/README.md) | ainda não tem, e a da T2 não serve |
| Primeira energização | [guia próprio](hardware/placa-t2/primeira-energizacao.md) | o guia da T2, com uma [tabela de diferenças](hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) |

Para a T3, leia nesta ordem: a [página da placa](hardware/placa-t3/README.md), o [circuito](hardware/placa-t3/circuito.md) e o [programa](firmware/t3/README.md). Para a T2, comece pela [página dela](PLACA-T2.md).

## O que falta provar

### Nas duas placas

- **O teto estrito ainda está em aberto.** Com um fio da saída em curto com o terra ou a alimentação da ilha, a simulação da T2 ainda mostra uma ponta muito curta de até 106 mA, acima do teto de 100 mA. O valor depende do cabo e da placa.
- **Solda entre A ou B e o terra da ilha tira o controle da corrente.** Na simulação das duas placas, com 2 mA pedidos, uma das fases sai com 30 a 68 mA. Com até 4 mA pedidos o aviso SATUROU não acende, a trava nem sempre corta, e o teste de partida pode não achar. Quem acha é a medida, com a placa desligada, de A e de B de cada canal contra o terra da ilha do mesmo canal: mais de 100 k na T2 e mais de 40 k na T3. **Com menos, não ligue.** A etapa 1 do guia da T2 ainda não pede essa medida: faça junto com as outras.
- **Uma falha só também pode passar de 40 V.** Se o resistor R186 ou R187, ou o equivalente dos canais 2 e 3, abrir, desligar a carga no meio do pulso gera uma ponta de 116 V na simulação da T2, e nenhum teste da placa avisa. Mesmo com a placa boa, o teto de 40 V ao abrir a carga ainda precisa ser medido. **Na T3, a carga que se solta no meio do pulso nem foi simulada**, e pode ser pior.
- Duas falhas ao mesmo tempo também podem passar de 40 V: um caso simulado da T2 deu 42 V.
- Isolação, aquecimento com a caixa fechada e corrente real: nada foi ensaiado.
- A fonte e o botão de parada foram escolhidos pelo catálogo. Nenhum dos dois foi testado com a placa.
- O programa que vem de fábrica no módulo Bluetooth (PB-03F) e a homologação do módulo na Anatel não foram confirmados.
- Uso em pessoas é outra etapa, com avaliação de engenharia, clínica e regulatória.

### Só na T3

- **Fio R no terra da ilha tira o controle da corrente.** Na simulação, com 2 mA pedidos, saem de 13 a 68 mA, e nenhum aviso acende com pouca corrente pedida. Se R encosta no terra no meio do pulso, há pontas de até 221 mA, por até 0,14 µs. O teste de partida não acha esse defeito: quem acha é a medida de R, com a placa desligada.
- **Tensão entre R e um eletrodo.** Com uma peça do leitor estragada, pode passar de 40 V, e nada avisa. No pior caso simulado, com a ilha em 29,9 V: com R solto, até 54 V, acima de 40 V por perto de 38 µs; com R preso e um cabo de 500 pF, até 53 V, por cerca de 1 µs.
- **Solda entre os 24 V da ilha e um fio da saída: A, B ou R.** Com a placa parada, passa corrente contínua pela carga: na simulação, cerca de 0,34 mA por A e, por R, de 0,73 mA no começo a 0,45 mA. A trava não interrompe. Quem acha é outra medida com a placa desligada, em cada canal, na ilha do mesmo canal: A e B contra os 24 V, mais de 40 k, e R contra os 24 V, aberto. Com menos, não ligue.
- **A leitura inteira.** Ruído, volta depois do choque e rede elétrica só existem na simulação. Se a interferência do rádio e dos conversores vira sinal falso, nem a simulação mostra. O optoacoplador muda muito de peça para peça, e falta escrever o ensaio de bancada da leitura.

A lista completa da T3 está em [circuito.md](hardware/placa-t3/circuito.md#falta-provar).

## Cuidados na bancada

- **Apoio da placa:** cole os quatro pés de silicone e apoie a placa só em superfície isolante, seca e limpa. **Nunca em metal nem em manta antiestática:** os pinos saem por baixo, e o metal ou a manta juntaria as ilhas.
- **Carga de teste:** todo capacitor precisa de 220 ohm ou mais em série.
- **Uma carga separada para cada canal,** nunca um fio comum entre duas saídas, nem entre os fios R. Os tetos são de cada canal, e o circuito não impede que dois pulsem juntos: quem evita isso é só o programa.
- **Não ligue nem desligue a carga com pulso ativo.** Ao ligar, a simulação da T2 chega a 72 mA mesmo com pedido baixo.
- **Osciloscópio:** meça uma ilha por vez, com ponta diferencial ou osciloscópio a bateria. Nunca ligue as garras de terra em duas ilhas, nem numa ilha e no controle: num osciloscópio comum elas são ligadas entre si e à tomada. Na ilha, a garra vai só no GND da ilha, nunca num fio da saída nem no fio R. Antes disso, tire os cabos de J3 e J5: eles ligam o controle ao computador, e um osciloscópio USB no mesmo computador juntaria os dois terras. Para medir com o PC no comando, com o cabo em J5: só ponta diferencial, ou osciloscópio a bateria sem nenhum cabo USB.
- **Computador:** o gravador (J3) e o adaptador serial (J5) ligam o terra do controle ao computador. Use só na bancada, com adaptador de 3,3 V, e tire o cabo depois. A porta J5 mostra dados e recebe ordens de um PC, com as mesmas travas do celular; o botão de parada continua obrigatório.
- **Parada:** aperte o botão até ele travar; para soltar, gire. Se ele for apertado por menos de 100 ms, as ilhas podem voltar a ligar sozinhas. Quem evita isso é o programa.
- **Sobrecarga parcial:** um defeito que puxe dos 5 V das ilhas uma corrente perto do limite da chave aquece R33 e R34 sem prazo. Só o programa desliga. Esse limite é de pouco mais de 1 A e cai com a placa quente (calculado).
- **Tensão dos conversores:** a primeira energização não faz esta medida. Antes de usar os três canais juntos, com os três em pulso e uma carga separada em cada um, meça TP3, o ponto dos 5 V das ilhas, contra o GND do controle (J9 ou J10), com multímetro a pilha. A regra 6 da [primeira energização](hardware/placa-t2/primeira-energizacao.md) ensina a encostar em TP3 sem juntar dois pontos. Depois meça os 24 V de cada ilha contra o terra dela, um ponto por vez, como nas [notas do circuito](hardware/placa-t2/circuito.md#controle). Com TP3 abaixo de 4,5 V, não siga.

## Licença

[MIT](LICENSE). Ela vale para os textos, as imagens, as placas, a caixa, os arquivos de fabricação, o firmware, o aplicativo e o programa do PC. Você pode usar, mudar e vender, desde que mantenha o aviso de autoria e o texto da licença. Não há garantia de nenhum tipo.

A licença não muda o aviso do começo: as placas são só para bancada, não foram ensaiadas e não têm certificação.

Estas partes são de terceiros e seguem a licença delas:

| Parte | Licença |
|---|---|
| Símbolos e encapsulamentos que vêm do KiCad ou partem dele, em [hardware/placa-t2](hardware/placa-t2) e [hardware/placa-t3](hardware/placa-t3) | [CC BY-SA 4.0, com a exceção do KiCad para projetos](https://www.kicad.org/libraries/license/) |
| Gradle Wrapper: `gradlew`, `gradlew.bat` e `gradle-wrapper.jar`, em [app-android](app-android) | [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0) |

As bibliotecas que o aplicativo e o programa do PC baixam ao compilar não estão aqui e têm as próprias licenças. O aplicativo e o programa já compilados levam essas bibliotecas dentro: quem passar um deles adiante precisa mandar junto os avisos e os textos das licenças delas.
