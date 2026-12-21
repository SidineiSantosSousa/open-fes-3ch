# Caixa da placa T2

Caixa em três peças para impressora 3D: base, tampa da placa e torre do botão de parada. Mede 179,1 × 144,8 mm. A torre do botão tem 52,8 mm de altura, sem contar o botão, e a parte da placa tem 28,4 mm. Cada peça cabe numa mesa de 220 × 220 mm. **Nada foi impresso ainda.**

![Caixa fechada](imagens/fechada.png)

## Arquivos

- [impressao/](impressao): `base.stl`, `tampa.stl`, `torre.stl` e `caixa.3mf`, já deitados na face de impressão.
- [impressao/teste/](impressao/teste/LEIA-ME.md): peça de teste em quatro pedaços pequenos, cerca de 29 g, com o que medir. Imprima antes da caixa.
- [desenho/caixa-cotas.pdf](desenho/caixa-cotas.pdf): desenho com as cotas, em sete folhas A3, feito no CADCraft. [caixa-cotas.dxf](desenho/caixa-cotas.dxf) é o mesmo desenho para editar. Imprima em 100%, sem ajustar à página: as vistas 1:1 saem no tamanho real.
- [caixa.sc](caixa.sc): projeto do SolidCraft, para mudar as medidas. [caixa.step](caixa.step) abre em outros programas.

## Onde fica cada coisa

| Lado | O que sai |
| --- | --- |
| Esquerda | botão de parada, em frente ao borne J2 |
| Frente | canais 1 e 2, com uma divisória entre os fios |
| Fundo | canal 3 à direita e entrada de 12 V à esquerda, com uma divisória entre eles |
| Direita | nada: é o lado da antena do Bluetooth. Não encoste metal nem passe fio aqui |

## Conferido no modelo do computador

- A placa, com todas as peças, só toca nos apoios. Sobram 5 mm acima do conversor, que é a peça mais alta, para a tampa poder ceder um pouco e o conversor ficar um pouco alto na solda.
- Os pinos da tampa que prendem a placa têm 5,8 mm de diâmetro. Na ponta, um furo de 3,3 mm encaixa no pino de 2,8 mm da base. Nenhuma peça da placa fica a menos de 1,3 mm da tampa.
- O encaixe das tampas na base é um anel contínuo, com 0,35 mm de folga em toda a volta. Entre a torre e a tampa da placa sobram 0,5 mm.
- O anel sai da impressora sem suporte: três degraus, mais em pé que 45 graus, o ligam à parede.
- Base, tampa, torre e a maquete do botão Metaltex, com as medidas do catálogo, não se sobrepõem. As malhas dos três STL estão fechadas.
- Quatro pinos de plástico, nas faixas sem cobre, seguram a placa. Quatro apoios ficam sob os cantos marcados PE. **Não troque pino por parafuso de metal.**
- Os parafusos de metal ficam a 13 mm ou mais da borda da placa, medidos no centro do parafuso.
- Os fios não estão no modelo. O de 12 V sobe pela esquerda, por fora da guia, para não passar junto da ilha 3.

## Testes de montagem no modelo 3D

Uma bateria de 97 testes monta e desmonta a caixa no modelo 3D, com a placa T2 dentro. Ela confere a ordem de montagem, as folgas, o acesso aos parafusos e bornes, a impressão e a estabilidade. **Nada foi medido em peça impressa.** Os critérios de folga são escolhas dos testes, não normas.

Resultado em 21/12/2026: 66 passaram, 24 pedem atenção, 6 falharam e 1 não dá para medir no modelo (o tempo de impressão).

- **Os 6 que falharam** supõem que a impressora faz cada face 0,2 mm maior. Nesse caso o encaixe das tampas, os pinos, as travas e o furo do botão ficam justos ou não entram. Por isso, imprima antes a [peça de teste](impressao/teste/LEIA-ME.md).
- **A maior parte das atenções** depende de peças ainda A DEFINIR: cabo, inserto, abraçadeira, pés de borracha e o próprio botão.
- **Tombamento (calculado):** apertar no centro do botão não tomba a caixa. Apertar bem na borda da cabeça tomba com cerca de 21 N. Um empurrão de lado no alto do botão, de cerca de 1,2 N, já tomba a caixa se os pés não escorregarem antes. O atrito dos pés ainda está A DEFINIR.

## Uso com uma mão

- O botão de parada fica mais alto que o resto e é acionado com a palma. Há dois pés de borracha embaixo dele, para a caixa não tombar ao apertar.
- São seis rebaixos de 9,6 mm no fundo para pés de borracha.
- As saídas têm número e marca gravada: ponto, duas barras e triângulo.
- As luzes aparecem por uma camada fina da tampa, dentro dos anéis. PAREAR é um furo: aperte com um palito de plástico.

## Botão de parada

Botão Metaltex **P20AKR-R-1B**, vermelho, de 40 mm: trava ao apertar e gira para destravar. Troque o bloco de contato dele pelo **M20-1B/D**.

- **Por que trocar:** a placa passa só 5 V por esse contato. O [catálogo da Metaltex](https://metaltex.com.br/assets/produtos/pdf/p20.pdf) só informa o mínimo de 5 V e 5 mA para o bloco /D, que tem banho de ouro. Para o bloco comum, o campo está vazio.
- **Corrente:** o catálogo dá 2,7 A em 24 V CC (DC-13) e 10 A térmicos. Na placa passam até cerca de 0,9 A em uso, e o circuito limita em 1,1 a 1,4 A (calculado).
- **Contato:** 1 NF com ruptura positiva, resistência inicial abaixo de 50 mΩ. Use só o bloco NF, marcado 1B, nunca o 1A.
- **Medidas do catálogo:** furo de 22,5 mm, 42 mm atrás do painel, 31,5 mm acima dele. Sobram 6 mm até o fundo da caixa. Com o botão, a altura total fica perto de 84 mm.
- **Posição:** o lado de 40 mm do suporte fica no sentido esquerda-direita da caixa, o mais estreito da torre (46 mm). Girado em 90 graus, ele bate nas colunas dos parafusos.
- **A confirmar com o botão na mão:** a espessura máxima de painel, que o catálogo não informa (aqui são 2,4 mm), o aperto do anel no plástico impresso e a força para apertar.

Antes de montar, confira com o multímetro: solto, conduz; apertado, abre e continua aberto até girar.

## Impressão e montagem

PETG para o protótipo, com parede de 2,4 mm e tampa em cor clara, para a luz passar. Use as posições do arquivo. O rebaixo dos parafusos, os rebaixos dos pés e a passagem das abraçadeiras formam pontes de até 9,6 mm. No `caixa.3mf` as três peças vêm lado a lado; base e tampa não cabem juntas numa mesa de 220 mm.

- Tampas: 8 parafusos M3 × 16 por baixo, em insertos de latão a quente.
- Placa: encaixa nos pinos; a tampa da placa impede que ela suba.
- Cabos: abraçadeira de até 2,5 mm de largura e 2 mm de espessura em cada ancoragem, para o puxão não chegar aos bornes. O furo da parede tem 5,5 mm para cabo de 5 mm.

## A DEFINIR antes de imprimir a versão final

| Item | Medida usada agora | Por que importa |
| --- | --- | --- |
| Cabos | 5 mm de diâmetro | muda os furos e as ancoragens |
| Insertos M3 | furo de 4,0 mm, 8 mm de profundidade | o encaixe muda de um fabricante para outro |
| Conector das saídas | cabo direto, sem conector no painel | a versão final pode pedir conector protegido contra toque |
| Quanto a impressora engorda a peça | peça no tamanho do modelo | com 0,2 mm a mais por face, o encaixe, as travas, os pinos e o furo do botão ficam justos ou não entram |

São medidas provisórias, não de peças escolhidas. Imprima primeiro a [peça de teste](impressao/teste/LEIA-ME.md): ela tem o furo do botão, um inserto, os pinos e um canto do encaixe. A caixa não foi avaliada contra queda, líquido, fogo nem aquecimento com a placa ligada.
