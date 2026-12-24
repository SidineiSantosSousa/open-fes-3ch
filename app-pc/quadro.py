"""Cifra, quadros e linhas do protocolo da placa T2. O contrato está em ../protocolo/README.md.
Nada foi copiado do programa da placa: os testes comparam os dois."""
import base64, binascii

# ---- AES-128 só para cifrar, e AES-CMAC (RFC 4493) ----

def _vezes(a, b):
    p = 0
    while b:
        if b & 1: p ^= a
        a = (a << 1) ^ (0x11B if a & 0x80 else 0)
        b >>= 1
    return p

def _caixa():                                            # tabela S pela definição da FIPS-197
    inverso = [0] * 256
    for i in range(1, 256):
        for j in range(1, 256):
            if _vezes(i, j) == 1: inverso[i] = j; break
    s = []
    for x in inverso:
        y = x
        for k in range(1, 5): y ^= (x << k | x >> 8 - k) & 0xFF
        s.append(y ^ 0x63)
    return bytes(s)

_S = _caixa()
_2 = bytes(_vezes(i, 2) for i in range(256))

def _expande(chave):
    w, rc = bytearray(chave), 1
    for i in range(16, 176, 4):
        q = w[i - 4:i]
        if i % 16 == 0:
            q = bytes((_S[q[1]] ^ rc, _S[q[2]], _S[q[3]], _S[q[0]]))
            rc = _vezes(rc, 2)
        w += bytes(a ^ b for a, b in zip(w[i - 16:i - 12], q))
    return bytes(w)

def _cifra(w, b):
    s = [x ^ y for x, y in zip(b, w)]
    for v in range(1, 11):
        s = [_S[s[4 * ((c + l) % 4) + l]] for c in range(4) for l in range(4)]
        if v < 10:
            n = []
            for c in range(0, 16, 4):
                a = s[c:c + 4]; t = a[0] ^ a[1] ^ a[2] ^ a[3]
                n += [a[l] ^ t ^ _2[a[l] ^ a[(l + 1) % 4]] for l in range(4)]
            s = n
        s = [x ^ y for x, y in zip(s, w[16 * v:16 * v + 16])]
    return bytes(s)

def aes(chave, bloco): return _cifra(_expande(chave), bloco)

def _dobra(b):
    n = int.from_bytes(b, 'big') << 1
    return ((n ^ 0x87 if n >> 128 else n) & (1 << 128) - 1).to_bytes(16, 'big')

def cmac(chave, d):
    w = _expande(chave)
    k = _dobra(_cifra(w, bytes(16)))
    if not d or len(d) % 16: d, k = d + b'\x80' + bytes(-(len(d) + 1) % 16), _dobra(k)
    x = bytes(16)
    for i in range(0, len(d), 16):
        b = d[i:i + 16]
        if i + 16 == len(d): b = bytes(p ^ q for p, q in zip(b, k))
        x = _cifra(w, bytes(p ^ q for p, q in zip(x, b)))
    return x

# ---- quadro: versão, tipo, contador, tamanho, dados, assinatura, CRC ----

VERSAO, SEM_ASSINATURA = 1, bytes(8)
OLA, CONFIRMA, VIVO, TESTAR, PROGRAMA, ARMAR, INICIAR, CORRENTE, PARAR, RECONHECER, CALIBRAR, OLHAR, DISPARAR = range(1, 14)
DESAFIO, RECUSA, RESPOSTA, ESTADO, AVISO = 0x81, 0x82, 0x90, 0x91, 0x92

def crc16(d): return binascii.crc_hqx(d, 0xFFFF)

def assina(chave, sentido, corpo): return cmac(chave, sentido + corpo)[:8]

def monta(chave, sentido, tipo, conta, dados=b''):
    """chave None: quadro sem assinatura."""
    corpo = bytes((VERSAO, tipo)) + conta.to_bytes(4, 'little') + bytes((len(dados),)) + dados
    q = corpo + (assina(chave, sentido, corpo) if chave else SEM_ASSINATURA)
    return q + crc16(q).to_bytes(2, 'little')

class Quadro:
    """Quadro que chegou, com CRC certo. Falta conferir a assinatura com vale()."""
    def __init__(self, b):
        self.tipo, self.conta, self.dados = b[1], int.from_bytes(b[2:6], 'little'), b[7:-10]
        self._corpo, self._mac = b[:-10], b[-10:-2]
    def vale(self, chave): return assina(chave, b'D', self._corpo) == self._mac
    @property
    def sem_assinatura(self): return self._mac == SEM_ASSINATURA

def abre(b):
    if len(b) < 17 or b[0] != VERSAO or len(b) != 17 + b[6] or crc16(b[:-2]) != int.from_bytes(b[-2:], 'little'): return None
    return Quadro(b)

# ---- linha de texto ----

def _abre64(t):
    if b'+' in t or b'/' in t: raise ValueError               # b64decode aceitaria os dois alfabetos
    return base64.b64decode(t + b'=' * (-len(t) % 4), b'-_', validate=True)

def linha(q): return b'~' + base64.urlsafe_b64encode(q).rstrip(b'=') + b'\n'

class Leitor:
    """Junta os bytes que chegam e entrega um Quadro por linha boa."""
    def __init__(self): self._b, self.ruins = b'', 0
    def limpa(self): self._b = b''
    def recebe(self, b):
        *linhas, self._b = (self._b + b).replace(b'\r', b'\n').split(b'\n')
        if len(self._b) > 300: self._b = b''; self.ruins += 1
        for l in linhas:
            if b'~' not in l: continue
            t = l[l.rindex(b'~') + 1:]
            try: q = abre(_abre64(t))
            except (binascii.Error, ValueError): q = None
            if q: yield q
            else: self.ruins += 1

# ---- chave do aparelho ----

def le_chave(texto):
    """Texto de chave-<id>.txt: devolve (número do aparelho, chave)."""
    t = texto.strip()
    try: b = _abre64(t[5:].encode()) if t.startswith('FES1:') and len(t) == 37 else b''
    except (binascii.Error, ValueError): b = b''
    if len(b) != 24: raise ValueError('Este arquivo não tem uma chave de aparelho (FES1:...).')
    return b[:8], b[8:]
