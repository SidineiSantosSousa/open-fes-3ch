"""Sequência de ensaio: um arquivo de texto com o programa e as correntes, para repetir medidas com carga artificial.

Não testa, não arma, não reconhece falha e não calibra. Testar, armar e reconhecer são da pessoa, um clique por vez, e cada clique em "Armar e rodar" roda a sequência uma vez só.
Qualquer coisa fora do esperado acaba a sequência com PARAR. Ela nunca recomeça."""
import re
from dataclasses import replace
import ligacao as lg

NUMEROS = {'frequencia', 'fase', 'intervalo', 'ligado', 'repouso', 'subida', 'descida', 'duracao'}
SEGUNDOS = {'ligado', 'repouso', 'subida', 'descida'}

def le(texto):
    """Devolve (Programa, [passos]). Passo: ('corrente', canal, centésimos de mA) ou ('espera', segundos)."""
    p, passos, ja, total = lg.Programa(), [], {1: 0, 2: 0, 3: 0}, 0
    for n, linha in enumerate(texto.lstrip('\ufeff').splitlines(), 1):
        w = linha.split('#')[0].replace(',', '.').split()
        if not w: continue
        try:
            nome = w[0].lower()
            if nome not in NUMEROS | {'canais', 'corrente', 'espera'}: raise KeyError
            if not all(re.fullmatch(r'[0-9]{1,5}(\.[0-9]{1,3})?', x) for x in w[1:]): raise ValueError
            v = [float(x) for x in w[1:]]
            if nome in ('corrente', 'espera'):
                if nome == 'espera': s, = v; passos.append(('espera', s)); total += s; continue
                c, ma = v; k = round(ma * 100)
                if c not in (1, 2, 3): raise ValueError('canal: 1, 2 ou 3')
                c = int(c)
                if c not in p.canais: raise ValueError(f'o canal {c} não está na linha "canais"')
                if k > lg.TETO: raise ValueError('a placa aceita até 50 mA')
                if k > ja[c] + lg.SUBIDA: raise ValueError(f'a placa sobe até 2 mA por ordem, e o canal {c} está em {ja[c] / 100:g} mA: escreva um passo no meio')
                ja[c] = k; passos.append(('corrente', c, k)); continue
            if passos: raise ValueError('o programa vem antes do primeiro passo')
            if nome == 'canais':
                if not v or any(x not in (1, 2, 3) for x in v): raise ValueError('canais: 1, 2 ou 3')
                p = replace(p, canais=tuple(sorted({int(x) for x in v}))); continue
            x, = v
            if nome not in SEGUNDOS and x != int(x): raise ValueError(f'"{nome}" é um número inteiro')
            p = replace(p, **{nome: x if nome in SEGUNDOS else int(x)})
        except KeyError: raise ValueError(f'Linha {n}: não conheço "{w[0]}".') from None
        except ValueError as e: raise ValueError(f'Linha {n}: ' + (str(e) if str(e) and 'could not' not in str(e) and 'unpack' not in str(e) else f'não entendi "{linha.strip()}"') + '.') from None
    if p.problema(): raise ValueError(p.problema())
    if not passos: raise ValueError('Falta ao menos um passo: corrente ou espera.')
    if total > p.duracao: raise ValueError(f'As esperas somam {total:g} s, mais que a duração de {p.duracao} s.')
    return p, passos

class Sequencia:
    """Começa armada pela pessoa. A janela chama tique() junto com o da ligação e acaba() em qualquer clique que mude alguma coisa."""
    def __init__(self, ligacao, passos):
        self.l, self.passos, self.n, self.fim, self._ate, self._pediu, self._iniciou, self._desde = ligacao, passos, 0, None, None, None, False, ligacao.agora()
        self._pedidas = ligacao.pedidas
        ligacao.negada = lambda tipo, resultado: self.acaba('a placa recusou uma ordem')
        ligacao.avisou = lambda canal, bits: self.acaba('a carga de um canal está solta' if bits & 2 else 'um canal chegou ao limite de tensão')
    def acaba(self, porque):
        if self.fim is None: self.fim = porque; self.l.para()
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
            return self.acaba('a placa parou')
        if self._ate is not None:
            if t < self._ate: return
            self._ate = None; self.n += 1
        if self._pediu is not None:
            c, k = self._pediu
            if e.canais[c - 1].pedida != k:
                if t - self._desde > 1: self.acaba('a corrente pedida não ficou')
                return
            self._pediu = None; self.n += 1
        if self.n >= len(self.passos): return self.acaba('fim da sequência')
        x = self.passos[self.n]
        if x[0] == 'espera': self._ate = t + x[1]
        elif l.corrente(x[1], x[2]): self._pediu, self._desde = x[1:], t
    def texto(self):
        if self.fim is not None: return f'Sequência encerrada: {self.fim}.'
        if not self._iniciou: return 'Sequência: esperando a placa armar.'
        if self.n >= len(self.passos): return 'Sequência: último passo feito.'
        x = self.passos[self.n]
        return f'Sequência, passo {self.n + 1} de {len(self.passos)}: ' + (f'espera de {x[1]:g} s, faltam {max(0, (self._ate or 0) - self.l.agora()):.0f} s' if x[0] == 'espera' else f'canal {x[1]}, {x[2] / 100:g} mA pedidos')
