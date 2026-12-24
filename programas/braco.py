"""Desenha o antebraço e a mão usados nos programas: escreve braco.json. Uso: python braco.py [prova.png]
Mão direita vista pelo dorso, dedos para cima. Medidas em mm de um adulto médio, redondas de propósito: é um desenho, não um atlas.
x = 0 no meio do punho e cresce para o dedo mínimo; y = 0 na ponta do dedo médio e cresce para o cotovelo. Na vista da palma, trocar o sinal de x.
Tudo foi construído aqui, por medidas. Nenhuma figura foi copiada."""
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
K = 5                                    # pontos por mm
X0, X1, Y0, Y1 = -100, 72, -8, 540
FIM = 505                                # onde o desenho do braço é cortado
W, H = (X1 - X0) * K, (Y1 - Y0) * K
px = lambda x, y: ((x - X0) * K, (y - Y0) * K)

def dedo(d, pontos):
    """pontos: (x, y, largura), da base para a ponta; une com discos e trapézios."""
    for (xa, ya, la), (xb, yb, lb) in zip(pontos, pontos[1:]):
        n = 60
        for i in range(n + 1):
            t = i / n; x, y, r = xa + (xb - xa) * t, ya + (yb - ya) * t, (la + (lb - la) * t) / 2
            X, Y = px(x, y); d.ellipse((X - r * K, Y - r * K, X + r * K, Y + r * K), fill=255)

def faz(borra):
    m = Image.new('L', (W, H), 0); d = ImageDraw.Draw(m)
    # dedos: base, meio, ponta (centro do último disco)
    dedo(d, [(-29, 106, 21), (-33.5, 62, 18.8), (-37.5, 20, 16.2)])       # indicador
    dedo(d, [(-8, 100, 21), (-9.3, 54, 19.3), (-10.5, 8, 16.6)])          # médio
    dedo(d, [(12.5, 104, 20), (16, 62, 18.3), (19.5, 17, 15.8)])          # anelar
    dedo(d, [(31, 114, 18.5), (38.5, 78, 16.4), (45.5, 44, 14.2)])        # mínimo
    dedo(d, [(-14, 176, 36), (-31, 152, 34), (-50, 128, 26.5), (-65, 107, 22.5), (-76, 84, 18.4)])   # polegar
    dedo(d, [(-24, 118, 30), (-40, 128, 22)])                             # prega entre polegar e indicador
    # palma e antebraço: meia largura à esquerda e à direita, por altura
    lados = [(92, 33, 33), (104, 40, 41), (120, 40.5, 42.5), (140, 38.5, 41.5), (160, 36, 37.5), (175, 32, 33), (188, 29.6, 30.4), (202, 29.4, 30.6), (230, 32, 33.4),
             (265, 36.5, 38.5), (300, 42, 44), (335, 46.5, 48.5), (365, 48.5, 51), (395, 48.5, 52), (425, 46, 51), (445, 45, 49.5), (462, 46.5, 50), (482, 45, 48), (510, 44.5, 46.5), (560, 46, 48)]
    esq = [px(-e, y) for y, e, _ in lados]; dir_ = [px(r, y) for y, _, r in lados]
    d.polygon(esq + dir_[::-1], fill=255)
    m = m.filter(ImageFilter.GaussianBlur(borra * K))
    return np.asarray(m, float) / 255

def contorno(a, nivel=.5):
    """Quadrados marchantes com interpolação; devolve a linha mais comprida."""
    b = a > nivel; seg = {}
    h, w = a.shape
    ys, xs = np.nonzero(b[:-1, :-1] ^ b[1:, 1:] | b[:-1, 1:] ^ b[1:, :-1] | b[:-1, :-1] ^ b[:-1, 1:])
    f = lambda p, q: (nivel - a[p]) / (a[q] - a[p])
    for y, x in zip(ys, xs):
        c = b[y, x] | b[y, x + 1] << 1 | b[y + 1, x + 1] << 2 | b[y + 1, x] << 3
        e = {}
        if b[y, x] != b[y, x + 1]: e['n'] = (x + f((y, x), (y, x + 1)), y)
        if b[y, x + 1] != b[y + 1, x + 1]: e['l'] = (x + 1, y + f((y, x + 1), (y + 1, x + 1)))
        if b[y + 1, x] != b[y + 1, x + 1]: e['s'] = (x + f((y + 1, x), (y + 1, x + 1)), y + 1)
        if b[y, x] != b[y + 1, x]: e['o'] = (x, y + f((y, x), (y + 1, x)))
        v = list(e.values())
        if len(v) == 2: seg.setdefault(tuple(np.round(v[0], 4)), []).append(tuple(np.round(v[1], 4))); seg.setdefault(tuple(np.round(v[1], 4)), []).append(tuple(np.round(v[0], 4)))
    pontas = [p for p, q in seg.items() if len(q) == 1]
    p = min(pontas, key=lambda p: p[0]); linha, vi = [p], {p}
    while True:
        prox = [q for q in seg[p] if q not in vi]
        if not prox: break
        p = prox[0]; vi.add(p); linha.append(p)
    return [(x / K + X0, y / K + Y0) for x, y in linha]

def simplifica(p, tol):
    if len(p) < 3: return p
    (xa, ya), (xb, yb) = p[0], p[-1]; L = math.hypot(xb - xa, yb - ya) or 1e-9
    ds = [abs((xb - xa) * (ya - y) - (xa - x) * (yb - ya)) / L for x, y in p]
    i = max(range(len(p)), key=ds.__getitem__)
    return [p[0], p[-1]] if ds[i] <= tol else simplifica(p[:i + 1], tol)[:-1] + simplifica(p[i:], tol)

n1 = lambda v: f'{v:.1f}'.rstrip('0').rstrip('.').replace('-0', '0') if abs(v) < .05 else f'{v:.1f}'.rstrip('0').rstrip('.')
def curva(p, fecha=False):
    """Catmull-Rom centrípeta por todos os pontos, em Béziers."""
    s = f'M{n1(p[0][0])} {n1(p[0][1])}'
    for i in range(len(p) - 1):
        a, b, c, d = p[max(i - 1, 0)], p[i], p[i + 1], p[min(i + 2, len(p) - 1)]
        t = [max(math.hypot(q[0] - r[0], q[1] - r[1]), 1e-6) ** .5 for q, r in ((a, b), (b, c), (c, d))]
        def m(k):
            u = (b[k] - a[k]) / t[0] - (c[k] - a[k]) / (t[0] + t[1]) + (c[k] - b[k]) / t[1]
            v = (c[k] - b[k]) / t[1] - (d[k] - b[k]) / (t[1] + t[2]) + (d[k] - c[k]) / t[2]
            return b[k] + u * t[1] / 3, c[k] - v * t[1] / 3
        (x1, x2), (y1, y2) = m(0), m(1)
        s += f'C{n1(x1)} {n1(y1)} {n1(x2)} {n1(y2)} {n1(c[0])} {n1(c[1])}'
    return s + ('Z' if fecha else '')

MARCOS = {                               # pontos do corpo que os estudos usam para achar o lugar
    'meio do punho': (0, 188), 'epicôndilo lateral': (-34, 455), 'epicôndilo medial': (39, 453), 'olécrano': (9, 461), 'nó do indicador': (-28.5, 104),
}
UNHAS = ['M-42.6 25C-43 15.5 -32.2 15.5 -32.6 25Q-37.6 26.8 -42.6 25Z', 'M-15.8 13.5C-16.2 4 -5 4 -5.4 13.5Q-10.6 15.3 -15.8 13.5Z', 'M14.9 22.5C14.5 13 25.1 13 24.7 22.5Q19.8 24.3 14.9 22.5Z',
         'M41.6 48.4C41.2 40 50.4 40 50 48.4Q45.8 50.2 41.6 48.4Z', 'M-81 92C-84.5 82 -79 76 -73.6 77.2C-69.5 78.6 -68.5 84.5 -71 89.5Q-75.5 93.6 -81 92Z']
DORSO = UNHAS + ['M-39.5 60Q-34 57.6 -28.4 60', 'M-15 52Q-9.4 49.6 -3.6 52', 'M10.6 60Q16 57.8 21.6 60.6', 'M33.6 76Q38.6 74.6 43.6 77.6', 'M-72 108Q-68 101.5 -60.5 100.5',
                 'M-32 106Q-28.5 103.4 -25 106', 'M-10.6 101Q-7.4 98.6 -4 101', 'M11 105Q14 102.8 17.2 105.4', 'M30 114.5Q33 112.6 36 115', 'M18 196Q24 190.5 27.4 198',
                 'M-4 474C-5 458 2 452 9 452C17 452 23 459 22 474', 'M-43 462Q-38 450 -29 453']
PALMA = ['M-41.5 64Q-34 61.6 -25.4 63.6', 'M-40.6 40Q-36 38.4 -29 39.4', 'M-37.6 92Q-29.5 88.6 -21 90.4', 'M-18 56Q-9.4 53.8 -.6 56', 'M-17.6 30.5Q-10 28.6 -2.2 30.5', 'M-17.6 86Q-8.6 83.4 .8 85.6',
         'M8 64Q16 62 24.4 64.6', 'M10.8 38.6Q18 37 25.6 39.4', 'M5 88Q13 85.6 21.6 88.4', 'M31 80Q38 78.4 45.4 81.6', 'M35 61Q41 59.8 47.6 62.6', 'M26 101.5Q33 99.4 40.4 103',
         'M-38.5 118C-22 119 -10 132 -8.6 148C-7.8 160 -10 168 -12.6 176', 'M-38.5 116C-18 116 8 128 24 142', 'M41 124C28 126 6 122 -8.5 106', 'M-68.5 98Q-65 104 -57.5 106',
         'M-27.5 186Q0 191.5 28.6 187', 'M-27.5 190.5Q0 196 28.4 191.5', 'M-40 458Q-2 472 42 455']

if __name__ == '__main__':
    sys.setrecursionlimit(10000)
    s = simplifica([q for q in contorno(faz(2.6)) if q[1] <= FIM], .22)
    xs, ys = zip(*s); print(len(s), 'pontos no contorno;', 'x de', n1(min(xs)), 'a', n1(max(xs)), 'e y de', n1(min(ys)), 'a', n1(max(ys)))
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'braco.json'), 'w', encoding='utf-8', newline='\n') as f:
        json.dump({'leia': 'Feito por braco.py. Mão direita pelo dorso, em mm. Na palma, trocar o sinal de x.', 'caixa': [-88, 0, 56, FIM], 'contorno': curva(s), 'dorso': DORSO, 'palma': PALMA, 'marcos': MARCOS}, f, ensure_ascii=False, indent=1); f.write('\n')
