# Placa T3: a T2 com leitura do músculo

> **Só bancada, com carga artificial. Não ligar em pessoas, nem só para ler o músculo.** Prender os fios em alguém já é ligar a placa numa pessoa. Isso é outra etapa, com avaliação de engenharia, clínica e regulatória.
> Esquema e placa desenhados em 24/12/2026. Nada foi fabricado, encomendado nem medido.

![Placa T3 em 3D](imagens/3d.png)

Imagem gerada no computador. Os bornes azuis partem de um modelo 3D do [SnapMagic](https://www.snapeda.com/). Os três conversores pretos, o módulo Bluetooth e o botão PAREAR são blocos simplificados.

- [circuito.md](circuito.md): o que é novo, como lê o músculo, números da simulação e o que falta provar. **Leia antes de tudo.**
- [esquema-placa-t3.pdf](esquema-placa-t3.pdf): 21 páginas. A folha nova é "5. Leitura do músculo".
- [fes-t3.kicad_pro](fes-t3.kicad_pro): projeto do KiCad 10, com esquema e placa. A folha do leitor é [canal-leitura.kicad_sch](canal-leitura.kicad_sch).
- [fabricacao](fabricacao): `gerber.zip`, `BOM.xlsx` e `CPL.xlsx` para a JLCPCB. Leia antes o [LEIA-ME.txt](fabricacao/LEIA-ME.txt). O que se solda à mão está em [itens-manuais.xlsx](fabricacao/itens-manuais.xlsx).

O resto é o da T2: [circuito](../placa-t2/circuito.md), [regras do programa](../placa-t2/regras-do-programa.md), [primeira energização](../placa-t2/primeira-energizacao.md) e [o que falta provar](../../README.md#o-que-falta-provar). Onde os guias da T2 não servem para a T3, veja a [lista mais abaixo](#diferenças-para-os-guias-da-t2).

## O que muda em relação à T2

| | T2 | T3 |
|---|---|---|
| Tamanho | 100 x 100 mm | 100 x 108 mm |
| Borne de cada canal | 2 vias: A e B | 3 vias: A, B e R |
| Leitura do músculo | não tem | uma por canal, pelos mesmos dois eletrodos do choque, mais o fio R |
| Peças por placa | 623 | 773: 50 novas em cada canal |
| 5 placas no site da JLCPCB, sem montagem, frete nem imposto | US$ 8,00 | US$ 31,70 |

Preços vistos no site em 24/12/2026, sem cópia guardada. A placa encarece porque um lado passa de 100 mm e sai da promoção. O amplificador novo custava US$ 1,19 no mesmo dia, e vão três por placa. Falta o orçamento da montagem.

A T2 não mudou: continua servindo para quem não quer a leitura.

## O que ainda não acompanha a T3

- **Programas na placa de verdade.** O [da placa](../../firmware/t3/README.md), o [aplicativo](../../app-android/README.md#leitura-do-músculo-placa-t3) e o [do PC](../../app-pc/README.md#leitura-do-músculo-placa-t3) já leem o músculo, mas **só rodaram no computador**, com sinais inventados. O ponto de disparo, que é a força do sinal que faz a contração começar, fica no celular ou no PC: a placa não guarda nada da pessoa. O programa da T2 também roda na T3 sem mudança, sem usar a leitura (simulado), com uma ressalva que está em [circuito.md](circuito.md#quando-lê-e-quando-não-lê).
- **Caixa.** A da T2 não serve: a placa ficou 8 mm mais comprida e os bornes de saída, 5 mm mais largos.
- **Primeira energização.** Falta escrever o ensaio da leitura.

## Peças sem troca

As da T2 (conversor YLPTEC H0524S-2WR2 e CJ431) e mais duas:

- **UMx01, OPA4991IPWR, C2873620.** Outro amplificador muda o ruído e a corrente de entrada, e as contas da leitura teriam de ser refeitas.
- **DMx03 e DMx04**, os dois zeners da leitura, só pela mesma tensão. Os dois têm o mesmo corpo e tensões diferentes: não trocar um pelo outro.

## A placa

- 4 camadas, 1,6 mm, peças só em cima. Ilha 3 no alto, controle no meio, ilhas 1 e 2 embaixo. A ilha 2 é cópia da 1.
- O controle é o da T2, só 3 mm mais para baixo. As ilhas foram posicionadas e traçadas de novo.
- Os quatro furos ficam nas faixas de isolação: **só pino de plástico, nunca parafuso de metal.**
- No verso: um QR que leva a este projeto, o nome do projeto e o do autor.

| Frente | Verso |
|---|---|
| ![Frente da placa T3](imagens/frente.png) | ![Verso da placa T3, com o QR que leva a este projeto](imagens/verso.png) |

## Diferenças para os guias da T2

Na [primeira energização](../placa-t2/primeira-energizacao.md) e nas [regras do programa](../placa-t2/regras-do-programa.md):

| Onde | Na T3 |
|---|---|
| Material | mais três conectores de alavanca, do tipo que junta os fios, com 3 entradas: um por canal, para juntar R com B |
| Regras de todas as etapas | só J1 e J2 têm bornes iguais: os de saída têm três vias. Os pinos do guia (J7, J8, Jx05 e Jx06) valem também aqui. A regra de nunca ligar um fio entre duas saídas vale também para os fios R |
| Antes da etapa 1, ao soldar os pinos J105 e J205 | soldar com a base de plástico reta, paralela à borda: o conversor, que só entra na etapa 4, fica a 0,33 mm dela. Uma base torta pode encostar nele |
| Etapa 1, com os olhos | usar o [desenho de montagem](fabricacao/desenhos/montagem.pdf) da T3, não o da T2. Conferir também nele o pino 1 de UM101, UM201 e UM301, que encaixam também ao contrário, e o catodo de DMx01 a DMx04. **Olhar com lupa a solda das duas pontas de CMx09, CMx14, CMx15, RMx25, RMx26, DMx01, DMx02 e DMx03, em cada canal:** elas limitam a tensão entre R e os eletrodos, e nada neste guia mostra uma delas solta. **DMx03 ao contrário deixa passar corrente em R durante o choque, e nada avisa.** Nenhuma medida da etapa 1 mostra isso, porque o capacitor CMx09 separa R do resto da placa |
| Etapa 1, A e B da saída | de 65 a 100 k, conforme o multímetro (conta à mão). Pare abaixo de 50 k |
| Etapa 1, conferência a mais | em cada canal, R contra A, B, GND ILHA, 8 V e 24 V: tudo aberto. **Se R der contato com o terra da ilha, não ligue:** a placa perde o controle da corrente e não avisa |
| Etapa 1, outra conferência a mais | em cada canal, A e B contra 24 V: mais de 40 k (na simulação, de 43 a 311 k). **Com menos, não ligue:** com uma solda ali passa cerca de 0,34 mA pela carga com a placa parada. A trava age, a luz ARMADO apaga e a corrente continua |
| Etapa 1, mais uma conferência | em cada canal, A e B contra GND ILHA: mais de 40 k. O número muda com o multímetro: nas contas, de 44 a 444 k. **Com menos de 40 k, não ligue.** Perto de 100 ohm ou menos, há solda entre o fio do choque e o terra da ilha: a placa perde o controle da corrente, a trava pode não cortar e o teste de partida pode não achar |
| Etapa 3, onde prender o fio dos 24 V | no pino 24V (Jx05), nas três ilhas. Não solde fio em TPx01 |
| Etapa 3, onde medir os 8 V | no pino 8V (Jx06), nas três ilhas. TP302 fica a 0,44 mm de um contato de 24 V: a ponta escapa fácil |
| Etapa 3, limite da fonte | 70 mA, no lugar de 60 mA. Se a fonte limitar antes de a luz apagar, isso não condena o corte: 42 mA em 24 V viram cerca de 60 mA em 32 V |
| Etapa 3, corrente da ilha em 24,0 V | de 31 a 42 mA; na simulação, 36 mA |
| Etapa 3, se a luz ARMADO acender e logo apagar sozinha | meça TPx05. Perto de 24 V, a causa é uma das que o guia lista nele (simulado) |
| Etapa 3, ilha 3, antes de ligar | medir TP301 com TP304 (peça boa: de 1,0 a 1,5 k; pare abaixo de 800 ohm) e TP301 com TP306 (perto de 10 k; pare abaixo de 1 k), em vez de TP301 com TP308. Repetir no passo 5, depois de tirar o fio. Na T3 são esses os pontos perto do pino de 24 V |
| Etapa 3 e regra 7, ilha 3, com os 24 V ligados | a garra dos 24 V fica no pino J305, a 2,7 mm de TP304 e a 2,9 mm de TP306, de centro a centro. Use garra pequena e toda coberta. Encoste a ponta fina em TP304 ou TP306 pelo lado oposto ao do pino J305, sem arrastar. Se a ponta juntar a garra com TP306, os 24 V chegam à porta de Q302, que aguenta 20 V, e o teste de partida não acha Q302 em curto. **Se isso acontecer, confira Q302 como na regra 7 do guia.** Na T3 ele fica 3 mm à direita e 2 mm abaixo de TP306; a peça igual à esquerda é outra |
| Etapas 1, 3 e 8, nota sobre o ponto 07 da ilha 3 | não vale: na T3 todo número está junto do próprio ponto |
| Etapa 5, o programa a gravar | o da T3, `build/stm32/fes_t3.elf`, como em [firmware/t3](../../firmware/t3/README.md#gravar-nunca-feito), no lugar do `fes_t2.elf` do guia. A chave se grava do mesmo jeito. O da T2 também roda na T3 (só simulado), mas não lê o músculo nem testa QMx02, a peça que desliga o leitor do aviso SATUROU durante os pulsos. Vale também ao gravar de novo depois do programa de bancada |
| Da etapa 2 em diante, com a saída vazia | nos três canais, R junto com B, no conector de alavanca do canal. Sem resistor entre A e B. Na etapa 1, e sempre que repetir as medidas dela (regra 7), R fica solto. Cada vez que juntar, com a placa desligada, confira: R contra B, perto de 0 ohm; R contra A, a mesma faixa de A e B da etapa 1 |
| Etapa 8, com o resistor, o de 470 ou o de 47 ohm | R e B continuam no conector deles. Um fio curto sai da terceira entrada desse conector para uma via do conector de 2 vias separadas; o fio de A vai na outra via. O resistor entra só no conector de 2 vias, para você não mexer em R. **Se R soltar, nada avisa** |
| Etapa 8, se o canal zerar com o resistor bem preso | no passo b, procure Qx16 nos arquivos da T3, [fes-t3.kicad_pcb](fes-t3.kicad_pcb) ou o [desenho de montagem](fabricacao/desenhos/montagem.pdf), e não nos da T2: na T3 ele fica em outro lugar, e o nome dele não está escrito na placa. Para A e B contra GND ILHA vale a faixa da etapa 1 desta tabela, não os 100 k do guia. Refazer também as medidas de R da etapa 1: soltar R do conector para medir e juntar R com B de novo antes do teste de partida. Com Qx16 solto, a tela diz "Teste, passo 7: o leitor do músculo do canal X não abriu" (motivo 55), no lugar da frase do guia (motivo 49). Se parar aí, confira Qx16 antes do leitor |
| Regras do programa, quando SATUROU **não** acende | há mais um caso: fio R no terra ou nos 8 V da ilha. Com resistor de até 500 ohm, ele não acendeu em nenhum pedido abaixo de 7 mA, e com 20 mA só em 1 de 12 casos (simulado). Isso é com 100 ohm ou mais entre R e a carga. Com R preso direto em B, como na etapa 8, ou na emenda de dois resistores, SATUROU com R no terra fica apagado até 3 mA, com 4 mA depende da placa, e acende de 4,5 mA em diante. R nos 8 V fica apagado até 10 mA (simulado, 470 ohm). O teste de partida não acha R no terra; R nos 8 V ele acha no passo 6, com R junto de B no conector vazio. **Quem acha os dois é a medida de R da etapa 1** |
| Regras do programa, ensaio de Dx12 com 45 V | usar **2,2 kohm, 2 W** no lugar de 10 kohm. Peça boa: de 34 a 38 V. Aberta: perto de 43 V. Em curto: perto de 0 V |
| TPx10, o ponto novo | medir contra TPx09 do mesmo canal, que é o terra da ilha. Parado, dá perto de 2,5 V |
| TPx03, TPx08 e TPx10 | só com ponta fina, e nunca com pulsos. Nas ilhas 1 e 2 há cobre do choque a cerca de meio milímetro desses três; na ilha 3, a 0,7 mm de TP310, e 24 V a 0,9 mm de TP308 |
| Terra das ilhas: TP109, TP209 e TP309 | prender a garra só com a placa desligada e olhar se ela não encosta na peça ao lado do pino. Nas ilhas 1 e 2 são C108 e C208 (VREF), a 0,85 mm, e não R127 e R227. Na ilha 3 é D312, como na T2: fica a 0,6 mm e é cobre do choque |

As faixas novas são de simulação ou de conta, como as da T2.

## Conferido

- Regras elétricas do KiCad: 0 avisos. Ligações do desenho contra uma lista escrita à parte: 393 redes, 0 diferenças.
- Regras da placa, com distância pela superfície: 0 problemas, 0 ligações faltando, 0 diferenças para o esquema.
- Isolação no desenho: 8,0 mm ou mais de cobre a cobre na mesma camada entre o controle e as ilhas, e entre as ilhas. A exceção é cada conversor: 6,02 mm em linha reta entre os pinos 2 e 5, e 7,07 mm entre o pino 2 e o terra da ilha. Nos dois casos um rasgo na placa alonga o caminho pela superfície: cerca de 11,2 mm no primeiro e cerca de 9,6 mm no segundo. É distância no desenho, não ensaio de isolação.
- O cobre do fio R fica a 1 mm ou mais de qualquer outra rede, na mesma camada. A exceção é o outro lado do próprio capacitor que o alimenta, CMx09.
- Pinos do OPA4991 conferidos na folha de dados e no símbolo da peça na página da JLCPCB. Giro na montagem tirado do desenho da mesma página, ainda não visto no visualizador do site.
- QR lido por um leitor independente em fotos simuladas do verso: 13 de 60 no teste difícil e 20 de 32 no outro. A T2 dá 15 de 60 e 21 de 32 nos mesmos testes.
- Simulação do leitor, do choque e de defeitos: resultados em [circuito.md](circuito.md#números). Os programas da simulação não estão publicados.

**Revisão, ainda sem nenhuma pessoa.** Inteligências artificiais que não participaram do desenho tentaram derrubar o circuito, a placa e os textos, e outras conferiram cada achado. O que mudou por causa delas:

- com um opto forte, o sinal do músculo podia não chegar ao STM32: resistor do lado do controle trocado e contas refeitas;
- os dois amplificadores da entrada estavam quase sem folga para não oscilar: entraram CMx11 e CMx12;
- com o fio R solto, a tensão entre ele e um eletrodo passava de 40 V: entrou um grampo (DMx01 a DMx03). Depois acharam que a capacidade do cabo atrasava o grampo: entraram CMx14 e CMx15;
- uma peça nova em curto enfraquecia dois cortes da ilha: entraram RMx22 e RMx27;
- um curto no amplificador podia derrubar os 8 V da ilha e esconder o aviso de eletrodo solto: o amplificador ganhou alimentação própria (RMx21 e DMx04);
- a luz do opto de SATUROU chegava perto de 6 V ao contrário, o limite da folha: CMx06 mudou de lugar, sem peça nova;
- números de pontos de medição junto do ponto errado, pontos colados e marcas de pino 1 escondidas: placa refeita;
- na última conferência, já com essas mudanças: o reforço das vias de 5 V do controle tinha se perdido, porque a lista de trilhas estava com a numeração antiga das redes. O reforço voltou, igual ao da T2, e a conferência automática agora para se isso acontecer de novo;
- também na última: duas medidas a mais antes de ligar e vários números dos textos corrigidos.

Nela não acharam outro erro de ligação nem de desenho. Depois do conserto das vias, a placa foi comparada com a que um dos revisores corrigiu por conta própria: trilhas, vias e peças iguais. Isso não prova que não haja outro erro.

## Antes de encomendar

Siga o [pedido da T3](../../README.md#pedido-da-t3-na-jlcpcb), com estes cuidados a mais:

- 890 das 1.313 vias ficam a menos de 0,35 mm de uma ilha de solda, medindo pelo cobre, ou 698 pela borda do furo. Ligar a conferência do arquivo de produção e olhar se as ilhas ficaram limpas.
- Conferir no visualizador do site a lista inteira do [LEIA-ME.txt](fabricacao/LEIA-ME.txt), a começar pelo pino 1 de U5, UM101, UM201 e UM301 e pelo catodo de DM103, DM203 e DM303.
- Fazer primeiro a T2. Quem for direto para a T3 deve montar poucas: o leitor nunca foi provado em peça real.

## Bibliotecas

[fes.kicad_sym](fes.kicad_sym) e [fes.pretty](fes.pretty) partem das [bibliotecas oficiais do KiCad](https://www.kicad.org/libraries/license/), com mudanças. O encapsulamento DCDC_SIP7_H_S-2W e os símbolos H0524S-2WR2 e PB-03F foram desenhados para este projeto. As partes que vêm do KiCad seguem a licença CC BY-SA 4.0 com a exceção dele para projetos. O resto segue a [licença MIT](../../LICENSE).

Os modelos 3D dos conversores, dos bornes, do módulo PB-03F e do botão PAREAR não estão no repositório público: para quem baixa, essas peças aparecem sem corpo na vista 3D do KiCad.

Está desligado de propósito o aviso de diferença entre as peças da placa e a biblioteca `fes.pretty`: riscos brancos que se encostavam foram tirados só na placa. **Não atualize as peças pela biblioteca.** Também de propósito, as vias podem ficar embaixo do QR do verso (regra `qr_sobre_vias`, em `fes-t3.kicad_dru`).
