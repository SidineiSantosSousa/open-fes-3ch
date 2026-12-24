# Programa do PC para a placa T2

Janela que mostra os dados da placa e também comanda, pela porta serial J5. **Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.**

> Só rodou no computador, contra a placa simulada. Nunca falou com uma placa de verdade nem com um adaptador serial: nenhuma placa existe ainda.

O botão de parada da placa é a parada principal. Deixe-o ao alcance da mão. O "PARAR TUDO" da tela depende do PC, do cabo e do programa da placa.

Em tela baixa, o meio da janela rola, e acompanha a tecla Tab. O "PARAR TUDO", o estado e as mensagens ficam sempre à vista.

## Antes

- Faça primeiro as etapas 1 a 8 da [primeira energização](../hardware/placa-t2/primeira-energizacao.md), pelo celular. A primeira vez com o PC é a etapa 9.
- Adaptador USB-serial de **3,3 V**. Com um de 5 V a placa pode queimar. As ligações estão em [circuito.md](../hardware/placa-t2/circuito.md#porta-serial-do-pc-j5).
- Com os 12 V desligados, deixe os fios da carga presos nas saídas, com o conector vazio, e as pontas do osciloscópio no lugar: são os passos 1 e 2 da etapa 8. Com a placa ligada só se encaixa o resistor.
- O cabo liga o terra do controle ao computador. Com ele ligado, meça só com **ponta diferencial**, ou com osciloscópio **a bateria e sem cabo USB**, uma ilha por vez.

## Abrir

Só roda no Windows. O Python que vem com o KiCad 10 já tem tudo. Na pasta do projeto:

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\pythonw.exe" app-pc/janela.py
```

Esse é o caminho do KiCad instalado só para um usuário. Instalado para todos, ele costuma ficar em `C:\Program Files\KiCad\10.0\bin`.

Para conhecer a tela sem placa nenhuma, com a placa simulada, compile antes com `firmware/t2/testar.sh`, no Git Bash. O que instalar está em [firmware/t2](../firmware/t2/README.md#compilar-e-testar). Na lista de portas, escolha "Placa simulada":

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" app-pc/testes/simulada.py
```

## Usar

1. Escolher na lista a porta do adaptador e **Abrir a porta**. Nenhuma vem escolhida, porque a porta errada pode ser de outro aparelho. Para saber qual é: olhe a lista sem o adaptador, ligue-o e clique na lista de novo; a porta que apareceu é a dele. A tela já mostra o estado da placa e o "PARAR TUDO" já funciona, mesmo com o celular no comando.
2. **Escolher a chave**: o arquivo `chave-ID.txt` criado para a placa, guardado fora do projeto. Ela fica só na memória, até fechar a janela.
3. **Comandar por este PC** e segurar PAREAR por 3 s, com a haste de plástico. O aplicativo do celular tem de estar fechado: só um comanda por vez. A permissão vale até desligar a placa ou fechar esta janela.
4. **Testar**, com as três saídas vazias. No passo 4, aperte e solte a parada.
5. Pôr a carga como na etapa 8 da primeira energização: parada apertada, três luzes ARMADO apagadas, TP3 abaixo de 0,3 V, 15 s de espera. Depois de encaixar a carga, solte a parada: com ela apertada, as confirmações e o **Armar** ficam apagados.
6. Escrever o ensaio, ou copiar um de [Escolher programa](#programas-tirados-de-estudos). Marcar as confirmações, **Armar** e **Iniciar**. A corrente começa em zero.
7. Subir a corrente na [barra](#a-barra-de-corrente) ou nos botões. O primeiro clique em "+" vai a 1 mA, e cada um dos seguintes sobe 0,5 mA. Depois de cada subida, o teclado volta para o "PARAR TUDO": uma tecla presa não sobe a corrente sozinha.

Cada Testar e cada Armar pede a confirmação de novo, e uma marca sem uso vale 60 s. O ensaio dura no máximo 300 s. Nada volta sozinho depois de uma parada, de uma queda ou de uma falha. **Não saia de perto com a placa armada.**

A corrente na tela é a **pedida**. A placa não mede a corrente, e abaixo de 7 mA não dá para saber se a carga está ligada.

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

## Programas tirados de estudos

**Escolher programa** abre os [15 programas](../programas/LISTA.md) que também estão no aplicativo, com o desenho dos eletrodos. No PC eles servem só para repetir a forma dos pulsos numa carga artificial.

- O que o estudo não diz fica vazio, e a tela diz o que falta digitar. Só o intervalo entre as duas fases já vem preenchido: 80 µs, o menor da placa, porque nenhum estudo o informa.
- "Ligado firme" é só a parte sem rampas. No aplicativo e na lista, o tempo ligado conta as rampas.
- Se o estudo dá a contração inteira e não as rampas, digite as rampas: o "Ligado firme" se preenche sozinho.
- A duração continua no máximo de 300 s, mesmo quando o estudo usava mais.
- Nos programas por toque cada botão ganha o nome do movimento, como "Abrir" e "Pegar". Com esses nomes, "Todos" fica apagado, para não abrir e fechar a mão ao mesmo tempo.

## Quando algo dá errado

| Na tela | O que fazer |
|---|---|
| NÃO CONFIRMADA | aperte já o botão de parada da placa. O programa continua mandando parar, mas não teve resposta |
| SEM NOTÍCIA DA PLACA | a tela não sabe se há energia. Aperte a parada; depois confira o cabo, a porta e os 12 V |
| Esc não vale agora | outra janela está na frente. Clique em PARAR TUDO ou aperte a parada da placa. A corrente para de subir pela barra, mas uma sequência continua |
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
| `inicio 2 0,5` | o canal 2 começa 0,5 s depois |
| `modo ciclo` ou `modo toque` | repetir sozinho, que é o normal, ou esperar cada `toque`. Vem antes dos passos |
| `corrente 1 5` | canal 1 em 5 mA pedidos. Sobe no máximo 2 mA por linha. Vale zero, ou de 1 a 50 mA: abaixo de 1 mA não sai pulso |
| `espera 10` | segundos, para medir. Conta depois que a corrente chega ao valor pedido |
| `toque 1` ou `toque 1 2` | no modo toque, uma contração desses canais. Espera o descanso deles acabar |
| `solta` | no modo toque, acaba a contração de todos |

`ligado` é só a parte firme, sem as rampas. No modo toque a corrente só sobe durante a contração: escreva `toque 1` antes de `corrente 1 2`. A placa sobe 5 mA por segundo: se a contração acabar antes de a corrente chegar, a sequência termina e diz em qual canal. Os tempos do programa vão de 0,1 em 0,1 s.

A `duracao` tem de dar para as subidas, as esperas, os descansos entre os toques e a troca de passos. Se não der, o arquivo é recusado, e a mensagem diz a duração que ele aceita, já com uma folga para a placa responder. Com outra janela na frente a sequência continua, para você poder olhar o osciloscópio no computador. Nessa hora o Esc não vale: clique em PARAR TUDO ou aperte a parada da placa.

O arquivo **não testa, não arma, não reconhece falha e não calibra**. Testar, armar e reconhecer a falha são cliques da pessoa. Calibrar só existe no aplicativo do celular. Cada clique em "Armar e rodar" lê o arquivo de novo e roda a sequência uma vez: arma, inicia e sobe a corrente, sem outro clique. Se o arquivo mudou depois de aberto, a tela mostra os valores novos e **não arma**: confira, confirme de novo e clique outra vez. A sequência termina com PARAR, no fim ou antes, se houver parada, falha, recusa, queda da ligação, carga solta, limite de tensão ou qualquer clique que mude a corrente.

## Arquivos e testes

| Arquivo | O que tem |
|---|---|
| [janela.py](janela.py) | a tela |
| [ligacao.py](ligacao.py) | sessão, ordens e parada, sem tela e sem porta |
| [barra.py](barra.py) | a barra de corrente |
| [sequencia.py](sequencia.py) | leitura e execução da sequência |
| [programas.py](programas.py), [escolha.py](escolha.py) | leitura de [../programas](../programas) e a janela que mostra a lista. Sem essa pasta o resto funciona |
| [quadro.py](quadro.py), [porta.py](porta.py), [textos.py](textos.py) | mensagens do [protocolo](../protocolo), porta serial do Windows, textos |
| [testes](testes) | o programa contra o programa real da placa, compilado para o computador. Os da janela apertam botões e teclas numa área de trabalho à parte, que não aparece na tela |

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" app-pc/testes/testes.py
```

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" app-pc/testes/testes_janela.py
```
