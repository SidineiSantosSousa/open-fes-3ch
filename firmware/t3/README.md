# Programa da placa T3

O programa da [T2](../t2/README.md) com a leitura do músculo: a placa aprende o sinal de cada pessoa e começa a contração quando ela faz força.

> **Só rodou no computador.** Nenhuma placa existe ainda. Nada aqui foi medido, nem num músculo de verdade. A placa é só para carga artificial: **não ligar em pessoas, nem só para ler o músculo.** Onde este guia fala da pessoa, é o que o programa espera, não uma instrução de uso.
> Este programa é só para a [T3](../../hardware/placa-t3/README.md). O da T2 não mudou.

## O que ele faz

1. **Aprender.** A pessoa relaxa e faz força três vezes, com a placa contando o tempo. Leva de 31 a 45 s, sem nenhum choque. No fim a placa diz o ponto de disparo daquela pessoa, ou diz que o sinal não deu.
2. **Experimentar sem choque.** A pessoa faz força e a placa só responde se passou do ponto.
3. **Contrair pelo esforço.** Um toque abre uma janela de 3 a 20 s. A placa espera o músculo relaxar, espera a força, e começa **uma** contração do programa.

![O nível do sinal durante o aprendizado e na janela de escuta, com o ponto de disparo](imagens/aprendizado.png)

Pessoa inventada no computador, passando pelo programa real. Não é medição.

Quatro regras valem sempre:

- Um toque abre uma janela, e uma janela começa no máximo uma contração. Nada reabre sozinho.
- O esforço nunca muda a corrente escolhida. Como na T2, ela nunca sobe sozinha. Pode baixar ou zerar sozinha: se faltar tensão, se um eletrodo soltar ou se a contração acabar antes de a corrente chegar ao valor pedido.
- Sem força bastante, o tempo acaba e nada acontece. Há aparelhos à venda que estimulam mesmo assim no fim do prazo; este não.
- Contrair por toque continua funcionando, sem depender da leitura.

A placa não guarda nada da pessoa. O ponto fica no celular ou no PC e volta em cada ordem. As mensagens estão em [../../protocolo](../../protocolo/README.md#leitura-do-músculo-placa-t3).

## Pastas

Aqui só está o que muda. O resto é compilado direto da pasta da T2, e o teste `base` avisa se um arquivo copiado de lá ficou para trás.

| Pasta | O que tem |
|---|---|
| [nucleo](nucleo) | `musculo.c`: o filtro, o aprendizado e a janela. `leitor.h`: o que ele pede à placa. Os outros são os da T2 com as ordens novas |
| [placa](placa) | conversor, memória direta (DMA) e pinos da leitura no STM32 |
| [testes](testes) | pessoas de mentira, fio solto, leitor com defeito, e de novo os testes do programa da T2, menos os do programa de bancada |
| [testes/emulador](testes/emulador) | só a diferença para o emulador da T2, que o script monta numa pasta temporária |

## Compilar e testar

```bash
./testar.sh
```

Precisa das mesmas ferramentas da [T2](../t2/README.md#compilar-e-testar) e da pasta `firmware/t2` ao lado. Depois, para rodar o programa compilado num processador emulado (alguns minutos):

```bash
testes/emulador/rodar.sh
```

`testes/placa_viva_t3.c` é a placa simulada que conversa com o [app](../../app-android) e o [programa do PC](../../app-pc) nos testes deles.

## Como a placa lê

O sinal chega pelos mesmos eletrodos do choque, mais o fio R. A leitura só vale com os três canais parados há 0,5 s e o leitor ligado há 0,25 s.

- **Filtro.** 1.200 leituras por segundo dão 20 em cada volta da rede de 60 Hz. O programa compara cada leitura com a de uma volta antes e a de uma volta depois: tudo o que se repete a cada volta some, e o sinal do músculo fica. Vale para rede de 60 Hz.
- **Nível.** A cada 50 ms, a força do sinal nos últimos 0,3 s, sem os dois pedaços mais fortes. Assim batida do coração e tranco no fio contam pouco.
- **Defeitos.** Rede acima de 200 µV é sinal de fio ou eletrodo solto. Sinal cortado por meio segundo, ou leitor sem resposta, também fecham a leitura, cada um com o seu motivo.
- **Conversor do STM32 (ADC).** Ele lê o sinal do músculo e também as tensões da placa. Não é o conversor isolado das ilhas. Se uma leitura se perde, a placa não vigia com número velho. Armada ou no teste de partida, ela desliga na hora. Fora disso, recomeça as leituras sozinha, e só acusa falha se elas não voltarem em 20 ms. O motivo é o 25, o de programa atrasado. Com os 3,3 V do chip abaixo de 3,10 V ou acima de 3,78 V, pode dar o mesmo motivo (conta). Se o conversor já liga morto, a parada aparece apertada junto, porque nenhuma tensão foi lida.
- **Teste de partida.** O passo 7 agora prova também QMx02, a peça que desliga o leitor do aviso SATUROU durante os pulsos. Se falhar, motivo 55. O 55 também aparece quando o pedido de corrente fica preso no máximo, por exemplo com Qx16 sem solda; nesse caso o defeito não é do leitor, e na T2 o motivo é o 49. Um dos defeitos dessa peça não aparece neste teste; está em [circuito.md](../../hardware/placa-t3/circuito.md).

## Como a placa aprende

| Passo | Regra |
|---|---|
| Repouso | o maior nível com o músculo solto |
| Esforço | em cada uma das três vezes, o quinto maior nível. Vale o segundo mais fraco dos três |
| Descanso entre esforços | 5 s ou mais. Se o músculo demora a soltar, espera até 12 s |
| Aceita | se o esforço der pelo menos 1,5 vez o repouso, durar perto de meio segundo em duas das três vezes e o ponto ficar em 1 µV ou mais. No máximo um décimo do sinal pode ter vindo ruim |
| Ponto de disparo | no meio do caminho, em proporção: raiz de repouso vezes esforço. Com 2 e 18 µV, dá 6 |
| Fio solto ou leitor mudo | acaba em cerca de 5 s, sem fazer a pessoa continuar à toa |

**Um tranco no fio é forte, mas curto.** Por isso a força tem de durar: em duas das três vezes, o 11º maior nível precisa dar 1,2 vez o repouso. Sem força nenhuma, trancos de até 0,2 s não foram aceitos em nenhum de 800 aprendizados simulados. Um tranco forte de 0,3 s ou mais ainda pode passar. De 3.072 pessoas de mentira, testadas com essa regra e sem ela, 2 deixaram de ser aceitas por causa dela.

A janela não abre enquanto algum canal contrai ou ainda vai começar a contrair. Aberta, o sinal tem de ficar 0,5 s abaixo de 0,8 vez o ponto antes de valer. Depois precisa chegar, duas vezes seguidas, ao ponto e também a 1,4 vez o maior nível de quando o músculo estava solto, logo antes.

**O ponto não muda sozinho.** Só a pessoa mexe nele, pelos botões "Mais fácil" e "Mais difícil", ou aprendendo de novo.

## O que as pessoas de mentira mostraram

Sinais inventados no computador, passando pelo programa real. **Não são medições, e nenhuma pessoa de verdade é igual a eles.** São 5.760 aprendizados e 15.508 janelas de 10 s, metade com pessoas que demoram a começar e a soltar. Estes números e os dos trancos se refazem com [testes/pessoas/pessoas.py](testes/pessoas/pessoas.py): uns 5 minutos no computador, com gcc e o Python do KiCad.

Aprendeu, de cada 100 pessoas de mentira:

| Esforço | Repouso calmo | Repouso com 2 µV | Repouso com 4 µV |
|---:|---:|---:|---:|
| 4 µV | 67 | 8 | 0 |
| 6 µV | 91 | 43 | 4 |
| 8 µV | 96 | 70 | 12 |
| 12 µV | 98 | 96 | 53 |
| 20 µV | 98 | 99 | 95 |
| 50 µV | 98 | 97 | 98 |

Mesmo com força de sobra, umas 2 em cada 100 não passam: no sorteio, um em cada 12 esforços não sai, e dois que falham já reprovam.

| Em quem aprendeu | Resultado |
|---|---|
| Esforços percebidos | 7.130 de 7.754 (92%) |
| Demora entre a força e o disparo | 0,5 s na metade dos casos; até 1,1 s em nove de cada dez |
| Disparo sem força, em 10 s | 5 em 5.864 janelas; com coração forte e fio balançando, 28 em 1.890 |

**Músculo tenso no repouso é o limite.** Em outros 2.592 aprendizados, com repouso de 10 a 40 µV, quase ninguém com esforço de até 1,6 vez o repouso foi aceito; com 2 vezes, 8%; com 3,5 vezes, 70%; com 5 vezes, 94%. Quem é recusado segue por toque.

**Espasmo conta como força.** A placa mede só o tamanho do sinal: não sabe se a pessoa quis, nem se o músculo é o certo ou o vizinho. Depois de um AVC há [atividade sem querer em boa parte do repouso](https://pmc.ncbi.nlm.nih.gov/articles/PMC8125592) (25% do tempo no bíceps, em 10 pessoas). Por isso ela só escuta depois de um toque, por poucos segundos, e começa uma contração só. As pessoas de mentira não tinham espasmos.

## O que o emulador mostrou

O programa compilado para o STM32, num processador emulado. **Não são medições.** Os cenários da T2 passaram também aqui, menos dois que não rodam na T3: `corte` e `cristal_bancada`. Eles são do programa de bancada, que ainda é só o da T2.

| O quê | Resultado |
|---|---|
| Aprender com dois canais e 60 µV de rede na pele | 31,5 s; repouso 2,0, esforço 19,7 e ponto 6,2 µV, com 20 µV de força posta |
| Da força até o primeiro pulso | 280 a 347 ms |
| Leituras perdidas | nenhuma |
| Parar sem usar o leitor, até desarmar | como na T2: parada física em até 1,2 ms; PARAR do celular em até 0,9 ms. Com as duas ligações (Bluetooth e cabo do PC) cheias de mensagens, até 1,4 ms |
| Parar escutando, ou nos 3 s depois do esforço | na pior hora, até 1,7 ms; com as duas ligações cheias, até 2,1 ms. O último pulso acaba em até 1,6 ms |
| Parar aprendendo com três canais, quando não sai pulso | na pior hora, até 1,9 ms; com as duas ligações cheias, até 3,6 ms |
| Três canais a 100 Hz com fase de 500 µs | nenhum pulso pulado, por toque ou pelo esforço, nem com a outra ligação cheia de mensagens que não valem. Só com OLÁ válido sem parar, que é abuso de quem tem a chave, até 2 pulsos pulados numa contração pelo esforço |
| Conversor do STM32 (ADC) que para ou perde uma leitura, com a placa armada | desarma em até 3,3 ms, motivo 25 |
| O mesmo conversor, se perde uma leitura com a placa desarmada | recomeça sozinho, sem aviso, e a placa testa e arma normalmente |
| Leituras fora de ordem na memória, de 1 a 6 posições | desarma em até 2,5 ms com VIN de 9,5 a 13,5 V, motivo 25 |
| Programa preso por 12,5 a 18 ms enquanto escuta | o nível some por 0,2 a 0,4 s e volta; nada contrai sem esforço |
| Peça do leitor em curto | motivo 55, no canal certo, com opto forte ou fraco; peça boa não é reprovada com opto de até 70 µs (veja o fim da página) |
| Processador ocupado em sessão | cerca de 15% |
| Memória | 23 KB de 59 KB para o programa; 6,6 KB de 8 KB de RAM, já com 2 KB reservados para a pilha, que usou no máximo 0,9 KB |

**Por que parar demora mais com o leitor.** A placa olha a parada uma vez em cada volta do programa, e assinar uma mensagem alonga a volta em cerca de 1 ms. Enquanto lê, ela assina duas: ESTADO e LEITURA. As duas nunca saem a menos de 4 ms uma da outra: na mesma volta, somariam 2 ms à espera. A volta mais longa, de 2,4 ms, é a que recebe a ordem de escutar, quando nenhum canal dá pulso. A parada física não depende só do programa: ela também corta os 5 V das ilhas pelo circuito.

O programa foi conferido também contra a [lista oficial de defeitos do chip](https://www.st.com/resource/en/errata_sheet/es0219-stm32f030x4x6x8xc-device-errata-stmicroelectronics.pdf) (ES0219, revisão 6): os do conversor, da DMA, dos temporizadores, dos pinos e do cão de guarda não atingem este código.

## De onde vieram as regras do aprendizado

Fontes que dão o rumo. Os números finais são **propostas do projeto**, escolhidas em simulação.

| Regra | O que a fonte diz |
|---|---|
| Três esforços | é o que faz um [aparelho à venda](https://attachments.gorgias.help/z6rl5/hc/x8zp/saebo-myotrac-infiniti-manual-609b5212-450e-4c0f-b4a3-352458d4d157.pdf), no modo só de leitura, com outra conta |
| Esforço de 5 s, e descanso que espera | na mão afetada por AVC a força demorou [1,9 s para começar e 5,0 s para parar](https://europepmc.org/article/MED/19357330) (10 pessoas; lido só o resumo). Em casos graves o sinal começou [1,4 s depois do aviso](https://pmc.ncbi.nlm.nih.gov/articles/PMC4295525) |
| Esforço de 1,5 vez o repouso, no mínimo | é a distância mínima usada em [outro método que aprende sozinho](https://pmc.ncbi.nlm.nih.gov/articles/PMC4454555) |
| Dizer não | depois de um AVC o [repouso pode ser alto](https://reference-global.com/article/10.37190/abb/221815): no extensor dos dedos, em média, o esforço dá só 1,6 vez. E de [100 pessoas com caso grave](https://sciety.org/articles/activity/10.64898/2026.08.03.26359564), 64 tinham algum sinal e 35 um sinal constante (pré-publicação; lido só o resumo) |
| Aprender de novo em cada dia | uma calibração de outro dia reconheceu o repouso em [43% das vezes, contra 92% no mesmo dia](https://pmc.ncbi.nlm.nih.gov/articles/PMC7730601) (15 pessoas, tarefa mais difícil que esta) |
| Braço apoiado | erguer o braço afetado [acende sem querer o músculo que fecha os dedos](https://pmc.ncbi.nlm.nih.gov/articles/PMC3729226) |
| Ponto que não muda sozinho | cautela, não prova. Vários aparelhos mudam. Num [teste com gravações](https://pmc.ncbi.nlm.nih.gov/articles/PMC10594734/), o ponto que se adapta deu 9 disparos falsos em 124, contra 1 do ponto fixo |

**Não foi encontrado** nenhum trabalho que use a raiz de repouso vezes esforço, nem a taxa de disparos falsos por janela em aparelho que lê e estimula pelos mesmos eletrodos. Também não está provado que o choque disparado pelo músculo ajude mais que o comum: [o maior estudo encontrado](https://pmc.ncbi.nlm.nih.gov/articles/PMC5048487/) não viu diferença.

## Gravar (nunca feito)

O mesmo caminho da [T2](../t2/README.md#gravar-nunca-feito): placa sem carga nas saídas, só com o fio R junto de B em cada canal, primeiro a chave e depois o programa. O gerador da chave só existe na pasta `firmware/t2`: rode o comando dele ali. O programa aqui é `build/stm32/fes_t3.elf`, na pasta `firmware/t3`. Antes, leia as [diferenças da T3](../../hardware/placa-t3/README.md#diferenças-para-os-guias-da-t2) para a primeira energização.

**Não grave este programa na T2.** O da T2 também roda na T3, sem a leitura, mas isso só foi visto em simulação.

## Falta definir ou medir na bancada

| Item | Por que importa |
|---|---|
| Sinal de músculo de verdade | todos os números acima vêm de sinais inventados |
| 0,5 s sem ler depois do choque | se o eletrodo demora mais a acalmar, a placa pode tomar a sobra do choque por esforço |
| Limite de 200 µV de rede | é ele que mostra o eletrodo solto. Um eletrodo ruim, mas ligado, pode passar disso |
| 98% no teste da peça do leitor | com opto fraco a diferença entre peça boa e em curto é de só 0,1 V |
| Demora do opto quando LIGA acende: **A DEFINIR** | o teste da peça do leitor lê a tensão de 240 a 360 µs depois de LIGA acender, que é de 40 a 160 µs antes do fim do pulso (conta). Pela folha, a constante de tempo do opto mais forte é de uns 25 µs (conta). A peça boa passa com até 70 µs e começa a ser reprovada com 80 (simulado). Se o opto da placa for mais lento que isso, uma peça boa dá motivo 55 e a placa não arma: é seguro, mas não dá para usar. O conserto é alongar esse pulso, hoje de 400 µs |
| Ganho do opto | muda de peça para peça. A conta corrige pela luz parada, e isso só foi conferido na simulação |
| Ruído do rádio e dos conversores | pode virar sinal falso |
| Tempo real da volta mais longa do programa | no emulador, 2,4 ms, ao receber a ordem de escutar. Contraindo depois do esforço, 1,4 ms com tráfego comum e 1,7 ms com as duas ligações cheias. Quanto mais longa, mais demora a parada pelo programa |
| Proteção de leitura do chip | a mesma pendência da T2. Pela lista de defeitos, no nível 1 um gravador ainda consegue ler um dado logo depois de ligar |
