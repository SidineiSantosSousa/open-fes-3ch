# Caixa da placa T2

Caixa em três peças para impressora 3D: base, tampa da placa e torre do botão de parada. Mede 178,8 × 144,8 mm e 52,8 mm de altura, sem contar o botão. Cada peça cabe numa mesa de 220 × 220 mm. **Nada foi impresso ainda.**

![Caixa fechada](imagens/fechada.png)

## Arquivos

- [impressao/](impressao): `base.stl`, `tampa.stl`, `torre.stl` e `caixa.3mf`, já deitados na face de impressão.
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

- A placa, com todas as peças, só toca nos apoios. Sobram 2 mm acima do conversor, que é a peça mais alta.
- Entre a aba das tampas e a base sobram 0,24 mm ou mais em toda a volta. Se a tampa entrar apertada na sua impressora, a folga do encaixe, de 0,25 mm no modelo, precisa aumentar.
- Base, tampa, torre e a maquete do botão Metaltex, com as medidas do catálogo, não se sobrepõem. As malhas dos três STL estão fechadas.
- Quatro pinos de plástico, nas faixas sem cobre, seguram a placa. Quatro apoios ficam sob os cantos marcados PE. **Não troque pino por parafuso de metal.**
- Os parafusos de metal ficam a 13 mm ou mais da borda da placa, medidos no centro do parafuso.
- Os fios não estão no modelo. O de 12 V sobe pela esquerda, por fora da guia, para não passar junto da ilha 3.

## Uso com uma mão

- O botão de parada fica mais alto que o resto e é acionado com a palma. Há dois pés de borracha embaixo dele, para a caixa não tombar ao apertar.
- São seis rebaixos de 10,4 mm no fundo para pés de borracha.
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

PETG para o protótipo, com parede de 2,4 mm e tampa em cor clara, para a luz passar. Use as posições do arquivo. O rebaixo dos parafusos e a passagem das abraçadeiras formam pontes curtas.

- Tampas: 8 parafusos M3 × 16 por baixo, em insertos de latão a quente.
- Placa: encaixa nos pinos; a tampa da placa impede que ela suba.
- Cabos: abraçadeira de até 2,5 mm de largura em cada ancoragem, para o puxão não chegar aos bornes.

## A DEFINIR antes de imprimir a versão final

| Item | Medida usada agora | Por que importa |
| --- | --- | --- |
| Cabos | 5 mm de diâmetro | muda os furos e as ancoragens |
| Insertos M3 | furo de 4,0 mm, 8 mm de profundidade | o encaixe muda de um fabricante para outro |
| Conector das saídas | cabo direto, sem conector no painel | a versão final pode pedir conector protegido contra toque |

São medidas provisórias, não de peças escolhidas. Imprima primeiro um pedaço com o furo do botão, um inserto e um pino. A caixa não foi avaliada contra queda, líquido, fogo nem aquecimento com a placa ligada.
