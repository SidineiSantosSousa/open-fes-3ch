"""Conversa com a placa pelo cabo, sem janela e sem porta: quem usa entrega os bytes, o relógio e a função de enviar.

Três situações: OLHANDO (sem chave; só pergunta o estado), CHAMANDO (a pessoa pediu o comando) e COMANDO (sessão aberta).
Nada volta sozinho: depois de uma queda, só um novo pedido da pessoa abre outra sessão."""
import struct
from dataclasses import dataclass, replace
import quadro as q
import textos

OLHANDO, CHAMANDO, COMANDO = 'olhando', 'chamando', 'comando'
OLHA_S, OLA_S, CHAMA_S, VIVO_S, CALADA_S, PARAR_S, DEMORA_S, RESPOSTA_S, DORMIU_S = 0.25, 1.0, 90.0, 0.4, 1.0, 0.1, 1.0, 1.0, 1.0
SESSAO_S = 1.8                          # a placa fecha com 1,5 s
PASSO, MINIMA, SUBIDA, TETO = 50, 100, 200, 5000      # centésimos de mA: um toque, menor corrente com pulso, maior subida por ordem, maior pedido

@dataclass(frozen=True)
class Canal:
    pedida: int; agora: int; saturado: bool; solto: bool; ligado: bool; saude: bool      # correntes pedidas, em centésimos de mA. A placa não mede corrente

@dataclass(frozen=True)
class Estado:
    fase: int; motivo: int; canal: int; passo: int
    testada: bool; programada: bool; parada_apertada: bool; pareando: bool
    espera_s: int; resta_s: int; entrada_mv: int; par_mv: int; sai_mv: int; pulados: int; recusados: int; canais: tuple; correcao_mv: int
    @property
    def energizada(self): return self.fase not in (0, 1, 7)                     # fase desconhecida conta como energizada
    @property
    def em_sessao(self): return self.fase in (5, 6)

def le_estado(d):
    if len(d) != 39: return None
    f, m, c, p, b, e, r, vin, par, sai, _, pul, rec = struct.unpack_from('<6B4HI2H', d)
    k = []
    for i in range(3):
        a, g, x = struct.unpack_from('<2HB', d, 22 + 5 * i)
        k.append(Canal(a, g, *(bool(x >> n & 1) for n in range(4))))
    return Estado(f, m, c, p, *(bool(b >> n & 1) for n in range(4)), e, r, vin, par, sai, pul, rec, tuple(k), struct.unpack_from('<h', d, 37)[0])

@dataclass(frozen=True)
class Programa:
    """Um ensaio com carga artificial. Tempos em segundos; os três canais usam os mesmos."""
    frequencia: int = 20; fase: int = 200; intervalo: int = 80; ligado: float = 20; repouso: float = 0; subida: float = 0; descida: float = 0; duracao: int = 300; canais: tuple = (1,)
    DURACAO_MAX = 300                   # o valor da etapa 8 de primeira-energizacao.md: ensaio pelo PC é curto, com a pessoa ao lado
    def problema(self):
        if not 1 <= self.duracao <= self.DURACAO_MAX: return f'A duração do ensaio vai de 1 a {self.DURACAO_MAX} s.'
        if not self.canais: return 'Escolha ao menos um canal.'
        try: self.bytes()
        except struct.error: return 'Há um número que não cabe na mensagem para a placa.'
    def bytes(self):
        ds = lambda s: round(s * 10)
        d = struct.pack('<2B2H', self.frequencia, self.intervalo, ds(self.subida) + ds(self.ligado) + ds(self.descida) + ds(self.repouso), self.duracao)
        for c in (1, 2, 3):             # a área só faz sentido com eletrodo; a placa exige um número, e com resistor vai 1
            d += struct.pack('<2B2HBHB', 1, 1, self.fase, 0, ds(self.subida), ds(self.ligado), ds(self.descida)) if c in self.canais else bytes(10)
        return d

class Ligacao:
    def __init__(self, envia, agora, sorteia, avisa=lambda texto, grave=False: None):
        self._envia, self.agora, self._sorteia, self.avisa = envia, agora, sorteia, avisa
        self.pc = sorteia(8)            # muda a cada abertura do programa: um PC esquecido não volta a comandar
        self.leitor = q.Leitor()
        self.modo, self.recusa, self.estado, self.quem, self.placa = OLHANDO, '', None, 0, None
        self._ouvido = self._visto = self._olhou = -9.0                         # última mensagem boa; último ESTADO ou AVISO, que é o que a tela mostra
        self._chave = self._id = self._sessao = self._proposta = self._sorteado = None
        self._conta = self._da_placa = 0
        self._pendentes, self._programa, self.canais = {}, None, ()
        self._solta = 0x80000000 | int.from_bytes(sorteia(3), 'little')        # longe dos contadores de sessão, que começam em 1
        self._tocou = self._chegou = agora()                                    # última volta, e a anterior: um quadro pode ter chegado a qualquer hora entre as duas
        self.armar = 0                                                          # 1: a placa aceitou o último ARMAR; 2: já chegou um ESTADO depois disso
        self._antes = None                                                      # o ESTADO que estava na tela quando a parada foi confirmada
        self.parada, self._paradas, self.pedidas = None, set(), 0      # parada: hora do pedido ainda sem confirmação; pedidas: quantas até hoje

    # ---- o que a janela mostra ----
    @property
    def sem_noticia(self): return self.agora() - self._visto >= CALADA_S        # uma RESPOSTA não renova os valores da tela
    @property
    def parada_atrasada(self): return self.parada is not None and self.agora() - self.parada >= DEMORA_S
    @property
    def velho(self): return self.estado is not None and self.estado is self._antes      # parou, e o ESTADO na mão ainda é de antes
    @property
    def outra_placa(self): return self._id is not None and self.placa is not None and self.placa != self._id
    def pode(self, *fases):
        """Este PC pode mandar uma ordem agora, com a placa numa destas fases?"""
        return self.modo == COMANDO and self.parada is None and not self._pendentes and not self.velho and self.estado is not None and not self.sem_noticia and self.estado.fase in fases

    @property
    def esperando(self): return bool(self._pendentes)                          # há ordem a caminho: a placa pode estar ligando agora

    # ---- pedidos da pessoa ----
    def usa_chave(self, texto): self.solta(); self._id, self._chave = q.le_chave(texto)
    @property
    def tem_chave(self): return self._chave is not None
    def comanda(self):
        if not self._chave or self.modo != OLHANDO: return False
        self.modo, self.recusa, self._desde, self._ola = CHAMANDO, '', self.agora(), -9.0
        return True
    def solta(self):
        """Larga o comando. Sempre manda parar antes: o último ESTADO pode ser de antes de um Armar."""
        if self.modo == COMANDO: self.para()
        self._fecha()
    def para(self):
        """Sempre vale, com ou sem comando. Repete até a resposta, sem sinal de vida nesse tempo."""
        self._pendentes.clear(); self.pedidas += 1
        if self.modo == CHAMANDO: self._fecha()                                 # quem manda parar desistiu de comandar
        if self.parada is None: self.parada, self._paradas = self.agora(), set()
        self._manda_parar()
    def testa(self): return self.pode(1) and self._ordem(q.TESTAR, b'\xA5')
    def reconhece(self): return self.pode(7) and self._ordem(q.RECONHECER)
    def inicia(self): return self.pode(4) and self._ordem(q.INICIAR)
    def arma(self, programa):
        """Manda o programa e, se a placa aceitar exatamente ele, arma. Corrente em zero."""
        if not self.pode(1) or programa.problema(): return False
        self._programa, self.canais, self.armar = programa.bytes(), programa.canais, 0
        return self._ordem(q.PROGRAMA, self._programa)
    def corrente(self, canal, valor):
        """canal de 1 a 3, valor em centésimos de mA. Descer vale mesmo com outra ordem sem resposta."""
        e = self.estado
        if self.modo != COMANDO or self.parada is not None or e is None or self.velho or not e.em_sessao: return False
        if valor > e.canais[canal - 1].pedida and self._pendentes: return False
        return self._ordem(q.CORRENTE, struct.pack('<BH', canal - 1, max(0, min(TETO, valor))))

    # ---- por dentro ----
    def tique(self):
        """Chamar a cada 50 ms ou menos."""
        t = self.agora()
        if self.sem_noticia: self.estado = None
        if self.parada is not None:
            if t - self._parou_em >= PARAR_S: self._manda_parar()
            if self.modo == COMANDO and t - self._ouvido >= SESSAO_S: self._caiu()
            if self.modo != COMANDO: self._olha(t)
            return
        if self.modo == COMANDO:
            if t - self._ouvido >= SESSAO_S: self._caiu(); return
            for conta, (tipo, quando, _) in list(self._pendentes.items()):
                if t - quando >= RESPOSTA_S: self.sem_resposta(tipo); return        # para() já esqueceu as outras
            if t - self._vivo >= VIVO_S: self._vivo = t; self._manda(q.VIVO)
            return
        if self.modo == CHAMANDO:
            if t - self._desde >= CHAMA_S: self._fecha(); self.avisa('A placa não entregou o comando a este PC. Clique em Comandar para tentar de novo.')
            elif t - self._ola >= OLA_S:
                self._ola, self._sorteado, self._proposta = t, self._sorteia(8), None
                self._envia(q.linha(q.monta(self._chave, b'A', q.OLA, 0, self.pc + self._sorteado)))
        self._olha(t)
    def sem_resposta(self, tipo): self.para(); self.avisa('A placa não respondeu a uma ordem. Mandei parar.', True)
    def _olha(self, t):
        if t - self._olhou >= OLHA_S: self._olhou = t; self._envia(q.linha(q.monta(None, b'A', q.OLHAR, 0)))
    def _manda(self, tipo, dados=b''):
        self._conta += 1
        self._envia((b'\n' if tipo == q.PARAR else b'') + q.linha(q.monta(self._sessao, b'A', tipo, self._conta, dados if tipo == q.PARAR else self._da_placa.to_bytes(4, 'little') + dados)))
        return self._conta
    def _ordem(self, tipo, dados=b''):
        conta = self._manda(tipo, dados)
        if self.modo != COMANDO: return False                                   # a porta caiu ao enviar
        self._pendentes[conta] = tipo, self.agora(), dados; return True
    def _manda_parar(self):
        self._parou_em = self.agora()
        if self._sessao: self._paradas.add(self._manda(q.PARAR)); return
        self._solta += 1; self._paradas.add(self._solta)
        self._envia(b'\n' + q.linha(q.monta(None, b'A', q.PARAR, self._solta)))
    def _fecha(self):
        self.modo, self._sessao, self._proposta, self._sorteado = OLHANDO, None, None, None
        self._pendentes.clear()
    def _caiu(self):
        self._fecha(); self.estado = None
        self.avisa('A placa parou de responder. Ela para sozinha em até 1,5 s sem ouvir este PC; se houver dúvida, aperte o botão de parada da placa.', True)

    def recebe(self, b):
        """Chamar em toda volta, mesmo sem bytes: é aqui que se percebe que o PC dormiu ou travou."""
        t = self.agora(); parado, self._chegou, self._tocou = t - self._tocou, self._tocou, t
        if parado >= DORMIU_S: self._acordou(parado); return                    # o que está na fila é de antes: não mostra
        for x in self.leitor.recebe(b): self._quadro(x)
    def _acordou(self, parado):
        self.leitor.limpa(); self.estado, self._ouvido, self._visto = None, -9.0, -9.0
        if self.modo == CHAMANDO: self.avisa('Este computador ficou parado e desistiu de pedir o comando. Clique em Comandar de novo.')
        if self.modo == COMANDO:
            if parado < SESSAO_S: self.para()                                   # a sessão ainda pode estar aberta; depois disso a placa já parou por silêncio
            self.avisa('Este computador ficou parado e largou o comando. Se houver dúvida, aperte o botão de parada da placa.', True)
        self._fecha()
    def _quadro(self, x):
        d = x.dados
        if x.tipo == q.AVISO and x.sem_assinatura and len(d) == 48:             # só para mostrar: nunca confirma uma parada
            self.placa = d[40:] if any(d[40:]) else None
            if self.modo != COMANDO: self._ouvido = self._visto = self._chegou; self.quem = d[39]; self._novo(le_estado(d[:39]))
        elif x.tipo == q.RESPOSTA and x.sem_assinatura and x.conta == 0 and len(d) == 10: self._resposta(d, solta=True)
        elif x.tipo == q.RECUSA and self.modo == CHAMANDO and len(d) == 1 and (d[0] == 1 or x.vale(self._chave)):
            self.recusa = textos.RECUSA.get(d[0], 'A placa recusou.')
        elif x.tipo == q.DESAFIO and self.modo == CHAMANDO and self._sorteado and len(d) == 24 and x.vale(self._chave) and d[16:] == self._sorteado and d[:8] == self._id:
            self._proposta = q.cmac(self._chave, b'S' + self.pc + self._sorteado + d[8:16])
            self._sorteado = None                                               # um desafio por OLÁ
            self._envia(q.linha(q.monta(self._proposta, b'A', q.CONFIRMA, 1)))
        elif x.tipo in (q.RESPOSTA, q.ESTADO):
            if self._sessao is None:
                if not (self._proposta and x.tipo == q.RESPOSTA and x.vale(self._proposta) and len(d) == 10 and d[0] == q.CONFIRMA and d[1] == 0): return
                self._sessao, self._proposta, self.modo, self.quem, self.recusa = self._proposta, None, COMANDO, 2, ''
                self._conta, self._da_placa, self._vivo = 1, x.conta, -9.0
                self._ouvido = self._chegou; self.placa = self._id
                self.avisa('Este PC está no comando.')
                return
            if x.conta <= self._da_placa or not x.vale(self._sessao): return
            self._da_placa, self._ouvido = x.conta, self._chegou
            if x.tipo == q.ESTADO:
                self._visto = self._chegou
                if self.armar == 1: self.armar = 2
                self._novo(le_estado(d))
            elif len(d) == 10: self._resposta(d)
    def _novo(self, e):
        antes, self.estado = self.estado, e
        falhou = e and e.fase == 7 and (antes is None or antes.fase != 7)       # há falha que aparece com a placa parada
        if falhou or e and antes and antes.energizada and not e.energizada: self.avisa(('FALHA. ' if falhou else 'Parou. ') + textos.motivo(e.motivo, e.canal) + ' ' + textos.o_que_fazer(e.motivo), falhou or e.motivo == 7)
    def _resposta(self, d, solta=False):
        tipo, r, conta, extra = struct.unpack('<2B2I', d)
        if tipo == q.PARAR:
            if self.parada is not None and conta in self._paradas and r == 0: self.parada, self._antes = None, self.estado; self._vivo = -9.0; self.avisa('A placa confirmou a parada.')
            return
        if solta or conta not in self._pendentes: return                        # VIVO recusado: o problema aparece pelo silêncio
        dados = self._pendentes.pop(conta)[2]
        if r > 1:
            falta = f' {textos.CAMPO.get(extra & 255, "")}' + (f', canal {(extra >> 8 & 255) + 1}' if extra >> 8 & 255 < 3 else '') if tipo == q.PROGRAMA and r == 3 else ''
            self.negada(tipo, r); self.avisa(textos.RESULTADO.get(r, f'A placa respondeu {r}, que este programa não conhece.') + falta)
        elif tipo == q.PROGRAMA:
            resumo = q.crc16(self._programa)
            if extra == resumo: self._ordem(q.ARMAR, struct.pack('<H', resumo))
            else: self.avisa(textos.RESULTADO[6])
        elif tipo == q.ARMAR: self.armar = 1
        elif tipo == q.CORRENTE:
            c, k = struct.unpack('<BH', dados)
            if self.estado: self.estado = replace(self.estado, canais=tuple(replace(x, pedida=k) if i == c else x for i, x in enumerate(self.estado.canais)))      # aceita: não espera o próximo ESTADO para mostrar
            if extra & 3: self.avisou(c, extra)
    def avisou(self, canal, bits): pass                                         # aviso de saturado (1) ou solto (2) que esta ordem apagou
    def negada(self, tipo, resultado): pass                                     # a sequência de ensaio usa
