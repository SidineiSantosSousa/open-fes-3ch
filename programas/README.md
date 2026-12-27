# Programas tirados de estudos

Programas de estimulação da mão depois do AVC, copiados de estudos publicados. Cada um traz os números do estudo, o resultado, o que o artigo não diz e um desenho de onde ficavam os eletrodos.

**[Ver os 15 programas e os desenhos](LISTA.md)**

> **São registros do que foi estudado, não recomendação.** A placa é só para carga artificial e nenhuma existe ainda. A escolha para uma pessoa cabe a um profissional de saúde.

| Arquivo | O que tem |
|---|---|
| [programas.json](programas.json) | os programas. O [aplicativo](../app-android), o [programa do PC](../app-pc) e a lista leem este arquivo |
| [braco.json](braco.json) | o desenho do antebraço e da mão, feito para este projeto por [braco.py](braco.py) |
| [desenhos.py](desenhos.py) | gera os desenhos da pasta [imagens](imagens) |
| [LISTA.md](LISTA.md) | a página com os programas e os desenhos. Quem a escreve é o [programa do PC](../app-pc/nucleo/examples/lista.rs) |

A placa não conhece os programas. Ela recebe só os números, confere cada um e recusa o que passa dos limites dela. O protocolo está em [../protocolo](../protocolo).

## O que a pesquisa diz da fase crônica

Fase crônica é a que vem depois de 6 meses do AVC. Busca feita em dezembro de 2026.

- **O estímulo entra como ajuda.** A diretriz americana de 2026 diz que ele pode ser considerado para fraqueza moderada a grave de punho e mão, numa recomendação fraca. A recomendação forte é treinar tarefas muitas vezes. [Diretriz](https://talkbank.org/rhd/publications/papers/Richards26.pdf)
- **Comparado com não fazer nada, ele ajuda. Somado ao mesmo treino, o ganho extra é pequeno**, e depois que o tratamento acaba já não é certo. A maioria desses estudos é de perna. [Cochrane, 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12703829)
- **Muito tempo depois do AVC, as revisões discordam.** [Uma de 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5331643) não achou ganho claro depois de 1 ano. [Outra, de 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC8904887), não achou depois de 6 meses, juntando braço e perna. A da Cochrane não viu diferença entre as fases. Os autores de [um ensaio de 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5039083) não esperam ganho importante depois de 2 anos.
- **Quem já começa algum movimento da mão costuma ganhar mais.** [Revisão, 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5683854)
- **Ligar em ciclo ou pelo sinal do próprio músculo deu resultado parecido**, em grupos pequenos. [De Kroon, 2008](https://pubmed.ncbi.nlm.nih.gov/18678569/)
- **Estimular também os músculos que fecham a mão não foi melhor** do que só os que abrem. [De Kroon, 2004](https://pubmed.ncbi.nlm.nih.gov/15277960/)
- **Nenhuma revisão lida separa o AVC isquêmico.** Os estudos só com ele são pequenos.
- **Poucos estudos olham muitos anos depois do AVC.** Quase todos juntam quem teve o AVC há 6 meses com quem teve há anos. Nenhum ensaio com sorteio encontrado reuniu só AVC isquêmico de vários anos e comparou o estímulo na mão com o mesmo treino sem ele. Dos programas daqui, os de tempo médio mais longo são os de Cauraugh, quase 5 anos, de Stowe, 4,6 (conta nossa), só com AVC isquêmico, e de Kimberley, quase 3.
- **O ganho nem sempre dura.** Ainda havia ganho 3 meses depois em [um estudo com muitas horas de treino](https://pmc.ncbi.nlm.nih.gov/articles/PMC6625035), e 6 meses depois em [Knutson, 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5039083) e [2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC12616541); neste último, quem só treinou tarefas também manteve o seu. Em [Stowe](https://pmc.ncbi.nlm.nih.gov/articles/PMC3592334) parte sumiu em 2 semanas. Em dois estudos pequenos, com [3](https://pmc.ncbi.nlm.nih.gov/articles/PMC3961574) e [8](https://pmc.ncbi.nlm.nih.gov/articles/PMC6234834) pessoas, boa parte do ganho sumiu em 3 meses.
- **Os números mais usados:** 30 a 50 Hz, pulso de 200 a 300 µs, rampas de 1 a 2 s, 5 a 10 s ligado e 5 a 25 s de descanso.
- **Problemas relatados:** irritação da pele, dor na mão, no braço ou no ombro e uma queimadura pequena. Muitos estudos não dizem nada sobre isso.

As fontes lidas não permitem o estímulo com marca-passo ou outro implante eletrônico, com trombose, sobre ou perto de câncer, em pele ferida, inchada, infectada ou inflamada, na frente do pescoço, na cabeça ou atravessando o peito. Sobre gravidez, sangramento, cirurgia ou fratura recente no lugar e má circulação no braço elas divergem, e aqui vale não usar. Doença do coração, epilepsia, metal no braço e pele sem sensibilidade precisam de um médico. Sobre o metal elas também divergem: a revisão de 2010 aceita, menos sobre grampos na pele, e [Kapadia, 2020](https://doi.org/10.3389/fnins.2020.00718), não. [FDA](https://www.fda.gov/media/71804/download), [revisão de 2010](https://pmc.ncbi.nlm.nih.gov/articles/PMC3031347), [guia do NESS H200](https://manualzilla.com/doc/5725932/user-s-guide)

## Como os números foram conferidos

Cada estudo foi lido duas vezes por leitores de inteligência artificial, um sem ver o que o outro anotou. Só entrou o que os dois leram igual. Depois, um terceiro leitor comparou cada ficha com o artigo. **Nenhuma pessoa conferiu ainda:** isso precisa ser feito antes de qualquer uso além da bancada.

- **O que o artigo não diz fica vazio.** O aplicativo não sugere valor: pede para digitar e mostra que foi escolha da pessoa.
- **Nenhum programa traz corrente.** Ela começa em zero, e a pessoa sobe.
- **Duração do pulso.** Quase nenhum artigo diz se ela é de cada fase ou do pulso inteiro, e isso dobra a carga. O aplicativo pergunta, e a de menor carga vem primeiro. Quando a placa só consegue fazer uma das duas, a tela diz qual sobrou.
- **Tempo ligado.** Ele conta as rampas. Quando o artigo não diz se elas estão dentro, contam como incluídas, que é a leitura com menos estímulo.
- **Intervalo entre as duas fases.** Nenhum artigo informa. O valor é o mínimo da placa, 80 µs.

## Os desenhos

Quase todo estudo diz só o nome do músculo. Nesse caso o lugar veio de outra fonte, escrita ao lado, e a borda do eletrodo é tracejada. O ponto certo muda de pessoa para pessoa, e até de um dia para o outro. O desenho não marca polo positivo nem negativo, porque a placa inverte a corrente a cada pulso.

## Programas por toque

Em três destes programas a contração não vinha em ciclo: começava pelo sinal elétrico do músculo, pelo sinal do cérebro ou por um gesto de outra parte do corpo. A placa T2 não lê nenhum deles. A T3, a próxima versão da placa, só lê o do músculo; a cópia pública do projeto ainda não traz o circuito nem o programa dela. Aqui, um toque no celular ou no PC faz uma contração. **Nenhum dos três estudos testou isso**, e cada programa avisa.

## O que ficou de fora

| O quê | Por quê |
|---|---|
| Estímulo comandado por uma luva na mão boa ([Knutson, 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5039083) e [2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC12616541)) | a placa não tem entrada para a luva |
| Estímulo que só faz formigar, com pulsos de 1 ms por 2 h ([exemplo](https://pmc.ncbi.nlm.nih.gov/articles/PMC4873453)) | a placa faz pulsos de até 0,5 ms por fase. Com 4 h de treino por dia o ganho ainda aparecia 1 mês depois. Com 30 min, em [outro estudo](https://kclpure.kcl.ac.uk/ws/files/125335388/Fleming_et_al_revised.pdf), ele sumiu em 3 meses |
| Estudos sem frequência, duração do pulso ou tempos | faltam números demais para repetir |
| Um estudo de 2021 retirado pela revista | não é fonte |

## Mudar ou acrescentar um programa

1. Edite `programas.json`. Tempos em segundos, `ligado` com as rampas. O que o artigo não diz não se escreve. O que ele dá em dois extremos vai em `faixas`. Quando o aparelho não chega ao valor do artigo, explique em `notas`, numa frase.
2. Em `eletrodos`, `x` e `y` são milímetros no desenho da mão direita: `x` a partir do meio do punho, negativo do lado do polegar; `y` a partir da ponta do dedo médio. Para achar um músculo a partir de "% do cotovelo ao punho" e "% da volta do braço", use `python desenhos.py onde 33 22`.
3. Rode `python desenhos.py`, para os desenhos, e na pasta [app-pc](../app-pc) `cargo run --example lista`, para a página [LISTA.md](LISTA.md). Depois compile de novo o aplicativo e o programa do PC, que levam `programas.json` e `braco.json` dentro, e rode os testes deles: conferem se a placa aceita cada programa, em todas as etapas.

Para o `desenhos.py` serve qualquer Python 3, também o que vem com o KiCad.
