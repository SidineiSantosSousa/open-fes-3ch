# Programa do PC para as placas T2 e T3

Janela que mostra os dados da placa e também comanda, pela porta serial J5. **Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.**

> Só rodou no computador, contra a placa simulada. Nunca falou com uma placa de verdade nem com um adaptador serial: nenhuma placa existe ainda.

A T3 é a próxima versão da placa, com um leitor de músculo. A cópia pública do projeto ainda não traz o circuito nem o programa dela.

O botão de parada da placa é a parada principal. Deixe-o ao alcance da mão. O "PARAR TUDO" da tela depende do PC, do cabo e do programa da placa. Ele vale no aperto do mouse, sem esperar soltar. A tecla Esc faz o mesmo, e com o teclado nele, Enter e Espaço também.

Em tela baixa, o meio da janela rola, e acompanha a tecla Tab. O "PARAR TUDO", o estado e as mensagens ficam sempre à vista.

## Antes

- Faça primeiro as etapas 1 a 8 da [primeira energização](../hardware/placa-t2/primeira-energizacao.md), pelo celular. A primeira vez com o PC é a etapa 9.
- Adaptador USB-serial de **3,3 V**. Com um de 5 V a placa pode queimar. As ligações estão em [circuito.md](../hardware/placa-t2/circuito.md#porta-serial-do-pc-j5).
- Com os 12 V desligados, deixe os fios da carga presos nas saídas, com o conector vazio, e as pontas do osciloscópio no lugar: são os passos 1 e 2 da etapa 8. Com a placa ligada só se encaixa o resistor.
- O cabo liga o terra do controle ao computador. Com ele ligado, meça só com **ponta diferencial**, ou com osciloscópio **a bateria e sem cabo USB**, uma ilha por vez.

## Compilar e abrir

Só roda no Windows, e só foi testado no Windows 11. É escrito em [Rust](https://rustup.rs), com a janela em gpui, pelo [gpui-kit](https://github.com/longbridge/gpui-kit). Para compilar é preciso o Rust e as Ferramentas de Build do Visual Studio, com "Desenvolvimento para desktop com C++". Na pasta do projeto:

```powershell
cd app-pc; cargo build --release
```

Se o cargo der erro no nome `stable-x86_64-pc-windows-msvc`, falta esse Rust no computador: rode `rustup toolchain install stable-x86_64-pc-windows-msvc` e tente de novo.

A primeira vez baixa as bibliotecas, leva uns 10 minutos e ocupa perto de 2 GB na pasta `build`. Depois o programa é um arquivo só, `fes-bancada.exe`, que não precisa de mais nada e pode ser copiado para outro lugar. Continue na pasta `app-pc`:

```powershell
build/release/fes-bancada.exe
```

Dá para conhecer a tela sem placa nenhuma, com a placa simulada. Compile-a antes: no Git Bash, na pasta do projeto, rode `firmware/t2/testar.sh`. O que instalar está em [firmware/t2](../firmware/t2/README.md#compilar-e-testar). Depois, de volta à pasta `app-pc`, abra o programa abaixo e escolha "Placa simulada" na lista de portas:

```powershell
build/release/fes-simulada.exe
```

A janela pequena, "Placa simulada", faz o que seria feito com as mãos na placa: segurar PAREAR, apertar o botão de parada e ligar um resistor em cada saída. Os resistores entram só depois do teste de partida, que é com as saídas vazias. A tela diz quando mexer em cada coisa, e a caixa da vez fica laranja. Aqui o resistor entra e sai com um clique; na bancada vale o passo 5 de [Usar](#usar).

Com `--t3` no fim, a placa simulada é a T3, que [lê o músculo](#leitura-do-músculo-placa-t3), e a janela pequena ganha três caixas de fazer força. Compile antes com `firmware/t3/testar.sh`. A cópia pública ainda não traz essa pasta, e nela `--t3` não abre.

## Usar

Em cima de **Testar**, em laranja, a tela diz o próximo passo, e o botão dele fica azul. O que falta escolher ou digitar fica laranja, e um valor que a placa não aceitaria também: **Armar** só fica azul com valores que ela aceita. Se ela recusa uma ordem, é ali que aparece o porquê.

1. Escolher na lista a porta do adaptador e **Abrir a porta**. Nenhuma vem escolhida, porque a porta errada pode ser de outro aparelho. Para saber qual é: olhe a lista sem o adaptador, ligue-o e clique na lista de novo; a porta que apareceu é a dele. A tela já mostra o estado da placa e o "PARAR TUDO" já funciona, mesmo com o celular no comando.
2. **Escolher a chave**: o arquivo `chave-ID.txt` criado para a placa, guardado fora do projeto. Ela fica só na memória, até fechar a janela.
3. **Comandar por este PC** e segurar PAREAR por 3 s, com a haste de plástico. O aplicativo do celular tem de estar fechado: só um comanda por vez. A permissão vale até desligar a placa ou fechar esta janela.
4. **Testar**, com as três saídas vazias. No passo 4, aperte e solte a parada. Os passos 5 a 9 se repetem em cada canal.
5. Pôr a carga como na etapa 8 da primeira energização: parada apertada, três luzes ARMADO apagadas, TP3 abaixo de 0,3 V, 15 s de espera, que a tela conta. Depois de encaixar a carga, solte a parada: com ela apertada, as confirmações e o **Armar** ficam apagados.
6. Escrever o ensaio, ou copiar um de [Escolher programa](#programas-tirados-de-estudos). Marcar as confirmações, **Armar** e **Iniciar**. A corrente começa em zero.
7. Subir a corrente na [barra](#a-barra-de-corrente) ou nos botões. O primeiro clique em "+" vai a 1 mA, e cada um dos seguintes sobe 0,5 mA. Depois de cada subida, o teclado volta para o "PARAR TUDO": uma tecla presa não sobe a corrente sozinha.

Cada Testar e cada Armar pede a confirmação de novo, e uma marca sem uso vale 60 s. O ensaio dura no máximo 300 s. Nada volta sozinho depois de uma parada, de uma queda ou de uma falha. **Não saia de perto com a placa armada.**

A corrente na tela é a **pedida**. A placa não mede a corrente. Abaixo de 7 mA ela pode não perceber que a carga soltou: canal que continua ligado não prova que há carga. **Se a tela disser "carga solta: zerado" com a carga firme, ou com 3 mA ou menos, não suba de novo:** pode ser defeito da placa. Veja a [etapa 8 da primeira energização](../hardware/placa-t2/primeira-energizacao.md#etapa-8-primeiros-pulsos-em-um-resistor).

## A barra de corrente

```text
  |-----------------|||-----------------------------|
  0 mA            20,0 mA                       50 mA
```

Cada canal tem a sua, de zero a 50 mA, o maior pedido que a placa aceita.

- **Só vale começando na alça.** Um clique em outro ponto da barra não muda nada.
- **Para cima, a corrente vai atrás devagar**, no máximo 5 mA por segundo e só com o canal contraindo. Enquanto não chega, a tela mostra "até 20,0 mA". Se a notícia da placa atrasa, a subida espera.
- **Para baixo, muda na hora.** Um clique em contrair logo depois, ou logo depois de "−" ou "Zerar", espera a placa responder, para a contração já começar na corrente nova. "Soltar" cancela essa espera. Ela também acaba, com uma linha no registro, se esta janela sai da frente ou se a placa passa 1 s sem dar notícia.
- **A subida acaba, e nada volta a subir sozinho**, com "−" (que também baixa 0,5 mA), "Zerar", "Soltar" ou falta de notícia da placa. Uma ordem recusada também acaba a subida, menos a que chega quando a contração já terminou: essa espera a próxima contração. Ordem sem resposta em 1 s para tudo. A subida acaba ainda quando esta janela sai da frente, muda de tamanho ou de lugar com a barra na mão, ou quando o Windows toma o mouse. Também acaba com a carga solta, quando a placa zera o canal, e no limite de tensão, quando ela baixa um pouco sozinha. Nesse limite, a barra que está na mão continua valendo, só para baixo. Para subir de novo, baixe um pouco, solte e pegue a barra outra vez: a tela lembra disso, e o registro ganha uma linha. "PARAR TUDO" para tudo.
- Arrastando, as teclas Esc, Enter e Espaço param tudo.
- Uma escolha esquecida por 2 min sem poder subir deixa de valer.

## Por toque

Marcado **Por toque**, nenhum pulso sai depois de Iniciar. Cada clique no botão de um canal faz uma contração, e o repouso passa a ser o descanso mínimo até o próximo clique. "Todos" contrai os canais juntos, e "Soltar" acaba a contração com a rampa de descida. Se o canal começa mais tarde, o botão mostra "Vai contrair", e "Soltar" cancela antes de começar.

A corrente só sobe durante a contração. Se ela acaba, ou é solta, no meio de uma subida, fica a corrente do pulso mais forte que saiu desde a última vez que a pessoa baixou, e o próximo clique começa nela. Se o ponto da barra ainda está acima, a corrente volta a subir aos poucos nesse clique. "Soltar" desiste do ponto. Um ponto escolhido para baixar nunca faz a corrente subir depois.

Contração curta demais é recusada, e a mensagem diz o mínimo. "Subida" e "Ligado firme" precisam somar 0,5 s, para a corrente poder sair do zero. "Ligado firme" precisa de 0,2 s, ou mais com menos de 10 Hz, para todo clique ter um pulso com a força inteira.

## Leitura do músculo (placa T3)

A T3 lê o sinal do músculo pela mesma saída do choque. Quando ela se apresenta, sem energia, a janela ganha a caixa "Leitura do músculo". Com a T2 nada muda.

No PC, um gerador de sinal faz o papel do músculo. **Nunca uma pessoa.** A caixa diz isso em laranja; os outros textos dela são os do aplicativo, e por isso falam em braço e eletrodo. Só rodou com a placa simulada e sinais inventados, e o ensaio com um gerador ainda não foi escrito.

1. **Novo...** cria um perfil. Ele guarda o ponto de disparo de cada movimento, em cada programa.
2. Marque **Por toque** no ensaio e arme. **Aprender** leva de 31 a 45 s e nada contrai: a tela diz, em letra grande, quando relaxar e quando fazer força.
3. **Provar** diz se a força passa do ponto, também sem contrair.
4. Depois de **Iniciar**, marque **Contrair pelo esforço**. O clique no movimento não contrai mais na hora: a placa espera o músculo relaxar, espera a força pelo tempo escolhido, de 3 a 20 s, e só então contrai.

- **Um clique começa no máximo uma contração.** Nada volta a escutar sozinho. A espera só abre com todos os canais em descanso. Outro clique no mesmo botão, ou "Soltar", fecha a espera. Se a tela está sem notícia da placa, fechar a espera para tudo, porque a ordem de fechar podia não chegar.
- **O esforço não muda a corrente.** Se ela ainda subia para o ponto da barra, o clique acaba com essa subida, e o registro diz. Com a espera aberta a barra só baixa. Para subir, pegue a barra ou clique em "+" durante a contração.
- O programa não muda o ponto de disparo. Cada clique em "Mais fácil" ou "Mais difícil" muda 12,5%, sem sair da faixa entre o repouso e o esforço aprendidos.
- Se o tempo acaba três vezes seguidas no mesmo movimento, a tela sugere "Mais fácil" ou aprender de novo. Se numa delas o sinal já passava do ponto, sugere só aprender de novo: com o ponto mais baixo, o repouso sozinho começaria a contração.
- Movimento sem ponto contrai por toque, e o botão diz isso. "Todos" também contrai na hora.
- Cada sessão começa por toque. Parada, falha, queda e fim do ensaio desmarcam a caixa.
- Aprenda de novo a cada sessão e sempre que mexer nos fios da saída. O ponto de outro dia é só uma sugestão.
- Com energia, o perfil não troca. Apagar um perfil pede dois cliques e não tem volta.

Os perfis, até 8, ficam só neste computador, em `%LOCALAPPDATA%\FES-3-CH\perfis.json`, e nunca aparecem no registro. A placa só recebe o ponto, em cada espera. Um arquivo que o programa não entende vale como vazio e não é apagado: ganha outro nome quando o próximo perfil é guardado. Se outro programa está com o arquivo, a tela avisa e não mexe nele; feche a porta e abra de novo para tentar outra vez. Os da placa simulada ficam na pasta `simulada`, ao lado.

O que muda com a sessão ligada vale na hora, mas só vai para o arquivo quando ela acaba: um disco lento prenderia a janela, e o "PARAR TUDO" junto. Com duas janelas do programa abertas, quem grava lê o arquivo antes e só troca nele o que mudou nela.

## Programas tirados de estudos

**Escolher programa** mostra os [15 programas](../programas/LISTA.md) que também estão no aplicativo, com o desenho dos eletrodos. A lista abre dentro da janela, embaixo do "PARAR TUDO", e só sem energia. No PC eles servem só para repetir a forma dos pulsos numa carga artificial.

- O que o estudo não diz fica vazio, e a tela diz o que falta digitar. Só o intervalo entre as duas fases já vem preenchido: 80 µs, o menor da placa, porque nenhum estudo o informa.
- "Ligado firme" é só a parte sem rampas. No aplicativo e na lista, o tempo ligado conta as rampas.
- Se o estudo dá a contração inteira e não as rampas, digite as rampas: o "Ligado firme" se preenche sozinho.
- A duração continua no máximo de 300 s, mesmo quando o estudo usava mais.
- Nos programas por toque cada botão ganha o nome do movimento, como "Abrir" e "Pegar". Com esses nomes, "Todos" fica apagado, para não abrir e fechar a mão ao mesmo tempo.

## Quando algo dá errado

| Na tela | O que fazer |
|---|---|
| FALHA | o motivo está logo embaixo. Siga os passos em laranja, em cima de **Testar**: parada apertada, 15 s, saídas vazias, **Reconhecer a falha** e, só então, soltar a parada. Se eles mandam tirar os 12 V, não faça outra coisa antes |
| NÃO CONFIRMADA | aperte já o botão de parada da placa. O programa continua mandando parar, mas não teve resposta |
| SEM NOTÍCIA DA PLACA | a tela não sabe se há energia. Aperte a parada; depois confira o cabo, a porta e os 12 V |
| Esc não vale agora | outra janela está na frente. Clique em PARAR TUDO ou aperte a parada da placa. A corrente para de subir pela barra, mas uma sequência continua, e uma leitura do músculo também |
| Este computador ficou parado | o PC dormiu ou travou por 1 s ou mais e largou o comando, ou desistiu de pedi-lo. Confira a placa antes de comandar de novo |
| Não fechei | a janela ficou aberta porque a parada não foi confirmada. Aperte a parada da placa e feche de novo |
| DEFEITO NESTE PROGRAMA | aperte a parada, feche a janela e abra de novo. Se era este PC no comando, a placa também para sozinha em até 1,5 s. Com o celular no comando, não |
| OUTRA PLACA | a chave escolhida não é a da placa deste cabo |

Com o [programa de bancada](../firmware/t2/bancada/README.md) gravado na placa, esta porta não funciona, nem o "PARAR TUDO".

## Sequência de ensaio

Um arquivo de texto repete as mesmas correntes, para comparar medidas. Exemplo: [exemplo-470-ohm.txt](exemplo-470-ohm.txt). Uma linha por item; o que vem depois de `#` é comentário.

| Linha | Significado |
|---|---|
| `frequencia 20`, `fase 200`, `intervalo 80` | em Hz e µs |
| `ligado 20`, `repouso 0`, `subida 0`, `descida 0`, `duracao 120` | em segundos |
| `canais 1` ou `canais 1 2` | canais do ensaio |
| `inicio 2 0,5` | o canal 2 começa 0,5 s depois. Não pode passar do `repouso` |
| `modo ciclo` ou `modo toque` | repetir sozinho, que é o normal, ou esperar cada `toque`. Vem antes dos passos |
| `corrente 1 5` | canal 1 em 5 mA pedidos. Sobe no máximo 2 mA por linha. Vale zero, ou de 1 a 50 mA: abaixo de 1 mA não sai pulso |
| `espera 10` | segundos, para medir. Conta depois que a corrente chega ao valor pedido |
| `toque 1` ou `toque 1 2` | no modo toque, uma contração desses canais. Espera o descanso deles acabar |
| `solta` | no modo toque, acaba a contração de todos |

`ligado` é só a parte firme, sem as rampas. No modo toque a corrente só sobe durante a contração: escreva `toque 1` antes de `corrente 1 2`. A placa sobe 5 mA por segundo: se a contração acabar antes de a corrente chegar, a sequência termina e diz em qual canal. Os tempos do programa vão de 0,1 em 0,1 s.

A `duracao` tem de dar para as subidas, as esperas, os descansos entre os toques e a troca de passos. Se não der, o arquivo é recusado, e a mensagem diz a duração que ele aceita, já com uma folga para a placa responder. Com outra janela na frente a sequência continua, para você poder olhar o osciloscópio no computador. Nessa hora o Esc não vale: clique em PARAR TUDO ou aperte a parada da placa.

O arquivo **não testa, não arma, não reconhece falha e não calibra**. Testar, armar e reconhecer a falha são cliques da pessoa. Calibrar só existe no aplicativo do celular. Cada clique em "Armar e rodar" lê o arquivo de novo e roda a sequência uma vez: arma, inicia e sobe a corrente, sem outro clique. Se o arquivo mudou depois de aberto, a tela mostra os valores novos e **não arma**: confira, confirme de novo e clique outra vez. A sequência termina com PARAR, no fim ou antes, se houver parada, falha, recusa, queda da ligação, carga solta, limite de tensão ou qualquer clique que mude a corrente.

## Arquivos e testes

| Pasta | O que tem |
|---|---|
| [nucleo/src](nucleo/src) | tudo o que o programa decide, sem tela. [ligacao.rs](nucleo/src/ligacao.rs): sessão, ordens e parada. [painel.rs](nucleo/src/painel.rs): o que cada clique faz e o que aparece. [passo.rs](nucleo/src/painel/passo.rs): o próximo passo da pessoa. [sequencia.rs](nucleo/src/sequencia.rs), [perfis.rs](nucleo/src/perfis.rs), [programas.rs](nucleo/src/programas.rs) e [textos.rs](nucleo/src/textos.rs). [quadro.rs](nucleo/src/quadro.rs) e [porta.rs](nucleo/src/porta.rs): as mensagens do [protocolo](../protocolo) e a porta serial do Windows |
| [janela/src](janela/src) | a tela. [janela.rs](janela/src/janela.rs) recebe o mouse e o teclado. [quadros.rs](janela/src/quadros.rs) monta as caixas com as peças de [controles.rs](janela/src/controles.rs), [lista.rs](janela/src/lista.rs) e [barra.rs](janela/src/barra.rs). [sistema.rs](janela/src/sistema.rs): o que se pede ao Windows. [panico.rs](janela/src/panico.rs): manda parar se este programa der defeito |
| [nucleo/tests](nucleo/tests) | o núcleo contra os programas reais das duas placas, compilados para o computador |
| [janela/tests](janela/tests) | a janela inteira, numa tela de mentira |

A tela, a porta e o relógio andam na mesma linha de execução. Se a janela travar, os sinais de vida param, e a placa desarma sozinha.

Os programas de [../programas](../programas) e o desenho do braço vão dentro do executável. Mudou um deles, compile de novo.

Os testes conversam com as duas placas simuladas. Compile-as antes, com `firmware/t2/testar.sh` e `firmware/t3/testar.sh`: sem uma delas, os testes que a usam falham e dizem qual falta. É o que acontece na cópia pública com os testes da T3; os outros passam. Sem `--no-fail-fast`, o cargo para no primeiro grupo com falha e não roda o resto. Na pasta `app-pc`:

```powershell
cargo test --no-fail-fast
```

### Veio do Python

Este programa era em Python. O de Rust foi escrito com o método da [rust-anything](https://github.com/erkamyaman/rust-anything): o antigo foi interrogado, as respostas foram gravadas, e o novo responde igual, fora o que mudou de propósito. Uma parte das gravações está em [nucleo/tests/gravado](nucleo/tests/gravado) e os testes a repetem. O arquivo de perfis é o mesmo.
