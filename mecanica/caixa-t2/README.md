# Caixa da placa T2

Caixa em três peças para impressora 3D: base, tampa da placa e torre do botão de parada. Mede 178,8 × 144,8 mm e 52,8 mm de altura, sem contar o botão. Cada peça cabe numa mesa de 220 × 220 mm. **Nada foi impresso ainda.**

![Caixa fechada](imagens/fechada.png)

## Arquivos

- [impressao/](impressao): `base.stl`, `tampa.stl`, `torre.stl` e `caixa.3mf`, já deitados na face de impressão.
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
- Base, tampa, torre e a maquete do botão não se sobrepõem. As malhas dos três STL estão fechadas.
- Quatro pinos de plástico, nas faixas sem cobre, seguram a placa. Quatro apoios ficam sob os cantos marcados PE. **Não troque pino por parafuso de metal.**
- Os parafusos de metal ficam a 13 mm ou mais da borda da placa, medidos no centro do parafuso.
- Os fios não estão no modelo. O de 12 V sobe pela esquerda, por fora da guia, para não passar junto da ilha 3.

## Uso com uma mão

- O botão de parada fica mais alto que o resto e é acionado com a palma. Há dois pés de borracha embaixo dele, para a caixa não tombar ao apertar.
- São seis rebaixos de 10,4 mm no fundo para pés de borracha.
- As saídas têm número e marca gravada: ponto, duas barras e triângulo.
- As luzes aparecem por uma camada fina da tampa, dentro dos anéis. PAREAR é um furo: aperte com um palito de plástico.

## Impressão e montagem

PETG para o protótipo, com parede de 2,4 mm e tampa em cor clara, para a luz passar. Use as posições do arquivo. O rebaixo dos parafusos e a passagem das abraçadeiras formam pontes curtas.

- Tampas: 8 parafusos M3 × 16 por baixo, em insertos de latão a quente.
- Placa: encaixa nos pinos; a tampa da placa impede que ela suba.
- Cabos: abraçadeira de até 2,5 mm de largura em cada ancoragem, para o puxão não chegar aos bornes.

## A DEFINIR antes de imprimir a versão final

| Item | Medida usada agora | Por que importa |
| --- | --- | --- |
| Botão de parada, contato NF | furo de 22,6 mm, 46 mm de profundidade, cabeça de 40 mm | muda a altura da torre |
| Cabos | 5 mm de diâmetro | muda os furos e as ancoragens |
| Insertos M3 | furo de 4,0 mm, 8 mm de profundidade | o encaixe muda de um fabricante para outro |
| Conector das saídas | cabo direto, sem conector no painel | a versão final pode pedir conector protegido contra toque |

São medidas provisórias, não de uma peça escolhida. Imprima primeiro um pedaço com o furo do botão, um inserto e um pino. A caixa não foi avaliada contra queda, líquido, fogo nem aquecimento com a placa ligada.
