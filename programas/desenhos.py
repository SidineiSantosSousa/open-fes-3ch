"""Desenha os eletrodos de cada programa, em imagens/<codigo>.svg, e escreve a página LISTA.md. Uso: python desenhos.py
Lê os mesmos arquivos do aplicativo e do programa do PC. Também calcula a posição de um músculo no desenho: python desenhos.py onde 33 22 [palma]"""
import json, math, os, re, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
CORES = ['#0A5C9E', '#A34A00', '#6A3D9A']
TINTA, SUAVE, PELE, TRACO = '#16323D', '#4C6570', '#EAF0F2', '#A9B8BE'
TITULO = {'dorso': 'Costas do antebraço', 'palma': 'Lado da palma'}
FIRMES = ('medida', 'marcos')                                     # nas outras, a borda é tracejada
le = lambda nome: json.load(open(os.path.join(AQUI, nome), encoding='utf-8'))
n = lambda v: f'{v:.1f}'.rstrip('0').rstrip('.')

def largura(contorno, y):
    """Meia largura do braço nessa altura, do lado do polegar e do lado do dedo mínimo."""
    p = [float(v) for v in re.findall(r'-?\d+\.?\d*', contorno)]; p = list(zip(p[::2], p[1::2]))
    perto = lambda lado: min((q for q in p if q[0] * lado > 0 and q[1] > 188), key=lambda q: abs(q[1] - y))[0]
    return -perto(-1), perto(1)

def onde(braco, altura, volta, face='dorso'):
    """altura: % do cotovelo ao punho. volta: % da volta do antebraço a partir da ulna, passando pelo dorso (como em Baier 2024).
    A ulna fica a 70 graus do meio do dorso com a palma para baixo: é aproximação do desenho, não medida."""
    (_, yc), (_, yp) = braco['marcos']['epicôndilo lateral'], braco['marcos']['meio do punho']
    y = yc + (yp - yc) * altura / 100; e, d = largura(braco['contorno'], y); g = math.radians(3.6 * volta - 70)
    x = -math.sin(g) if face == 'dorso' else math.sin(g - math.pi)
    return round(x * (d if x > 0 else e)), round(y)

def eletrodo(p, s, firme):
    x, y, m, cor = p['x'] * s, p['y'], p.get('mm', 50), CORES[p['canal'] - 1]
    borda = f'stroke="{cor}" stroke-width="3"' + ('' if firme else ' stroke-dasharray="8 5"')
    forma = f'<circle cx="{n(x)}" cy="{n(y)}" r="{n(m / 2)}"' if p.get('redondo') else f'<rect x="{n(x - p.get("largo", m) / 2)}" y="{n(y - m / 2)}" width="{n(p.get("largo", m))}" height="{n(m)}" rx="6"'
    return f'{forma} fill="{cor}" fill-opacity="{1 if firme else .78}" {borda}/>', f'<text x="{n(x)}" y="{n(y + 10)}" font-size="28" font-weight="bold" fill="#fff" text-anchor="middle">{p["canal"]}</text>'

def vista(braco, e, face, ox, id_):
    s = 1 if face == 'dorso' else -1
    esp = '' if s == 1 else ' transform="scale(-1 1)"'
    f = [f'<g transform="translate({ox} 40)">', f'<text x="0" y="-16" font-size="17" font-weight="bold" fill="{TINTA}" text-anchor="middle">{TITULO[face]}</text>',
         f'<clipPath id="{id_}"><path d="{braco["contorno"]}Z"{esp}/></clipPath>', f'<g{esp}><path d="{braco["contorno"]}" fill="{PELE}" stroke="{SUAVE}" stroke-width="2.4" stroke-linejoin="round"/>',
         f'<path d="{"".join(braco[face])}" fill="none" stroke="{TRACO}" stroke-width="1.6" stroke-linecap="round"/></g>']
    if e.get('linha') and face == 'dorso':
        (xa, ya), (xb, yb) = (braco['marcos'][m] for m in e['linha'])
        f.append(f'<line x1="{n(xa * s)}" y1="{ya}" x2="{n(xb * s)}" y2="{yb}" stroke="{TINTA}" stroke-width="2" stroke-dasharray="3 5"/>')
        f += [f'<circle cx="{n((xa + (xb - xa) * t) * s)}" cy="{n(ya + (yb - ya) * t)}" r="3.6" fill="{TINTA}"/>' for t in (0, 1 / 3, 2 / 3, 1)]
    pts = [eletrodo(p, s, e['precisao'] in FIRMES) for p in e['pontos'] if p['face'] == face]
    f.append(f'<g clip-path="url(#{id_})">' + ''.join(a for a, _ in pts) + '</g>' + ''.join(b for _, b in pts))
    f += [f'<text x="{n(76 * 1)}" y="{y}" font-size="15" fill="{SUAVE}">{t}</text>' for t, y in (('punho', 194), ('cotovelo', 462))]
    return ''.join(f) + '</g>'

def figura(braco, prog):
    e = prog['eletrodos']; faces = [f for f in ('dorso', 'palma') if any(p['face'] == f for p in e['pontos'])]
    L = 290 * len(faces)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {L} 560" width="{L}" height="560" font-family="system-ui, sans-serif" role="img"><title>Eletrodos: {prog["nome"]}</title>'
            f'<rect width="{L}" height="560" fill="#fff"/>' + ''.join(vista(braco, e, f, 290 * i + 122, f'{prog["codigo"]}-{f}') for i, f in enumerate(faces)) + '</svg>\n')

def pagina(d):
    """Todos os programas, com o texto que o PC e o aplicativo mostram."""
    sys.path.insert(0, os.path.join(AQUI, '..', 'app-pc')); import programas as pc
    f = [f'# Os {len(d["programas"])} programas e o lugar dos eletrodos', '> Registros do que foi estudado, **não recomendação**. A placa é só para carga artificial. A escolha para uma pessoa cabe a um profissional de saúde.',
         'Página gerada por [desenhos.py](desenhos.py) a partir de [programas.json](programas.json). Não a edite.',
         '**Como ler o desenho.** É a mão direita, com os dedos para cima. O número no eletrodo é o canal. Borda cheia: o estudo descreve o lugar. Borda tracejada: o estudo diz só o músculo ou nada, e o lugar veio de outra fonte. É uma região aproximada, não o ponto certo para cada pessoa.', f'**Palavras.** {d["palavras"]}']
    for g in d['grupos']:
        f += [f'## {g["nome"]}', *([g['resumo']] if g.get('resumo') else [])]
        for p in (p for p in d['programas'] if p['grupo'] == g['codigo']):
            e = p['eletrodos']; canais = sorted({q['canal'] for q in e['pontos']}); etapas = p.get('etapas', [])
            f += [f'### {p["nome"]}', f'<img src="imagens/{p["codigo"]}.svg" height="380" alt="Lugar dos eletrodos no antebraço">', p['para'], f'**No estudo:** {p["dose"]}', f'**Resultado:** {p["resultado"]}',
                  '**Pulsos:**' + (' ' + pc.pulsos(p) if not etapas else '\n' + ''.join(f'\n- {x["nome"]}: {pc.pulsos(p, i)}' for i, x in enumerate(etapas))), *([f'**Atenção:** {p["observacao"]}'] if p.get('observacao') else []),
                  f'**Eletrodos.** {p["onde"]}.\n' + ''.join(f'\n- Canal {c}: ' + ' '.join(q['lugar'] for q in e['pontos'] if q['canal'] == c) for c in canais),
                  f'{d["precisao"][e["precisao"]]} {e["texto"]}'.rstrip() + ' ' + (f'Tamanho no estudo: {e["tamanho"]}.' if e.get('tamanho') else 'O estudo não diz o tamanho.') + (f' Lugar tirado de: {e["fonte"]}' if e.get('fonte') else ''),
                  f'Fonte: {p["fonte"]} [Abrir o estudo]({p["link"]})']
    return '\n\n'.join(f) + '\n'

if __name__ == '__main__':
    b, d = le('braco.json'), le('programas.json')
    if sys.argv[1:2] == ['onde']: print(onde(b, float(sys.argv[2]), float(sys.argv[3]), *sys.argv[4:5])); sys.exit()
    lista = pagina(d); os.makedirs(os.path.join(AQUI, 'imagens'), exist_ok=True); k = 0      # a lista precisa de ../app-pc: sem ele, para aqui e não apaga nada
    for codigo, svg in [(p['codigo'], figura(b, p)) for p in d['programas'] if p.get('eletrodos')]: open(os.path.join(AQUI, 'imagens', codigo + '.svg'), 'w', encoding='utf-8', newline='\n').write(svg); k += 1
    open(os.path.join(AQUI, 'LISTA.md'), 'w', encoding='utf-8', newline='\n').write(lista); print(k, 'desenhos')
