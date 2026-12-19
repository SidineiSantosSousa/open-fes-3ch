"""QR code versão 3, correção M, modo byte (ISO/IEC 18004): até 42 letras. É o que cabe a chave de um aparelho.

Rodar este arquivo direto mostra os exemplos de app-android/nucleo/src/test/resources/qr-falsos.txt, todos com chaves falsas.
"""
import base64, hashlib

LADO, DADOS, CORRECAO = 29, 44, 26
MASCARAS = (
    lambda l, c: (l + c) % 2, lambda l, c: l % 2, lambda l, c: c % 3, lambda l, c: (l + c) % 3,
    lambda l, c: (l // 2 + c // 3) % 2, lambda l, c: l * c % 2 + l * c % 3,
    lambda l, c: (l * c % 2 + l * c % 3) % 2, lambda l, c: ((l + c) % 2 + l * c % 3) % 2,
)


def vezes(a, b):
    """Produto no corpo de 256 elementos do padrão (0x11D)."""
    r = 0
    while b:
        r ^= a if b & 1 else 0
        a = a << 1 ^ (0x11D if a & 0x80 else 0)
        b >>= 1
    return r


def correcao(dados):
    """Reed-Solomon: resto da divisão pelo polinômio de raízes 1, 2, 4, ..."""
    g, raiz = [1], 1
    for _ in range(CORRECAO):
        g = [a ^ vezes(b, raiz) for a, b in zip(g + [0], [0] + g)]
        raiz = vezes(raiz, 2)
    r = list(dados) + [0] * CORRECAO
    for i in range(len(dados)):
        f = r[i]
        for j, x in enumerate(g):
            r[i + j] ^= vezes(x, f)
    return bytes(r[-CORRECAO:])


def palavras(texto):
    t = texto.encode("ascii")
    if len(t) > DADOS - 2:
        raise ValueError("texto longo demais para este QR code")
    bits = f"0100{len(t):08b}" + "".join(f"{x:08b}" for x in t) + "0000"
    d = int(bits, 2).to_bytes(len(bits) // 8, "big")
    d = (d + b"\xec\x11" * DADOS)[:DADOS]
    return d + correcao(d)


def base():
    """Partes fixas. O que fica em None recebe dados; o formato entra depois, sobre os zeros reservados."""
    m = [[None] * LADO for _ in range(LADO)]
    for l0, c0 in (0, 0), (0, LADO - 7), (LADO - 7, 0):
        for l in range(max(0, l0 - 1), min(LADO, l0 + 8)):
            for c in range(max(0, c0 - 1), min(LADO, c0 + 8)):
                m[l][c] = int(max(abs(l - l0 - 3), abs(c - c0 - 3)) not in (2, 4))
    for l in range(20, 25):
        for c in range(20, 25):
            m[l][c] = int(max(abs(l - 22), abs(c - 22)) != 1)
    for i in range(8, LADO - 8):
        m[6][i] = m[i][6] = 1 - i % 2
    for par in lugares_formato():
        for l, c in par:
            m[l][c] = 0
    m[LADO - 8][8] = 1
    return m


def lugares_formato():
    """As duas cópias de cada um dos 15 bits, do mais para o menos significativo."""
    a = [(8, c) for c in (0, 1, 2, 3, 4, 5, 7, 8)] + [(l, 8) for l in (7, 5, 4, 3, 2, 1, 0)]
    b = [(LADO - 1 - i, 8) for i in range(7)] + [(8, LADO - 8 + i) for i in range(8)]
    return list(zip(a, b))


def formato(mascara):
    d = r = mascara                                     # correção M = 00
    for _ in range(10):
        r = r << 1 ^ (0x537 if r & 0x200 else 0)
    return (d << 10 | r) ^ 0x5412


def pontos(m):
    """Quanto o desenho atrapalha a leitura, pelas quatro regras do padrão."""
    n = 0
    for linha in m + [list(x) for x in zip(*m)]:
        t = "".join(map(str, linha))
        for corrida in t.replace("01", "0 1").replace("10", "1 0").split():
            n += len(corrida) - 2 if len(corrida) >= 5 else 0
        for i in range(LADO - 10):
            n += 40 * (t[i:i + 11] in ("10111010000", "00001011101"))
    for l in range(LADO - 1):
        for c in range(LADO - 1):
            n += 3 * (m[l][c] == m[l][c + 1] == m[l + 1][c] == m[l + 1][c + 1])
    return n + 10 * (abs(20 * sum(map(sum, m)) - 10 * LADO ** 2) // LADO ** 2)


def matriz(texto):
    """Linhas de 0 e 1 (1 é preto), sem a margem."""
    bits = "".join(f"{x:08b}" for x in palavras(texto)).ljust(567, "0")
    b, livres = base(), []
    for k, direita in enumerate((28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 5, 3, 1)):
        for l in range(LADO) if k % 2 else reversed(range(LADO)):
            livres += [(l, c) for c in (direita, direita - 1) if b[l][c] is None]
    assert len(livres) == len(bits)
    opcoes = []
    for n, inverte in enumerate(MASCARAS):
        m = [list(x) for x in b]
        for (l, c), bit in zip(livres, bits):
            m[l][c] = int(bit) ^ (inverte(l, c) == 0)
        for i, par in enumerate(lugares_formato()):
            for l, c in par:
                m[l][c] = formato(n) >> 14 - i & 1
        opcoes.append(m)
    return min(opcoes, key=pontos)


def svg(texto):
    """Imagem de 50 mm com a margem branca de 4 quadrinhos que o padrão pede."""
    t = LADO + 8
    d = "".join(f"M{c + 4} {l + 4}h1v1h-1z" for l, linha in enumerate(matriz(texto)) for c, x in enumerate(linha) if x)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="50mm" height="50mm" viewBox="0 0 {t} {t}" shape-rendering="crispEdges">'
            f'<path fill="#fff" d="M0 0h{t}v{t}H0z"/><path d="{d}"/></svg>\n')


def falsa(n):
    """Texto de uma chave inventada, que não é de aparelho nenhum."""
    return "FES1:" + base64.urlsafe_b64encode(hashlib.sha256(f"chave falsa {n}".encode()).digest()[:24]).decode()


if __name__ == "__main__":
    for n in range(40):
        print(falsa(n), "".join(str(x) for linha in matriz(falsa(n)) for x in linha))
