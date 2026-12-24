# Protocolo da placa T2

Versão 1. Quem manda é o programa em [../firmware/t2/nucleo/protocolo.c](../firmware/t2/nucleo/protocolo.c); este texto é o contrato para o aplicativo do celular, por Bluetooth, e para o programa do PC, pelo cabo. Testado só no computador, com um celular e um PC simulados.

Tudo vale para as duas ligações, menos o que está em [Pelo cabo do PC](#pelo-cabo-do-pc).

## Caminho dos dados

O módulo PB-03F, com o firmware de comandos da Ai-Thinker, repassa os bytes entre o rádio e o STM32.

| Item | Valor (manual V4.18P_6.0.0, padrão de fábrica) |
|---|---|
| Serviço | `55535343-FE7D-4AE5-8FA9-9FAFD205E455` |
| Celular escreve em | `49535343-1E4D-4BD9-BA61-23C647249616` |
| Celular recebe de (notificação) | `49535343-8841-43F4-A8D4-ECBE34729BB3` |
| Bloco | até 20 bytes por vez (MTU 23). O aplicativo divide cada linha em blocos e junta o que chega |

**A DEFINIR com o módulo na mão:** qual firmware vem de fábrica, se a escrita pede resposta e como ele divide blocos grandes. Se o firmware for outro, o STM32 não reconhece o módulo e o celular não comanda a placa. Só o PC comanda, pelo cabo, na bancada.

Cada quadro viaja como uma linha de texto: `~`, o quadro em base64 com `-` e `_` no lugar de `+` e `/`, sem `=` no fim, e quebra de linha (`\n`). Linhas sem `~` são avisos do módulo e devem ser ignoradas.

## Quadro

Números com o byte menos significativo primeiro.

| Bytes | Campo |
|---|---|
| 1 | versão (1) |
| 1 | tipo |
| 4 | contador |
| 1 | tamanho dos dados, até 56 |
| n | dados |
| 8 | assinatura: 8 primeiros bytes do AES-CMAC (RFC 4493) |
| 2 | CRC-16 de tudo o que vem antes (polinômio 0x1021, início 0xFFFF) |

A assinatura cobre um byte de sentido, que não viaja (`A` do aplicativo para o aparelho, `D` ao contrário), seguido da versão até o fim dos dados.

## Abrir a sessão

Cada aparelho tem um número (8 bytes) e uma chave (16 bytes), criados por [gera_chave.py](../firmware/t2/ferramentas/gera_chave.py). O aplicativo recebe `FES1:` seguido do base64 dos 24 bytes, também com `-` e `_` no lugar de `+` e `/` (32 letras, sem `=`).

1. Aplicativo: **OLÁ** (1), contador 0, dados = número do celular (8) e número sorteado (8). Assinado com a chave do aparelho.
2. Aparelho: **DESAFIO** (0x81), contador 0, dados = número do aparelho (8), número novo do aparelho (8) e o sorteado do celular (8). Assinado com a chave do aparelho.
3. Os dois calculam a chave da sessão: `AES-CMAC(chave do aparelho, "S" + celular(8) + sorteado(8) + número novo(8))`.
4. Aplicativo: **CONFIRMA** (2), sem dados, contador 1, assinado com a chave da sessão. O aparelho responde com RESPOSTA. A partir daí tudo usa a chave da sessão.

Celular novo só entra com o pareamento aberto: segurar o botão PAREAR da placa por 3 s abre por 60 s. Vale um celular por vez; parear outro troca o anterior. Com as ilhas ligadas, nenhuma sessão nova é aceita.

**Uma sessão por vez, de uma ligação só.** Enquanto o celular comanda, o PC não entra, e o contrário também. A sessão acaba com 1,5 s de silêncio ou, no celular, quando o rádio cai.

**RECUSA** (0x82) traz 1 byte: 1 aparelho sem chave (os 8 bytes da assinatura vêm em zero; as outras recusas são assinadas com a chave do aparelho), 2 falta apertar PAREAR, 3 ocupado, 4 memória com defeito, 5 a outra ligação está no comando ou é dona do pareamento aberto.

## Mensagens do aplicativo

O contador sobe a cada mensagem. Repetida ou fora de ordem, a mensagem é recusada. A exceção é PARAR, que vale sempre que a assinatura confere.

**Citação.** Toda mensagem desta tabela, menos PARAR, começa com 4 bytes: o contador da última mensagem que o aplicativo recebeu do aparelho nesta sessão. CORRENTE cita o último ESTADO, e não uma RESPOSTA: é por ele que o aparelho sabe se quem manda já viu que o canal perdeu o contato. Os dados da tabela vêm depois deles. O aparelho sabe quando mandou aquela mensagem, e assim sabe a idade máxima da ordem:

- ordem com 1,5 s ou mais é recusada (resultado 16);
- o prazo de 1,5 s sem celular conta da mensagem citada, não da chegada.

Isso impede que alguém no meio do caminho guarde mensagens boas e as entregue depois. Contra quem barra só o PARAR, a defesa é o aplicativo se calar: ver a primeira regra no fim deste texto.

**Durante o teste de partida e a sessão ativa**, o aparelho ignora sem responder qualquer mensagem com mais de 16 bytes de dados: conferir a assinatura de um quadro longo atrasaria os pulsos. Só PROGRAMA passa desse tamanho, e ele não vale nessa hora.

| Tipo | Nome | Dados | Quando vale |
|---|---|---|---|
| 3 | VIVO | só a citação | sempre. Enviar a cada 400 ms. Sem mensagem recente por 1,5 s, o aparelho para e fecha a sessão. Só tem resposta quando é recusado (13, 14 ou 16) |
| 4 | TESTAR | 0xA5, que significa "a pessoa confirmou que não há nada ligado nas saídas" | parado |
| 5 | PROGRAMA | 37 bytes, abaixo | parado |
| 6 | ARMAR | resumo do programa (2 bytes), recebido na resposta a PROGRAMA | parado, testado e programado |
| 7 | INICIAR | nenhum | armado. Todas as correntes começam em zero |
| 8 | CORRENTE | canal (0 a 2) e corrente em centésimos de mA (2 bytes) | em sessão. Sobe no máximo 2 mA por ordem; descer é livre e imediato. Na rampa final só desce. Num programa por toque só sobe com o canal contraindo (resultado 18). Abaixo de 1 mA a ordem é aceita, mas não sai pulso |
| 9 | PARAR | nenhum | sempre |
| 10 | RECONHECER | nenhum | em falha. Se o cristal do relógio não partiu (motivo 29), responde 4 até o aparelho ser desligado |
| 11 | CALIBRAR | correção da diferença PAR menos SAI, em mV, com sinal (2 bytes), de -150 a 150 | parado |
| 13 | DISPARAR | canais (1 byte): bit 0 é o canal 1, bit 1 o canal 2, bit 2 o canal 3 | em sessão, com [programa por toque](#programa-por-toque) |

### Dados de PROGRAMA

| Bytes | Campo | Faixa |
|---|---|---|
| 1 | frequência, em Hz | 1 a 100 |
| 1 | intervalo entre as fases, em µs | 80 a 200 |
| 1 | por toque: 0, o ciclo se repete sozinho; 1, cada contração espera um DISPARAR | 0 ou 1. Outro valor dá resultado 14 |
| 2 | ciclo, em décimos de segundo | 10 a 3000 |
| 2 | sessão, em segundos | 1 a 3600 |
| 10 por canal | ativo (0 ou 1), área do eletrodo em cm², duração da fase em µs (2), início (2), subida (1), firme (2) e descida (1) em décimos de segundo | fase de 120 a 500; subida e descida até 100; tudo tem de caber no ciclo. Por toque, subida e firme somam 5 ou mais, e o firme tem de cobrir o tempo entre dois pulsos mais 0,1 s ([por quê](#programa-por-toque)) |

- A área é obrigatória em canal ativo. O aparelho só exige que ela exista. **Limite por área: A DEFINIR** com fonte clínica.
- Corrente máxima aceita: 50 mA ou 30 µC por fase, o que for menor. É limite deste programa, não valor de tratamento.

### Programa por toque

Com o byte "por toque" em 1, INICIAR abre a sessão e nada sai até a pessoa pedir.

- Cada DISPARAR faz **uma** contração de cada canal pedido, com o início, as rampas e o tempo firme que estão no programa. Depois vem o descanso, e o canal espera outro pedido.
- O ciclo é a contração inteira mais o descanso. Pedir de novo antes do fim do descanso dá resultado 17.
- Ou todos os canais pedidos começam, ou nenhum começa e nada muda.
- Contração curta demais é recusada em PROGRAMA (resultado 3, campo 8). Subida mais firme: 0,5 s ou mais, para a corrente poder sair do zero. Firme, em ms: 1000 dividido pela frequência, sem a fração, mais 100. Os pulsos não recomeçam com o pedido, e assim toda contração tem ao menos um na força inteira.
- O canal ativo que está contraindo e não foi pedido solta: desce pela rampa, a partir da força em que está. O descanso depois disso é inteiro. DISPARAR com zero só solta.
- A corrente só sobe com o canal contraindo, antes da rampa de descida. Fora disso, resultado 18. Se a contração acaba, ou é solta, no meio de uma subida, a corrente escolhida passa a ser a do pulso mais forte que já saiu desde a última vez que a pessoa baixou, ou zero se nem 1 mA saiu. O resto da subida é descartado: o próximo pedido começa nessa corrente, e só outra ordem a faz subir. Descer vale sempre.
- Uma ordem repetida ou velha não dispara nada: valem o contador e a citação, como nas outras.

## Mensagens do aparelho

Na sessão, o contador do aparelho começa em 1 e sobe a cada RESPOSTA ou ESTADO. O aplicativo confere a assinatura e ignora mensagem com contador igual ou menor que o último recebido.

**RESPOSTA** (0x90): tipo da ordem (1), resultado (1), contador da ordem (4), extra (4). Em CORRENTE, menos nos resultados 13, 14 e 16, extra traz os avisos que o canal tinha antes da ordem: bit 0 saturado, bit 1 sem contato. Baixar apaga do ESTADO o aviso de saturado, e quem manda a ordem pode ainda não o ter visto: se a ordem cita uma mensagem mais velha que o primeiro ESTADO que contou o limite, o ESTADO seguinte ainda traz o aviso, uma vez, porque esta resposta pode se perder. Uma ordem acima da corrente escolhida, que é zero depois de perder o contato, apaga o de sem contato. Ela só vale se cita o primeiro ESTADO que conta a perda, ou uma mensagem mais nova do aparelho; antes disso, resultado 2, porque podia ser um pedido de baixar, feito com a corrente de antes na tela. O aparelho não sabe se esse ESTADO se perdeu no caminho: por isso quem manda CORRENTE cita o último que recebeu.

| Resultado | Significado |
|---|---|
| 0 | feito |
| 1 | começou; acompanhar pelo ESTADO |
| 2 | não vale neste estado. Em CORRENTE, com o bit 1 de extra aceso: o canal perdeu o contato, e quem mandou ainda não sabia; esperar o próximo ESTADO |
| 3 | fora da faixa. Em PROGRAMA, extra traz o campo (1 byte) e o canal (1 byte) |
| 4 | travado por falha; usar RECONHECER |
| 5 | falta o teste de partida |
| 6 | falta programa, ou o resumo não confere |
| 7 | parada apertada |
| 8 | tensão de entrada fora de 10,5 a 13,5 V |
| 9 | esperar: 10 s de descarga depois de uma trava e também depois de ligar o aparelho; 3 s depois de um PARAR sem assinatura pelo cabo |
| 10 | canal saturado: sem tensão sobrando, não sobe. O aparelho já baixou a corrente escolhida para 95% do maior valor já entregue. Para tentar subir de novo, a pessoa primeiro baixa um pouco |
| 11 | canal errado ou inativo |
| 12 | memória com defeito |
| 13 | contador repetido; extra traz o último aceito |
| 14 | dados com formato errado |
| 15 | subida maior que 2 mA de uma vez |
| 16 | ordem velha, ou citação errada |
| 17 | o canal pedido ainda está contraindo ou descansando; nada mudou |
| 18 | programa por toque: a corrente só sobe com o canal contraindo |

Campo fora da faixa em PROGRAMA: 1 frequência, 2 intervalo, 3 ciclo, 4 sessão, 5 nenhum canal ativo, 6 fase, 7 soma das duas fases acima de 10% do tempo (2 x fase x frequência), 8 tempos que não cabem no ciclo ou, por toque, contração curta demais, 9 área.

**ESTADO** (0x91), a cada 250 ms, só para quem está no comando:

| Bytes | Campo |
|---|---|
| 1 | estado: 0 início, 1 espera, 2 teste, 3 armando, 4 armado, 5 ativo, 6 terminando, 7 falha |
| 1 | motivo da última parada ([falhas.h](../firmware/t2/nucleo/falhas.h)); de 20 em diante é falha. 8: parada pedida pelo PC. 9: o PC se calou |
| 1 | canal do motivo, ou 255 |
| 1 | passo do teste de partida, de 1 a 9. Só vale no estado 2 (teste); fora dele pode vir 0 ou o último passo. No 4, pedir que a pessoa aperte e solte a parada |
| 1 | bits: 0 teste feito, 1 programa aceito, 2 parada apertada, 3 pareamento aberto, 4 programa por toque |
| 1 | segundos até poder armar de novo |
| 2 | segundos restantes da sessão |
| 2 + 2 + 2 | entrada, PAR e SAI, em mV |
| 4 | último contador aceito |
| 2 + 2 | pulsos pulados; quadros recusados |
| 6 por canal | corrente escolhida (2) e corrente pedida agora (2), em centésimos de mA; bits (1): 0 saturado, 1 eletrodo solto, 2 dentro do tempo ligado, 3 SAUDE, 4 dentro do tempo ligado e antes da rampa de descida, quando a pessoa sente uma subida; segundos que faltam (1), até 255: por toque, até poder pedir outra contração (0: já pode); em ciclo, até a próxima contração (0: contraindo agora) |
| 2 | correção em uso da diferença PAR menos SAI, em mV, com sinal |

O aparelho informa a corrente **pedida**, não a medida: a placa T2 não mede a corrente. O aplicativo não pode mostrar esse número como medição.

## Pelo cabo do PC

Porta J5 da placa, USART2, 115200, 8 bits, sem paridade. **Só na bancada, com carga artificial.** O programa que usa esta porta é o de [../app-pc](../app-pc). Os quadros e as linhas são os mesmos do rádio, e as ordens também, com a mesma assinatura e as mesmas faixas. O que muda:

- **Autorização.** O PC precisa da chave do aparelho e do botão PAREAR seguro por 3 s. Ela fica só na memória que se apaga ao desligar: não troca o celular pareado e some quando a placa perde os 12 V. O pareamento aberto serve a uma ligação só: ao PC, se ele mandou um OLÁ válido nos últimos 5 s, mesmo recusado com 5 porque o celular ainda estava no comando sem energia; senão, ao celular. A reserva dura até o pareamento fechar, 60 s, mesmo que o PC desista.
- **PARAR vale sempre**, mesmo sem chave, sem sessão e com o celular no comando. Basta o CRC: os 8 bytes da assinatura vão no quadro, mas podem ser zero. Fora da sessão do PC, a parada tem motivo 8, a resposta vem com a assinatura em zero e contador 0, e TESTAR e ARMAR ficam recusados por 3 s (resultado 9). Ela não mexe na sessão nem nos contadores do celular. Pelo rádio, PARAR sem assinatura não vale.
- **OLHAR** (12): sem dados, com o contador e os 8 bytes da assinatura em zero. A placa responde com um AVISO, no máximo um a cada 100 ms. Pelo rádio é ignorado.
- **Fora da sessão do PC, a placa só fala pelo cabo para responder.**

**AVISO** (0x92), sem assinatura, contador 0:

| Bytes | Campo |
|---|---|
| 42 | os mesmos do ESTADO, com o "último contador aceito" em zero |
| 1 | quem comanda: 0 ninguém, 1 o celular, 2 o PC |
| 8 | número do aparelho, ou zeros se ele não tem chave |

AVISO serve para mostrar, nunca para provar: ele não confirma uma parada.

## Regras para o aplicativo e para o programa do PC

- "Parar todos" sempre à vista. Reenviar PARAR até receber a resposta, ou um ESTADO parado cujo último contador aceito seja igual ou maior que o do primeiro PARAR enviado. Um ESTADO mais antigo não prova que parou. **Nesse tempo, não mandar VIVO nem outra ordem:** mesmo que o PARAR se perca ou seja barrado, o aparelho para sozinho em até 1,5 s. Sem resposta, mandar apertar o botão físico. O programa do PC também manda PARAR sem sessão, sem assinatura, e aceita a resposta sem assinatura com o contador de um PARAR que ele mandou. Antes de cada PARAR ele manda uma quebra de linha, para um ruído que ficou no cabo não engolir a ordem.
- Só mostrar como aplicado o que veio em RESPOSTA ou ESTADO. A corrente escolhida pode baixar sozinha (saturação ou eletrodo solto); nunca sobe sozinha.
- Ordem de corrente sem RESPOSTA: o primeiro ESTADO cujo último contador aceito seja igual ou maior que o dela já diz como ficou. Ela foi feita, recusada ou se perdeu, e a corrente que vale é a desse ESTADO. O aplicativo manda de novo, sozinho, um pedido de baixar que se perdeu. Um toque em "+" que se perdeu não vai de novo. Na subida pela barra, ele pede o passo seguinte a partir da corrente desse ESTADO, porque o ponto escolhido pela pessoa continua valendo. O programa do PC, no cabo, manda parar depois de 1 s sem RESPOSTA.
- DISPARAR para contrair só sai depois de confirmada a descida dos canais pedidos.
- Num programa por toque, mostrar um botão por movimento, e não deixar o segundo toque de um toque duplo soltar o que o primeiro começou.
- Depois de qualquer parada, queda ou falha, nada recomeça sozinho: ARMAR, INICIAR e subir a corrente de novo são da pessoa.
- Motivos 28, 41, 42 e 43: mandar apertar a parada física e tirar os 12 V, porque desarmar pode não desligar. Com o botão apertado, nem depois de reconhecida a falha pedir para soltar: antes têm de sair os 12 V.
- Nas outras falhas, antes de mexer em qualquer saída: apertar a parada física, deixar apertada e esperar 15 s. Só depois de reconhecida a falha a tela pede para soltar o botão. O aparelho aceita RECONHECER com ele apertado.
- Motivo 7: o aparelho não distingue quem não apertou a parada de um botão que não abre. Dizer primeiro: se a pessoa apertou e soltou, tirar os 12 V e não usar o aparelho. Só depois: se não deu tempo, refazer o teste.
- Motivo 44: mandar tirar os 12 V e não usar o aparelho, porque o botão de parada não está funcionando.
- Motivo 29: o cristal do relógio parou ou não partiu. Se RECONHECER responder 4, o aparelho está sem o cristal e recusa armar e testar: mandar desligar e ligar. Se repetir, mandar não usar o aparelho.
