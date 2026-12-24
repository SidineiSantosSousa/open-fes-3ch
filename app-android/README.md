# Aplicativo Android

Comanda a placa T2 por Bluetooth. Kotlin e Jetpack Compose, do Android 12 em diante.

> **Só para bancada, com carga artificial. Não ligar em pessoas.**
> Esta versão só rodou no emulador do Android. Uma anterior, sem a barra, os desenhos e o modo por toque, rodou também num Redmi Note 14 5G com Android 16. Sempre contra a placa simulada, pelo cabo. Nunca conversou por Bluetooth nem comandou uma placa de verdade.

## O que ele faz

- Lê o código QR da caixa e conecta só no aparelho com aquela chave.
- Conduz o teste de partida. No meio, a pessoa aperta e solta a parada física.
- Traz [15 programas copiados de estudos publicados](../programas/LISTA.md), separados pelo tempo desde o AVC. Cada um tem fonte, resultado, o que o artigo não diz e um desenho de onde ficavam os eletrodos, na mão direita ou na esquerda. São registros, **não recomendações**. O botão "Abrir o estudo" leva ao artigo, menos durante a sessão.
- Os ajustes vêm travados pelo programa. A pessoa pode destravar e mudar frequência, duração da fase, intervalo, rampas, tempo ligado, repouso e duração da sessão.
- A corrente de cada canal começa em zero e sobe aos poucos, por uma barra deslizante ou pelos botões "−" e "+".
- Em três programas a contração espera um toque: um botão grande para cada movimento, como "Abrir" e "Pegar". Um toque faz uma contração.
- "Parar todos" fica sempre na tela, no mesmo lugar. Depois de parada, falha ou queda da conexão, nada volta sozinho.
- Com o app fora da tela ou a tela apagada, a sessão continua, e a notificação leva um botão "Parar todos".
- Os botões principais ficam ao alcance de uma mão só, com escolha do lado.
- Tem uma demonstração sem aparelho.

A placa não mede a corrente. O app mostra sempre a corrente **pedida**.

## A barra de corrente

```text
  0 mA            20,0 mA                          50 mA
  |-----------------|||-----------------------------|
```

A barra vai de zero a 50 mA, o maior pedido que a placa aceita.

- **Só vale começando na alça.** Tocar em outro ponto da barra não muda nada, e rolar a tela por cima dela, mesmo com o dedo meio torto, também não.
- **Para cima, a corrente vai atrás devagar**, no máximo 5 mA por segundo. Ela só sobe durante a contração. No descanso, ou se a notícia do aparelho atrasa, ela espera, e a tela mostra "até 20,0 mA". Com dois ou três canais subindo juntos, cada um sobe mais devagar.
- **Para baixo, muda na hora.** Se a ordem se perder no rádio, ela vai de novo sozinha até o aparelho confirmar. Vale também para "−", "Zerar" e "Soltar". No simulador isso levou de 0,3 a 0,7 s, e cerca de 1 s com o rádio bem lento. Um toque em "Contrair" logo depois de baixar espera essa confirmação, para a contração já começar na corrente nova. Se ela não vier em 1 s, a contração não acontece, e o app avisa. "Soltar" e sair da tela cancelam essa espera.
- **A subida acaba, e nada volta a subir sozinho**, com "−" (que também baixa 0,5 mA), "Zerar", "Soltar", app fora da tela ou falta de notícia do aparelho. Uma ordem recusada também acaba a subida, menos a que chega quando a contração já terminou: essa espera a próxima contração. Também acaba com eletrodo solto, quando a placa zera o canal, e no limite de tensão, quando ela baixa um pouco sozinha. No limite, com o dedo ainda na barra, a corrente só baixa. Para subir de novo, baixe um pouco, solte e pegue a barra outra vez. "Parar todos" para tudo.
- **Por toque, cada toque começa na corrente que já saiu.** Se a contração acaba, ou é solta, no meio da subida, fica a corrente do pulso mais forte que saiu desde a última vez que a pessoa baixou. O registro anota a corrente quando ela para de vez. Se o ponto da barra ainda está acima, a corrente volta a subir aos poucos no toque seguinte. "Soltar" desiste do ponto. Um ponto escolhido para baixar nunca faz a corrente subir depois.
- Uma escolha esquecida por 2 min sem poder subir deixa de valer.

Quem usa leitor de tela usa os botões, que fazem a mesma coisa.

## Pastas

| Pasta | O que tem |
|---|---|
| [nucleo](nucleo) | mensagens, chave, controle da sessão, programas e um aparelho fictício. Kotlin puro, sem Android. Os programas vêm de [../programas](../programas) na hora de compilar |
| [app](app) | telas, Bluetooth, leitor de QR, notificação e dados guardados |

## Compilar e testar

Precisa do JDK 21 e do Android SDK 36. Os testes do `nucleo` também usam GCC, CMake e Ninja, porque conversam com o programa da placa, em [../firmware/t2](../firmware/t2), compilado para o computador.

```bash
./gradlew :app:assembleDebug
```

```bash
./gradlew :nucleo:test :app:testDebugUnitTest :app:lintDebug
```

Com um emulador ou celular ligado:

```bash
./gradlew :app:connectedDebugAndroidTest
```

## Usar com a placa simulada

Abre a placa simulada em tempo real:

```bash
./gradlew :nucleo:placaNaRede --console=plain -q
```

Num celular ligado por USB, faça antes:

```bash
adb reverse tcp:7700 tcp:7700
```

Abre o app já apontado para ela:

```bash
adb shell am start -n br.fes.mao/br.fes.app.TelaPrincipal --ez rede true
```

Digite `parear` na janela da placa simulada se o app não conectar. A lista de ordens, com defeitos para provocar, aparece ao abrir. A chave dela é pública e só serve para teste. Esse caminho não existe na versão final do app.

## Testado num celular de verdade

Redmi Note 14 5G, Android 16, HyperOS 3, com a placa simulada no computador:

- teste de partida, programa, armar, iniciar, subir a corrente e parar;
- "Parar todos" na notificação, com o app fora da tela;
- sessão de 60 s com a tela apagada, sem cair;
- queda da conexão: a placa simulada parou sozinha e nada religou;
- leitura de um código QR de teste com a câmera;
- busca por Bluetooth, que procurou por 20 s e não tinha caixa para achar. A frase "Não encontrei a caixa" veio depois e só foi vista no emulador.

O que veio depois só rodou no emulador: programas por toque, desenhos dos eletrodos e barra de corrente. O app e o programa da placa mudaram juntos: um app antigo não conversa com a placa nova.

## Falta conferir

- Programas por toque, desenhos e barra num celular de verdade.
- Bluetooth com o módulo PB-03F de verdade, e o alcance.
- Leitura do código QR impresso na etiqueta. Só foi lido na tela de um computador.
- Uso com leitor de tela (TalkBack) ouvido por uma pessoa.
