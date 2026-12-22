# Programa do PC para a placa T2

Janela que mostra os dados da placa e também comanda, pela porta serial J5. **Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.**

> Só rodou no computador, contra a placa simulada. Nunca falou com uma placa de verdade nem com um adaptador serial: nenhuma placa existe ainda.

O botão de parada da placa é a parada principal. Deixe-o ao alcance da mão. O "PARAR TUDO" da tela depende do PC, do cabo e do programa da placa.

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
5. Pôr a carga como na etapa 8 da primeira energização: parada apertada, três luzes ARMADO apagadas, TP3 abaixo de 0,3 V, 15 s de espera.
6. Escrever o ensaio, marcar as confirmações, **Armar** e **Iniciar**. A corrente começa em zero. O primeiro clique em "+" vai a 1 mA, e cada um dos seguintes sobe 0,5 mA. Depois de cada subida, o teclado volta para o "PARAR TUDO": uma tecla presa não sobe a corrente sozinha.

Cada Testar e cada Armar pede a confirmação de novo, e uma marca sem uso vale 60 s. O ensaio dura no máximo 300 s. Nada volta sozinho depois de uma parada, de uma queda ou de uma falha. **Não saia de perto com a placa armada.**

A corrente na tela é a **pedida**. A placa não mede a corrente, e abaixo de 7 mA não dá para saber se a carga está ligada.

## Quando algo dá errado

| Na tela | O que fazer |
|---|---|
| NÃO CONFIRMADA | aperte já o botão de parada da placa. O programa continua mandando parar, mas não teve resposta |
| SEM NOTÍCIA DA PLACA | a tela não sabe se há energia. Aperte a parada; depois confira o cabo, a porta e os 12 V |
| Esc não vale agora | outra janela está na frente. Clique em PARAR TUDO ou aperte a parada da placa |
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
| `corrente 1 5` | canal 1 em 5 mA pedidos. Sobe no máximo 2 mA por linha |
| `espera 10` | segundos, para medir |

O arquivo **não testa, não arma, não reconhece falha e não calibra**. Testar, armar e reconhecer a falha são cliques da pessoa. Calibrar só existe no aplicativo do celular. Cada clique em "Armar e rodar" lê o arquivo de novo e roda a sequência uma vez: arma, inicia e sobe a corrente, sem outro clique. Se o arquivo mudou depois de aberto, a tela mostra os valores novos e **não arma**: confira, confirme de novo e clique outra vez. A sequência termina com PARAR, no fim ou antes, se houver parada, falha, recusa, queda da ligação, carga solta, limite de tensão ou qualquer clique que mude a corrente.

## Arquivos e testes

| Arquivo | O que tem |
|---|---|
| [janela.py](janela.py) | a tela |
| [ligacao.py](ligacao.py) | sessão, ordens e parada, sem tela e sem porta |
| [sequencia.py](sequencia.py) | leitura e execução da sequência |
| [quadro.py](quadro.py), [porta.py](porta.py), [textos.py](textos.py) | mensagens do [protocolo](../protocolo), porta serial do Windows, textos |
| [testes](testes) | o programa contra o programa real da placa, compilado para o computador. Os da janela apertam botões e teclas numa área de trabalho à parte, que não aparece na tela |

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" app-pc/testes/testes.py
```

```powershell
& "$env:LOCALAPPDATA\Programs\KiCad\10.0\bin\python.exe" app-pc/testes/testes_janela.py
```
