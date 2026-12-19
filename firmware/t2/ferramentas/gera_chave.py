"""Cria a chave única de um aparelho T2.

Uso: python gera_chave.py PASTA_DE_SAIDA
Grava três arquivos na pasta (fora do projeto, porque são segredo):
  chave-<id>.bin  cinco páginas de 1 KB, para gravar no STM32 em 0x0800EC00: ajustes, chave, ajustes, contagem de partidas
  chave-<id>.txt  linha que o aplicativo lê uma única vez
  chave-<id>.svg  a mesma linha em QR code, para abrir no navegador e ler com a câmera
Use cada arquivo uma única vez. Se o chip for apagado, gere outra chave: regravar a mesma faria a contagem de partidas voltar.
"""
import base64, secrets, sys
from pathlib import Path
import qr


def crc16(d):
    c = 0xFFFF
    for b in d:
        c ^= b << 8
        for _ in range(8):
            c = ((c << 1) ^ (0x1021 if c & 0x8000 else 0)) & 0xFFFF
    return c


def memoria(ident, chave, partida):
    corpo, vazia = b"FES1" + ident + chave, b"\xff" * 1024
    conta = partida.to_bytes(4, "little") + (partida ^ 0xFFFFFFFF).to_bytes(4, "little")
    return vazia + (corpo + crc16(corpo).to_bytes(2, "little")).ljust(1024, b"\xff") + vazia + conta.ljust(1024, b"\xff") + vazia


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    assert crc16(b"123456789") == 0x29B1
    pasta, projeto = Path(sys.argv[1]).resolve(), Path(__file__).resolve().parents[3]
    if pasta == projeto or projeto in pasta.parents:
        sys.exit("Escolha uma pasta fora do projeto: a chave não pode ir junto com o código.")
    pasta.mkdir(parents=True, exist_ok=True)
    ident, chave = secrets.token_bytes(8), secrets.token_bytes(16)
    nome, texto = pasta / f"chave-{ident.hex()}", "FES1:" + base64.urlsafe_b64encode(ident + chave).decode()
    with open(f"{nome}.bin", "xb") as f:
        f.write(memoria(ident, chave, 1 + secrets.randbelow(1 << 30)))
    with open(f"{nome}.txt", "x", encoding="ascii") as f:
        f.write(texto)
    with open(f"{nome}.svg", "x", encoding="ascii") as f:
        f.write(qr.svg(texto))
    print(f"Aparelho {ident.hex()}: {nome}.bin, .txt e .svg")


if __name__ == "__main__":
    main()
