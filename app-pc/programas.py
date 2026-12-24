"""Programas tirados de estudos, os mesmos do aplicativo: lê ../programas/programas.json e braco.json. Sem tela.
No PC eles servem só para repetir a forma dos pulsos numa carga artificial."""
import json, os, re
import ligacao as lg

PASTA = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'programas')
FASE = 120, 500                 # o que a placa aceita, em µs
INTERVALO = 80                  # o menor da placa: os estudos não dizem o intervalo entre as duas fases
CAMPOS = {'frequencia': 'Frequência (Hz)', 'fase': 'Fase (µs)', 'intervalo': 'Intervalo (µs)', 'duracao': 'Duração (s)', 'ligado': 'Ligado firme (s)', 'repouso': 'Repouso (s)', 'subida': 'Subida (s)', 'descida': 'Descida (s)'}
FACES = 'dorso', 'palma'
virg = lambda x: f'{x:g}'.replace('.', ',')
lista = lambda xs: ', '.join(xs[:-1]) + (' e ' if len(xs) > 1 else '') + xs[-1]

def traco(d):
    """Um caminho de SVG com M, C, Q e Z, em coordenadas absolutas: [(letra, números)]."""
    t = [(c, [float(x) for x in re.findall(r'-?\d*\.?\d+', n)]) for c, n in re.findall('([MCQZ])([^MCQZ]*)', d)]
    if not re.fullmatch(r'M[MCQZ\d., -]*', d) or any(len(v) != dict(M=2, Q=4, Z=0, C=max(6, len(v) // 6 * 6))[c] for c, v in t): raise ValueError(f'não sei desenhar "{d[:20]}"')
    return t

class Biblioteca:
    def __init__(self):
        def le(nome):
            with open(os.path.join(PASTA, nome), encoding='utf-8') as f: return json.load(f)
        d = le('programas.json')
        if d['formato'] != 1: raise ValueError('programas.json é de uma versão que este programa não conhece.')
        self.grupos, self.precisao, self.palavras, self.programas, self.braco = d['grupos'], d['precisao'], d['palavras'], d['programas'], le('braco.json')
        self.confere()
    def grupo(self, codigo): return next(g for g in self.grupos if g['codigo'] == codigo)
    def do_grupo(self, codigo): return [p for p in self.programas if p['grupo'] == codigo]
    def confere(self):
        """Passa por tudo o que a lista e o ensaio usam: um arquivo estragado aparece aqui, e não no meio de um clique."""
        onde, texto, numero = 'braco.json', str, (int, float)
        def quer(tipo, *xs):
            for x in xs:
                if not isinstance(x, tipo) or isinstance(x, bool) and tipo is not bool: raise TypeError(f'"{x}" não serve')
        try:
            b = self.braco; quer(numero, *(b['caixa'][i] for i in range(4))); quer(texto, self.palavras, b['contorno'], *b['dorso'], *b['palma']); [traco(d) for d in (b['contorno'], *b['dorso'], *b['palma'])]
            for g in self.grupos: onde = g['codigo']; quer(texto, g['nome'], g.get('resumo', ''))
            if not self.programas: raise ValueError('nenhum programa')
            for p in self.programas:
                onde = p['codigo']; e = p['eletrodos']; quer(texto, *(p[k] for k in ('codigo', 'nome', 'para', 'dose', 'resultado', 'onde', 'fonte', 'link')), p.get('observacao', ''), self.grupo(p['grupo'])['nome'], self.precisao[e['precisao']], e['texto'], *(e.get(k, '') for k in ('tamanho', 'fonte')), *(x['lugar'] for x in e['pontos']))
                quer(numero, *(x[k] for x in e['pontos'] for k in 'xy'), *(x.get(k, 1) for x in e['pontos'] for k in ('mm', 'largo')), *(k for m in e.get('linha', []) for k in b['marcos'][m]))
                if e.get('linha'): (_, _), (_, _) = (b['marcos'][m] for m in e['linha'])
                for a, z in p.get('faixas', {}).values(): quer(numero, a, z)
                quer(int, p.get('fase_us', 0)); quer(bool, p.get('por_fase', False))
                if not e['pontos'] or any(x['face'] not in FACES or x['canal'] not in (1, 2, 3) for x in e['pontos']): raise ValueError('eletrodo sem lugar no desenho')
                for i in range(max(1, len(p.get('etapas', [])))):
                    nome(p, i); pulsos(p, i); extremos(p, i); fases(p); quer(texto, *(m for m, _ in movimentos(p))); v = valores(p, i); quer(bool, v.get('toque', False)); quer(numero, *(v[k] for k in v if k not in ('toque', 'canais'))); quer(numero, *(c.get(k, 0) for c in v['canais'] for k in ('canal', 'inicio', 'botao'))); canais = ensaio(p, i)[1]
                    if not canais or not set(canais) <= {1, 2, 3}: raise ValueError('sem canais')
        except Exception as e: raise ValueError(f'O arquivo está incompleto em "{onde}": {type(e).__name__} {e}.') from None

def nome(p, etapa=0): return p['nome'] + (f', {e[etapa]["nome"].lower()}' if (e := p.get('etapas')) else '')
def valores(p, etapa=0):
    """Os valores do estudo nesta etapa. O que o artigo não diz fica de fora."""
    return {**p['valores'], **(p['etapas'][etapa]['muda'] if p.get('etapas') else {})}
def movimentos(p):
    """Por toque: o nome e os canais de cada botão, como no aplicativo."""
    c = valores(p)['canais']; return [(m, tuple(x['canal'] for x in c if x.get('botao', 0) == i)) for i, m in enumerate(p.get('movimentos', []))]
def fases(p):
    """Leituras possíveis da duração impressa no artigo, em µs por fase, da menor carga para a maior. Só uma, se ele diz o que ela conta. Vazia: a pessoa digita."""
    f = p.get('fase_us')
    return [x for x in ([f // 2, f] if 'por_fase' not in p else [f] if p['por_fase'] else [f // 2]) if FASE[0] <= x <= FASE[1]] if f else []
def ensaio(p, etapa=0, fase=None):
    """Os campos do ensaio, os canais com o começo de cada um e se é por toque. None: o estudo não diz, e a pessoa digita.
    No arquivo dos programas "ligado" conta as rampas. No ensaio do PC ele é só a parte firme."""
    v = valores(p, etapa); s, d, l = (v.get(k) for k in ('subida', 'descida', 'ligado'))
    return (dict(frequencia=v.get('hz'), fase=fase, intervalo=INTERVALO, duracao=min(lg.Programa.DURACAO_MAX, round(v['minutos'] * 60)) if 'minutos' in v else None,
                 ligado=None if None in (s, d, l) else round(l - s - d, 1), repouso=v.get('repouso'), subida=s, descida=d),
            {c['canal']: c.get('inicio', 0) for c in v['canais']}, v.get('toque', False))

def extremos(p, etapa=0):
    """Pelos campos do ensaio, o menor e o maior valor do estudo quando ele não dá um só. "inteira": os segundos da contração com as rampas, quando o ensaio não traz o ligado firme pronto."""
    v, f = valores(p, etapa), p.get('faixas', {}); r = {campo: tuple(f[k]) for k, campo in (('hz', 'frequencia'), ('fase_us', 'fase'), ('repouso', 'repouso'), ('subida', 'subida'), ('descida', 'descida')) if k in f}
    if 'fase' in r and 'por_fase' not in p: r['fase'] = r['fase'][0] / 2, r['fase'][1]      # pode ser o pulso inteiro
    if 'ligado' in f: r['inteira'] = tuple(f['ligado'])
    elif 'ligado' in v and None in (v.get('subida'), v.get('descida')): r['inteira'] = v['ligado'], v['ligado']
    return r

def pulsos(p, etapa=0):
    """Os valores do estudo em palavras, e o que ele não diz."""
    v, f, notas = valores(p, etapa), p.get('faixas', {}), p.get('notas', {}); t, falta = [], []; s, d, l = (v.get(k) for k in ('subida', 'descida', 'ligado'))
    def tem(k): return k in v or k in f
    def n(k): return virg(v[k]) if k in v else f'de {virg(f[k][0])} a {virg(f[k][1])}'
    def diz(k, frase, nome): t.append(frase() + (f' ({notas[k][0].lower()}{notas[k][1:-1]})' if k in notas else '')) if tem(k) else falta.append(nome)
    diz('hz', lambda: f'{n("hz")} Hz', 'a frequência')
    if 'fase_us' in p: v['fase_us'] = p['fase_us']
    diz('fase_us', lambda: f'{n("fase_us")} µs' + (', sem dizer se é por fase' if 'por_fase' not in p else ' por fase' if p['por_fase'] else ''), 'a duração do pulso')
    diz('ligado', lambda: f'{n("ligado")} s em cada contração' + (f', contando {virg(s)} s de subida e {virg(d)} s de descida' if None not in (s, d) else ''), 'o tempo de cada contração')
    for k, a in (('subida', 'a subida'), ('descida', 'a descida')):
        if not tem(k): falta.append(a)
        elif None in (s, d) or not tem('ligado'): t.append(f'{n(k)} s de {k}')
    diz('repouso', lambda: f'{n("repouso")} s de descanso', 'o descanso')
    diz('minutos', lambda: f'{n("minutos")} min por sessão', 'o tempo de sessão')
    tarde = [f'O canal {c["canal"]} começa {virg(c["inicio"])} s depois.' for c in v['canais'] if c.get('inicio')]
    return ' '.join(['; '.join(t) + '.', *tarde] + (['Cada contração espera um toque.'] if v.get('toque') else []) + ([f'O estudo não diz {lista(falta)}.'] if falta else []))
