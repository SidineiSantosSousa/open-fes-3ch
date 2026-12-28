# Placa T2: esquema, layout e testes de bancada

> **Só para bancada, com carga artificial. Não ligar em pessoas.**
> Nada foi fabricado nem medido.

- [esquema-placa-t2.pdf](esquema-placa-t2.pdf): 18 páginas, para ler sem instalar nada. As dos canais 2 e 3 repetem as do canal 1.
- [fes-t2.kicad_pro](fes-t2.kicad_pro): esquema e placa, para abrir no KiCad 10.
- [fes-t2.kicad_pcb](fes-t2.kicad_pcb): layout de quatro camadas. [fes-t2.kicad_dru](fes-t2.kicad_dru) tem as regras de distância, inclusive os 8 mm entre canais.
- [circuito.md](circuito.md): como o circuito funciona, os pinos para medir, a serial do PC, como medir sem juntar os canais e a regra da carga de teste.
- [primeira-energizacao.md](primeira-energizacao.md): passo a passo para ligar a placa pela primeira vez, por partes.
- [regras-do-programa.md](regras-do-programa.md): o que o circuito exige do STM32, o teste de partida e os testes de bancada.

| Folha | O que tem |
|---|---|
| [fes-t2.kicad_sch](fes-t2.kicad_sch) | visão geral e ligação entre as folhas |
| [energia.kicad_sch](energia.kicad_sch) | entrada de 12 V, 5 V, parada física e chave dos 5 V das ilhas |
| [controle.kicad_sch](controle.kicad_sch) | STM32, módulo Bluetooth, conector de gravação e serial do PC |
| [canal.kicad_sch](canal.kicad_sch) | uma ilha, usada três vezes, com as quatro folhas abaixo |
| [canal-energia.kicad_sch](canal-energia.kicad_sch) | conversor isolado e tensões da ilha |
| [canal-comandos.kicad_sch](canal-comandos.kicad_sch) | seis optoacopladores |
| [canal-saida.kicad_sch](canal-saida.kicad_sch) | limitadores, ponte e saída |
| [canal-cortes.kicad_sch](canal-cortes.kicad_sch) | cinco cortes e a trava |

O primeiro algarismo do número da peça é o canal: R120, R220 e R320 são a mesma peça nos canais 1, 2 e 3. Números abaixo de 100 são das folhas energia e controle, que ficam fora das ilhas.

Na folha do controle, cada pino usado do STM32 traz a função entre parênteses, como `PB6(USART1_TX)`. Os nomes são os do CubeMX. Para escolher outra no KiCad: botão direito no pino e **Função do pino**. Isso só muda o texto do esquema: quem configura o pino é o [programa](../../firmware/t2/placa/placa_t2.c).

As regras elétricas e as da placa, no KiCad, não dão nenhum aviso. Está desligado de propósito o aviso de diferença entre as peças da placa e a biblioteca `fes.pretty`: riscos brancos que se encostavam foram tirados só na placa. **Não atualize as peças pela biblioteca.** Também de propósito, as vias podem ficar embaixo do QR do verso (regra `qr_sobre_vias`, em `fes-t2.kicad_dru`): o KiCad pede 1 mm livre em volta dele, e isso continua valendo para pinos e textos.

Essas regras conferem as ligações e as distâncias do desenho. **Não provam que o circuito é seguro nem que funciona**. O que ainda está em aberto está no [README principal](../../README.md#o-que-falta-provar).

Os testes de bancada ainda têm valores **A DEFINIR** e nunca foram feitos numa placa. Um deles, o do corte do capacitor, usa um [programa de bancada](../../firmware/t2/bancada/README.md) próprio, testado só no computador.

**Só energize seguindo a [primeira energização](primeira-energizacao.md).** O roteiro nunca foi executado: ninguém tem uma placa destas ainda.

Os arquivos para fabricar estão em [jlcpcb](../../jlcpcb). O pedido, a caixa, a ligação e o histórico estão na [página da T2](../../PLACA-T2.md).

## Bibliotecas

[fes.kicad_sym](fes.kicad_sym) e [fes.pretty](fes.pretty) partem das [bibliotecas oficiais do KiCad](https://www.kicad.org/libraries/license/), com mudanças. O encapsulamento DCDC_SIP7_H_S-2W e os símbolos H0524S-2WR2 e PB-03F foram desenhados para este projeto. As partes que vêm do KiCad seguem a licença CC BY-SA 4.0 com a exceção dele para projetos. O resto segue a [licença MIT](../../LICENSE).

Os modelos 3D do conversor, do borne, do módulo PB-03F e do botão não estão publicados: essas peças aparecem sem corpo na vista 3D.
