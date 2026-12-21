# Peça de teste da caixa T2

Quatro pedaços recortados do modelo da caixa, com as mesmas medidas e folgas. Imprima antes da caixa toda para ver quanto a sua impressora engorda a peça. **Nada foi impresso nem medido ainda.** Os números abaixo são do modelo.

![Peças de teste](imagens/pecas_de_teste.png)

| Arquivo | O que tem | Tamanho | PETG maciço (calculado) |
| --- | --- | --- | --- |
| `canto_base` | canto de trás à direita da base: coluna com furo de 3,4 e rebaixo de 6,4 × 4 para o M3, pino H2 de 2,8 com apoio, saída do cabo do canal 3 com ancoragem e passagem da abraçadeira, rebaixo de um pé de 9,6 | 37,4 × 52,4 × 14,0 mm | 10,5 g |
| `canto_tampa` | o mesmo canto da tampa: anel do encaixe com 0,35 mm de folga e os degraus, coluna com furo de 4,0 × 8 para o inserto, trava de 5,8 com furo de 3,3 sobre o pino H2, metade de cima da saída do cabo, triângulo e CANAL 3 | 37,4 × 52,4 × 19,2 mm | 10,9 g |
| `regua_pinos` | faixa em T do piso da base com os quatro apoios e pinos H1 a H4, na distância real entre eles | 93,5 × 80,0 × 10,5 mm | 5,1 g |
| `placa_botao` | pedaço de 36 × 36 do teto da torre, com o furo de 22,8 do botão, na mesma espessura de 2,4 | 36 × 36 × 2,4 mm | 2,7 g |

Cada pedaço vem em STL e em 3MF, já deitado na face de impressão, a mesma da caixa.

## Como imprimir

- PETG, com o mesmo perfil e a mesma orientação que vai usar na caixa. Os quatro pedaços juntos na mesa.
- Pedaços pequenos esfriam menos entre camadas. Se o fatiador tiver tempo mínimo por camada, deixe ligado.

## O que medir

Meça com paquímetro a 2 mm ou mais da face que ficou na mesa. A primeira camada costuma sair mais larga, o chamado pé de elefante: anote à parte. Nos furos, use brocas como pino-padrão. Nas fendas, use lâmina calibradora.

1. **Quanto engorda cada face:** δ = (medida de fora − medida do modelo) ÷ 2. Use 37,40 e 52,40 nos cantos e 36,00 na placa do botão.
2. **canto_base:** pino de 2,80 (em x e em y), furo de 3,4, rebaixo de 6,4, fenda de 1,90 entre a parede e a coluna, fenda da abraçadeira de 3,2 × 2,0 (passe a abraçadeira comprada), meio furo do cabo de 5,5. Olhe como saíram as pontes do pé e do rebaixo do parafuso.
3. **canto_tampa:** anel de 1,20 de espessura, furo da trava de 3,3, furo do inserto de 4,0. Ponha o inserto a quente.
4. **Monte o canto da tampa no canto da base, sem parafuso.** Centre a tampa com a mão: o pedaço não tem o resto do anel para guiar.
   - Assentou: o anel e o pino passaram.
   - Parou uns 2,5 mm acima: o anel não entrou.
   - Parou uns 1,3 mm acima: o pino não entrou no furo da trava.
5. Depois, ponha um M3 × 16 por baixo, no inserto. Veja se fica fresta entre as paredes, na emenda. Se o inserto ficar saliente, ele apoia na coluna da base e levanta a tampa.
6. **regua_pinos:** meça por fora a distância entre os pinos H1 e H2. No modelo: 85,5 + 2,8 = 88,3 mm. Quando tiver a placa T2, veja se ela entra nos quatro pinos de uma vez. O furo da placa é de 3,2.
7. **placa_botao:** passe o botão Metaltex pelo furo de 22,8 e aperte o anel dele. Anote a força que precisou.

## O que a peça de teste não mostra

- A folga de 0,5 mm entre a torre e a tampa da placa. Calcule: 0,5 − δ da tampa − δ da torre.
- O anel e os insertos da torre: têm o mesmo desenho dos da tampa, então vale o resultado do canto_tampa.
- A pele dos LEDs e o furo PAREAR.
- A rigidez do teto da torre: a placa do botão não tem as paredes em volta.

Se alguma folga não passar, ajuste a medida na caixa e imprima outra peça de teste antes da caixa toda.
