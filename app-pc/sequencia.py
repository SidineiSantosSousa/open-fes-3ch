"""Sequência de ensaio: um arquivo de texto com o programa e as correntes, para repetir medidas com carga artificial.

Não testa, não arma, não reconhece falha e não calibra. Testar, armar e reconhecer são da pessoa, um clique por vez, e cada clique em "Armar e rodar" roda a sequência uma vez só.
Qualquer coisa fora do esperado acaba a sequência com PARAR. Ela nunca recomeça."""
import math, re
from dataclasses import replace
import ligacao as lg

NUMEROS = {'frequencia', 'fase', 'intervalo', 'ligado', 'repouso', 'subida', 'descida', 'duracao'}
SEGUNDOS = {'ligado', 'repouso', 'subida', 'descida'}

def chega(fim, t, de, para):
    """Hora em que a placa termina de subir. Ela sobe 5 mA por segundo, uma ordem atrás da outra; baixar vale na hora."""
    d = (para - de) / lg.SOBE
    return max(fim, t) + d if d > 0 else max(fim + d, t)

def folga(passos): return sum(0.3 if x[0] == 'toque' else 0.1 for x in passos)      # cada passo espera a resposta da placa, e cada toque, o ESTADO que conta o fim do descanso

def le(texto):
    """Devolve (Programa, [passos]). Passo: ('corrente', canal, centésimos de mA), ('espera', segundos), ('toque', canais...) ou ('solta',)."""
    p, passos, ja, total, tocou = lg.Programa(), [], {1: 0, 2: 0, 3: 0}, 0, {}; gasto, fim, livre = {}, {1: 0, 2: 0, 3: 0}, {1: 0, 2: 0, 3: 0}      # tocou: hora em que o canal começou a contrair; gasto: a folga dos passos até ali; fim: em que a corrente chega; livre: em que ele acaba de descansar
    for n, linha in enumerate(texto.lstrip('\ufeff').splitlines(), 1):
        w = linha.split('#')[0].replace(',', '.').split()
        if not w: continue
        try:
            nome = w[0].lower()
            if nome not in NUMEROS | {'canais', 'corrente', 'espera', 'modo', 'inicio', 'toque', 'solta'}: raise KeyError
            if nome == 'modo':
                if w[1:] not in (['toque'], ['ciclo']): raise ValueError('modo: toque ou ciclo')
                if passos: raise ValueError('o programa vem antes do primeiro passo')
                p = replace(p, toque=w[1] == 'toque'); continue
            if not all(re.fullmatch(r'[0-9]{1,5}(\.[0-9]{1,3})?', x) for x in w[1:]): raise ValueError
            v = [float(x) for x in w[1:]]
            if nome in SEGUNDOS | {'inicio'} and v and not lg.decimos(v[-1]): raise ValueError('os tempos do programa vão de 0,1 em 0,1 s')
            if nome in ('toque', 'solta'):
                if not p.toque: raise ValueError('só no modo toque: escreva "modo toque" antes dos passos')
                if nome == 'solta' and v: raise ValueError('"solta" vale para todos os canais e vem sozinho')
                if nome == 'toque' and (not v or any(x not in p.canais for x in v)): raise ValueError('toque: os canais que contraem, entre os da linha "canais"')
                c = tuple(sorted({int(x) for x in v})); total = max(total, *(livre[x] for x in c), 0); antes = folga(passos); passos.append((nome, *c))
                for x in p.canais:
                    if x in c: livre[x], tocou[x], gasto[x] = total + p.subida + p.ligado + p.descida + p.repouso, total + p.inicio[x - 1], antes
                    elif x in tocou:                                            # quem não foi pedido solta, e só descansa. A descida começa da altura em que ele pode estar, contando a folga
                        s = total - tocou[x] + folga(passos) - gasto[x]; altura = 0 if s <= 0 else 1 if s >= p.subida else s / p.subida
                        livre[x] = min(livre[x], total + p.descida * altura + max(0, p.repouso - p.inicio[x - 1]))
                continue
            if nome in ('corrente', 'espera'):
                if nome == 'espera': s, = v; passos.append(('espera', s)); total = max(total, *fim.values()) + s; continue
                c, ma = v; k = round(ma * 100)
                if c not in (1, 2, 3): raise ValueError('canal: 1, 2 ou 3')
                c = int(c)
                if c not in p.canais: raise ValueError(f'o canal {c} não está na linha "canais"')
                if k > lg.TETO: raise ValueError('a placa aceita até 50 mA')
                if 0 < k < lg.MINIMA: raise ValueError('abaixo de 1 mA a placa não solta pulso: escreva 0, ou 1 ou mais')
                if k > ja[c] + lg.SUBIDA: raise ValueError(f'a placa sobe até 2 mA por ordem, e o canal {c} está em {ja[c] / 100:g} mA: escreva um passo no meio')
                if p.toque and k > ja[c] and c not in tocou: raise ValueError(f'no modo toque a corrente só sobe durante a contração: escreva antes "toque {c}"')
                if p.toque and k > ja[c]: total = max(total, tocou[c])
                fim[c] = chega(fim[c], total, ja[c], k); ja[c] = k; passos.append(('corrente', c, k)); continue
            if passos: raise ValueError('o programa vem antes do primeiro passo')
            if nome == 'canais':
                if not v or any(x not in (1, 2, 3) for x in v): raise ValueError('canais: 1, 2 ou 3')
                p = replace(p, canais=tuple(sorted({int(x) for x in v}))); continue
            if nome == 'inicio':
                c, s = v
                if c not in (1, 2, 3): raise ValueError('canal: 1, 2 ou 3')
                p = replace(p, inicio=tuple(s if i + 1 == c else x for i, x in enumerate(p.inicio))); continue
            x, = v
            if nome not in SEGUNDOS and x != int(x): raise ValueError(f'"{nome}" é um número inteiro')
            p = replace(p, **{nome: x if nome in SEGUNDOS else int(x)})
        except KeyError: raise ValueError(f'Linha {n}: não conheço "{w[0]}".') from None
        except ValueError as e: raise ValueError(f'Linha {n}: ' + (str(e) if str(e) and 'could not' not in str(e) and 'unpack' not in str(e) else f'não entendi "{linha.strip()}"') + '.') from None
    if p.problema(): raise ValueError(p.problema())
    if not passos: raise ValueError('Falta ao menos um passo: corrente, espera ou toque.')
    precisa = math.ceil(total + 0.5 + folga(passos) - 1e-6)
    if precisa > p.duracao: raise ValueError(f'As subidas da corrente, as esperas e os descansos somam {math.ceil(total * 10 - 1e-6) / 10:.1f} s'.replace('.', ',') + f'. Com a troca de passos, a duração tem de ser de {precisa} s ou mais, e está em {p.duracao} s.' + (f' O máximo é {p.DURACAO_MAX} s: tire alguma espera.' if precisa > p.DURACAO_MAX else ''))
    return p, passos

class Sequencia:
    """Começa armada pela pessoa. A janela chama tique() junto com o da ligação e acaba() em qualquer clique que mude alguma coisa."""
    def __init__(self, ligacao, passos):
        self.l, self.passos, self.n, self.fim, self._ate, self._pediu, self._tocou, self._iniciou, self._desde = ligacao, passos, 0, None, None, None, False, False, ligacao.agora(); self._chegou, self._sobe = [0] * 3, [0] * 3      # a corrente que cada canal já tem de ter
        self._pedidas = ligacao.pedidas
        ligacao.negada = lambda tipo, resultado: self.acaba('a placa recusou uma ordem')
        ligacao.limitou = lambda canal: self.acaba('um canal chegou ao limite de tensão')
        ligacao.avisou = lambda canal, bits: self.acaba('a carga de um canal está solta' if bits & 2 else 'um canal chegou ao limite de tensão')
    def acaba(self, porque):
        """Verdadeiro: acabou agora, por isto."""
        if self.fim is not None: return False
        self.fim = porque; self.l.para(); return True
    def tique(self):
        l = self.l
        if self.fim is not None: return
        if l.pedidas != self._pedidas: return self.acaba('parada pedida')            # mesmo que já confirmada
        if l.modo != lg.COMANDO: return self.acaba('este PC perdeu o comando')
        e, t = l.estado, l.agora()
        if e is None: return
        if e.parada_apertada: return self.acaba('o botão de parada foi apertado')
        if e.em_sessao and any(c.solto for c in e.canais): return self.acaba('a carga de um canal está solta')
        if e.em_sessao and any(c.saturado for c in e.canais): return self.acaba('um canal chegou ao limite de tensão')      # antes de Iniciar, o aviso é do ensaio anterior
        if not self._iniciou:
            if l.armar == 2 and e.fase not in (3, 4): return self.acaba('a placa parou')      # um toque na parada enquanto armava pode não aparecer em nenhum ESTADO
            if e.fase == 4 and l.pode(4) and l.inicia(): self._iniciou, self._desde = True, t
            elif e.fase not in (1, 3, 4) or t - self._desde > 5: self.acaba('a placa não armou')
            return
        if e.fase != 5:
            if e.fase == 4 and t - self._desde < 1: return                       # o ESTADO ainda não mostra o começo
            return self.acaba(f'a duração do ensaio acabou no passo {self.n + 1} de {len(self.passos)}' if e.fase == 6 or e.motivo == 2 else 'a placa parou')
        if self._ate is not None:
            if t < self._ate: return
            self._ate = None; self.n += 1
        if self._pediu is not None:
            c, k = self._pediu
            if e.canais[c - 1].pedida != k:
                if t - self._desde > 1: self.acaba('a corrente pedida não ficou')
                return
            self._pediu = None; self.n += 1; self._sobe[c - 1] = chega(self._sobe[c - 1], t, self._chegou[c - 1], k); self._chegou[c - 1] = k
        for i, k in enumerate(self._chegou):                                     # por toque, o que não deu tempo de subir a placa descarta: o resto do arquivo não seria mais o que está escrito
            if e.canais[i].pedida < k: return self.acaba(f'{"a contração acabou e " if e.por_toque else ""}o canal {i + 1} ficou em {e.canais[i].pedida / 100:g} mA, abaixo dos {k / 100:g} mA pedidos'.replace('.', ',') + '. Cada 5 mA levam 1 s')
        if self._tocou:
            if l.esperando: return                       # a recusa chega por negada()
            self._tocou = False; self.n += 1
        if self.n >= len(self.passos): return self.acaba('fim da sequência')
        x = self.passos[self.n]
        if x[0] == 'espera': self._ate = max(t, *self._sobe) + x[1]              # conta com a corrente já no valor pedido
        elif x[0] in ('toque', 'solta'):
            if l.toca(*x[1:]): self._tocou, self._desde = True, t                # o toque espera o descanso do canal
        elif e.por_toque and x[2] > e.canais[x[1] - 1].pedida and not e.canais[x[1] - 1].puxa:
            if t - self._desde > l.programa.inicio[x[1] - 1] + 1: self.acaba(f'no modo toque a corrente só sobe durante a contração, e o canal {x[1]} não estava contraindo')
        elif l.corrente(x[1], x[2]): self._pediu, self._desde = x[1:], t
    def texto(self):
        if self.fim is not None: return f'Sequência encerrada: {self.fim}.'
        if not self._iniciou: return 'Sequência: esperando a placa armar.'
        if self.n >= len(self.passos): return 'Sequência: último passo feito.'
        x = self.passos[self.n]; falta = max(0, (self._ate or 0) - self.l.agora())
        return f'Sequência, passo {self.n + 1} de {len(self.passos)}: ' + (f'espera de {x[1]:g} s, ' + ('a corrente ainda está subindo' if falta > x[1] else f'faltam {falta:.0f} s') if x[0] == 'espera' else 'soltar' if x[0] == 'solta' else 'toque, canal ' + ' e '.join(map(str, x[1:])) if x[0] == 'toque' else f'canal {x[1]}, {x[2] / 100:g} mA pedidos')
