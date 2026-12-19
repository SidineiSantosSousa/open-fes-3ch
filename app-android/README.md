# Aplicativo Android

Comanda a placa T2 por Bluetooth. Kotlin e Jetpack Compose, do Android 12 em diante.

> **Só para bancada, com carga artificial. Não ligar em pessoas.**
> Rodou no emulador do Android e num Redmi Note 14 5G com Android 16, sempre contra a placa simulada, pelo cabo. Nunca conversou por Bluetooth nem comandou uma placa de verdade.

## O que ele faz

- Lê o código QR da caixa e conecta só no aparelho com aquela chave.
- Conduz o teste de partida. No meio, a pessoa aperta e solta a parada física.
- Traz programas copiados de estudos publicados, com fonte, resultado e o que o artigo não diz. São registros, **não recomendações**.
- Os ajustes vêm travados pelo programa. A pessoa pode destravar e mudar frequência, duração da fase, intervalo, rampas, tempo ligado, repouso e duração da sessão.
- A corrente de cada canal começa em zero e sobe aos poucos.
- "Parar todos" fica sempre na tela, no mesmo lugar. Depois de parada, falha ou queda da conexão, nada volta sozinho.
- Com o app fora da tela ou a tela apagada, a sessão continua, e a notificação leva um botão "Parar todos".
- Os botões principais ficam ao alcance de uma mão só, com escolha do lado.
- Tem uma demonstração sem aparelho.

A placa não mede a corrente. O app mostra sempre a corrente **pedida**.

## Pastas

| Pasta | O que tem |
|---|---|
| [nucleo](nucleo) | mensagens, chave, controle da sessão, programas e um aparelho fictício. Kotlin puro, sem Android |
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

## Falta conferir

- Bluetooth com o módulo PB-03F de verdade, e o alcance.
- Leitura do código QR impresso na etiqueta. Só foi lido na tela de um computador.
- Uso com leitor de tela (TalkBack) ouvido por uma pessoa.
