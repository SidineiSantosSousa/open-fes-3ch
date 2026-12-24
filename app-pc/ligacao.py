"""Conversa com a placa pelo cabo, sem janela e sem porta: quem usa entrega os bytes, o relógio e a função de enviar.

Três situações: OLHANDO (sem chave; só pergunta o estado), CHAMANDO (a pessoa pediu o comando) e COMANDO (sessão aberta).
Nada volta sozinho: depois de uma queda, só um novo pedido da pessoa abre outra sessão."""
import struct
from dataclasses import dataclass, replace
import quadro as q
import textos

OLHANDO, CHAMANDO, COMANDO = 'olhando', 'chamando', 'comando'
OLHA_S, OLA_S, CHAMA_S, VIVO_S, CALADA_S, PARAR_S, DEMORA_S, RESPOSTA_S, DORMIU_S = 0.25, 1.0, 90.0, 0.4, 1.0, 0.1, 1.0, 1.0, 1.0
DEMOROU = 'A contração não saiu: a placa demorou a responder.'
SESSAO_S = 1.8                          # a placa fecha com 1,5 s
PASSO, MINIMA, SUBIDA, TETO = 50, 100, 200, 5000      # centésimos de mA: um toque, menor corrente com pulso, maior subida por ordem, maior pedido
SOBE, DESCE_S, ESTADO_S, FRESCA_S, DESISTE_S = 500, 0.1, 0.3, 0.6, 120.0      # barra: centésimos de mA por segundo, o ritmo em que a placa aplica; entre duas descidas; até o próximo ESTADO; idade em que um ESTADO já não basta para subir; quanto dura uma escolha sem poder subir

@dataclass(frozen=True)
class Canal:
    pedida: int; agora: int; saturado: bool; solto: bool; ligado: bool; saude: bool      # correntes pedidas, em centésimos de mA. A placa não mede corrente
    puxa: bool = False                  # no tempo ligado e antes da rampa de descida: só aí, por toque, a placa aceita subir
    falta_s: int = 0                    # segundos até a próxima contração do ciclo ou, por toque, até poder tocar de novo

@dataclass(frozen=True)
class Estado:
    fase: int; motivo: int; canal: int; passo: int
    testada: bool; programada: bool; parada_apertada: bool; pareando: bool
    espera_s: int; resta_s: int; entrada_mv: int; par_mv: int; sai_mv: int; pulados: int; recusados: int; canais: tuple; correcao_mv: int; por_toque: bool = False
    @property
    def energizada(self): return self.fase not in (0, 1, 7)                     # fase desconhecida conta como energizada
    @property
    def em_sessao(self): return self.fase in (5, 6)

ESTADO_N = 42                            # tamanho do ESTADO. O AVISO é ele, mais quem comanda e o número da placa
def le_estado(d):
    if len(d) != ESTADO_N: return None
    f, m, c, p, b, e, r, vin, par, sai, _, pul, rec = struct.unpack_from('<6B4HI2H', d)
    k = []
    for i in range(3):
        a, g, x, s = struct.unpack_from('<2H2B', d, 22 + 6 * i)
        k.append(Canal(a, g, *(bool(x >> n & 1) for n in range(5)), s))
    return Estado(f, m, c, p, *(bool(b >> n & 1) for n in range(4)), e, r, vin, par, sai, pul, rec, tuple(k), struct.unpack_from('<h', d, 40)[0], bool(b >> 4 & 1))

def decimos(s): return abs(s * 10 - round(s * 10)) < 1e-6      # a placa conta de 0,1 em 0,1 s

@dataclass(frozen=True)
class Programa:
    """Um ensaio com carga artificial. Tempos em segundos; os três canais usam os mesmos, e cada um pode começar mais tarde."""
    frequencia: int = 20; fase: int = 200; intervalo: int = 80; ligado: float = 20; repouso: float = 0; subida: float = 0; descida: float = 0; duracao: int = 300; canais: tuple = (1,)
    toque: bool = False; inicio: tuple = (0, 0, 0)      # toque: cada contração espera uma ordem, e o repouso é o descanso mínimo entre duas
    DURACAO_MAX = 300                   # o valor da etapa 8 de primeira-energizacao.md: ensaio pelo PC é curto, com a pessoa ao lado
    def problema(self):
        if not 1 <= self.duracao <= self.DURACAO_MAX: return f'A duração do ensaio vai de 1 a {self.DURACAO_MAX} s.'
        if not self.canais: return 'Escolha ao menos um canal.'
        try: self.bytes()
        except struct.error: return 'Há um número que não cabe na mensagem para a placa.'
        if not all(map(decimos, (self.ligado, self.repouso, self.subida, self.descida, *self.inicio))): return 'Os tempos vão de 0,1 em 0,1 s: há um com casas demais.'
        if round(self.ligado * 10) < self.firme_minimo: return 'Por toque, ponha ao menos ' + f'{self.firme_minimo / 10:g}'.replace('.', ',') + ' s em Ligado firme. Com menos, a corrente não tem tempo de subir, ou um toque sai mais fraco que o outro.'
    @property
    def firme_minimo(self):
        """Por toque, em décimos de segundo, a regra da placa: 0,5 s antes da rampa de descida, para a corrente poder sair do zero, e o tempo entre dois pulsos mais 0,1 s no alto, para sempre haver um pulso ali."""
        return max(5 - round(self.subida * 10), (1000 // self.frequencia + 199) // 100) if self.toque and self.frequencia else 0
    def bytes(self):
        ds = lambda s: round(s * 10)
        d = struct.pack('<3B2H', self.frequencia, self.intervalo, self.toque, ds(self.subida) + ds(self.ligado) + ds(self.descida) + ds(self.repouso), self.duracao)
        for c in (1, 2, 3):             # a área só faz sentido com eletrodo; a placa exige um número, e com resistor vai 1
            d += struct.pack('<2B2HBHB', 1, 1, self.fase, ds(self.inicio[c - 1]), ds(self.subida), ds(self.ligado), ds(self.descida)) if c in self.canais else bytes(10)
        return d

class Ligacao:
    def __init__(self, envia, agora, sorteia, avisa=lambda texto, grave=False: None):
        self._envia, self.agora, self._sorteia, self.avisa = envia, agora, sorteia, avisa
        self.pc = sorteia(8)            # muda a cada abertura do programa: um PC esquecido não volta a comandar
        self.leitor = q.Leitor()
        self.modo, self.recusa, self.estado, self.quem, self.placa = OLHANDO, '', None, 0, None
        self._ouvido = self._visto = self._olhou = -9.0                         # última mensagem boa; último ESTADO ou AVISO, que é o que a tela mostra
        self._chave = self._id = self._sessao = self._proposta = self._sorteado = None
        self._conta = self._da_placa = self._do_estado = 0                      # contadores: o deste PC, o da última mensagem da placa e o do último ESTADO
        self._pendentes, self._programa, self.canais, self.programa = {}, None, (), None
        self._solta = 0x80000000 | int.from_bytes(sorteia(3), 'little')        # longe dos contadores de sessão, que começam em 1
        self._tocou = self._chegou = agora()                                    # última volta, e a anterior: um quadro pode ter chegado a qualquer hora entre as duas
        self.armar = 0                                                          # 1: a placa aceitou o último ARMAR; 2: já chegou um ESTADO depois disso
        self._antes = None                                                      # o ESTADO que estava na tela quando a parada foi confirmada
        self.parada, self._paradas, self.pedidas = None, set(), 0      # parada: hora do pedido ainda sem confirmação; pedidas: quantas até hoje
        self.destino, self._mao, self._so_desce = [None] * 3, [False] * 3, [False] * 3      # barra de cada canal: ponto escolhido enquanto a corrente não chega nele; está na mão; a subida deste arrasto acabou, e daí em diante ele só baixa
        self._para_baixo, self._disse = [False] * 3, [False] * 3               # o ponto foi escolhido para baixar, e nunca faz a corrente subir; o registro já tem a linha deste limite de tensão
        self._toque = ()                                                        # canais de um clique em contrair que espera a resposta de outra ordem
        self._desce_em, self._sobe_em, self._andou, self._vez = [0.0] * 3, [0.0] * 3, [0.0] * 3, 0      # hora da próxima ordem de cada lado; último sinal de que o ponto interessa; último canal que subiu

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
        return self.modo == COMANDO and self.parada is None and not self.ocupada and not self.velho and self.estado is not None and not self.sem_noticia and self.estado.fase in fases

    @property
    def esperando(self): return bool(self._pendentes)                          # há ordem a caminho: a placa pode estar ligando agora
    @property
    def ocupada(self): return any(not p[3] for p in self._pendentes.values())  # há ordem de um clique a caminho. As que a barra manda sozinha não contam: não podem fazer um botão perder o clique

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
        self._pendentes.clear(); self._toque = (); self.esquece(); self.pedidas += 1
        if self.modo == CHAMANDO: self._fecha()                                 # quem manda parar desistiu de comandar
        if self.parada is None: self.parada, self._paradas = self.agora(), set()
        self._manda_parar()
    def testa(self): return self.pode(1) and self._ordem(q.TESTAR, b'\xA5')
    def reconhece(self): return self.pode(7) and self._ordem(q.RECONHECER)
    def inicia(self): return self.pode(4) and self._ordem(q.INICIAR)
    def arma(self, programa):
        """Manda o programa e, se a placa aceitar exatamente ele, arma. Corrente em zero."""
        if not self.pode(1) or programa.problema(): return False
        self._programa, self.canais, self.programa, self.armar = programa.bytes(), programa.canais, programa, 0
        return self._ordem(q.PROGRAMA, self._programa)
    @property
    def _ouve(self): return self.modo == COMANDO and self.parada is None and self.estado is not None and not self.velho and self.estado.em_sessao
    def corrente(self, canal, valor, da_barra=False):
        """canal de 1 a 3, valor em centésimos de mA. Descer vale mesmo com outra ordem sem resposta. Uma ordem que não vem da barra desfaz o ponto escolhido nela."""
        if not self._ouve: return False
        k = self.estado.canais[canal - 1]
        if valor > k.pedida and (self.ocupada or self._a_caminho(canal) or self.estado.por_toque and not k.puxa): return False
        if not da_barra: self.esquece(canal)
        return self._ordem(q.CORRENTE, struct.pack('<BH', canal - 1, max(0, min(TETO, valor))), da_barra, valor < k.pedida)
    def _a_caminho(self, canal): return [struct.unpack('<BH', d)[1] for tipo, _, d, *_ in self._pendentes.values() if tipo == q.CORRENTE and d[0] == canal - 1]
    def menor(self, canal): return min([self.estado.canais[canal - 1].pedida, *self._a_caminho(canal)])      # a menor corrente que o canal tem ou vai ter com as ordens que já saíram
    def passo(self, canal, quanto):
        """Um clique em "+" ou "−"; None zera. Com a corrente ainda indo para o ponto da barra, "+" põe o ponto um passo acima."""
        if not self._ouve: return False
        if quanto is None: return self.corrente(canal, 0)
        if quanto > 0 and self.destino[canal - 1] is not None: self._escolhe(canal, max(MINIMA, self.ponto(canal) + quanto)); return True
        v = self.menor(canal)
        if quanto > 0: return self.corrente(canal, max(MINIMA, v + quanto))
        d = self.destino[canal - 1]; v = v if d is None else min(v, d); return self.corrente(canal, 0 if v + quanto < MINIMA else v + quanto)      # um "−" conta também do ponto em que a mão deixou a barra

    # ---- a barra: a pessoa escolhe um ponto e a corrente vai atrás ----
    def pode_escolher(self, canal): return self._ouve and self.estado.fase == 5 and canal in self.canais and not self.estado.canais[canal - 1].saturado      # um ponto mais alto, mesmo em repouso: a corrente espera a próxima contração para subir
    def pode_arrastar(self, canal): return self.pode_escolher(canal) or self._ouve and (self.menor(canal) > 0 or self.destino[canal - 1] is not None)
    def ponto(self, canal):
        d = self.destino[canal - 1]; return d if d is not None else self.estado.canais[canal - 1].pedida if self.estado and self.estado.em_sessao else 0
    def pega(self, canal):
        """A pessoa pegou a barra. Só então leva() vale, e só até algo esquecer o ponto: um botão, parar, carga solta, ordem recusada, falta de notícia. No limite de tensão ela continua na mão, mas daí em diante só baixa."""
        self._mao[canal - 1], self._so_desce[canal - 1] = self.pode_arrastar(canal), False; return self._mao[canal - 1]
    def leva(self, canal, valor):
        """Novo ponto. Para baixo a corrente muda na hora; para cima, sobe aos poucos. Falso: a barra saiu da mão, e é preciso pegar de novo."""
        if not self._mao[canal - 1] or not self.pode_arrastar(canal): return False
        p = 0 if valor < MINIMA / 2 else max(MINIMA, int(valor + PASSO / 2) // PASSO * PASSO)
        self._escolhe(canal, p if self.pode_escolher(canal) and not self._so_desce[canal - 1] else min(p, self.menor(canal))); self._segue(canal); return True
    def larga(self, canal): self._mao[canal - 1] = False                       # a corrente continua até o ponto
    def presa(self, canal): return self._mao[canal - 1] and self._so_desce[canal - 1] and self.pode_escolher(canal)      # está na mão, e para subir basta soltar e pegar de novo
    def desiste(self, canal): self._segue(canal, so_desce=True); self.esquece(canal)      # o Windows tomou o mouse: nada mais sobe, e a descida que faltava sai agora
    def sai(self):
        """A janela saiu da frente, ou a placa calou: nada mais sobe, e o clique em contrair que esperava não vale mais. Verdadeiro se havia um."""
        esperava, self._toque = bool(self._toque), ()
        for c in (1, 2, 3): self.desiste(c)                                     # o que faltava descer sai antes
        return esperava
    def esquece(self, *canais):
        """A corrente fica onde está, e a barra volta para ela. Sem canal, vale para todos."""
        for c in canais or (1, 2, 3): self.destino[c - 1], self._mao[c - 1] = None, False
    def _acaba_subida(self, canal):
        """Nada mais sobe. Com a barra na mão o arrasto continua valendo, só para baixo."""
        if not self._mao[canal - 1]: self.esquece(canal); return
        self._so_desce[canal - 1] = True
        if self._quer_subir(canal): self.destino[canal - 1] = None
    def _quer_subir(self, canal): d = self.destino[canal - 1]; return d is not None and d > self.menor(canal)      # acima do que o canal tem, ou vai ter com o que já saiu
    def _limite(self, i):
        """Faltou tensão, e a placa já baixou sozinha. Um limite, uma linha no registro, conte primeiro a resposta de uma ordem ou o ESTADO."""
        self._so_desce[i] = True
        if not self._disse[i]: self._disse[i] = True; self.limitou(i) or self.avisa(f'O canal {i + 1} {textos.LIMITE}')
    def _nao_subiu(self, canal, valor, continua):
        """A placa não aceitou este valor: a contração acabou, ou faltou tensão, e ela já tem menos que isso. Se a mão está mais embaixo, a descida sai agora. Senão a subida espera o próximo ESTADO, ou acaba: quem escolheu este ponto para baixar não quer subir até ele."""
        i, d = canal - 1, self.destino[canal - 1]
        if self.estado and valor < self.estado.canais[i].pedida: self._mostra(i, valor)
        if d is not None and self._ouve and d < self.menor(canal): self._desce_em[i] = 0.0; self._segue(canal)
        elif continua and not (d is not None and self._para_baixo[i]): self._sobe_em[i] = self.agora() + ESTADO_S
        elif self.estado: self._acaba_subida(canal)
    def _mostra(self, i, k): self.estado = replace(self.estado, canais=tuple(replace(x, pedida=k) if n == i else x for n, x in enumerate(self.estado.canais)))
    def _escolhe(self, canal, p): self._para_baixo[canal - 1] = p < self.estado.canais[canal - 1].pedida and p <= self.menor(canal); self.destino[canal - 1], self._andou[canal - 1] = min(p, TETO), self.agora()
    def _segue(self, canal, so_desce=False):
        """Leva a corrente para o ponto. Descer é uma ordem só. Subir é um passo por vez, sem outra ordem a caminho, no ritmo em que a placa aplica e só com o canal puxando: o pedido nunca corre na frente do que já está saindo.
        so_desce: a mão largou, ou vem uma contração. Se um passo da subida ainda pode chegar à placa, a descida vai atrás dele."""
        i, d, t = canal - 1, self.destino[canal - 1], self.agora()
        if d is None or not self._ouve: return
        k, menor = self.estado.canais[i], self.menor(canal)
        if d == k.pedida and not self._a_caminho(canal): self.destino[i] = None
        elif d < (max(k.pedida, *self._a_caminho(canal), 0) if so_desce else menor):
            if so_desce or t >= self._desce_em[i]: self._desce_em[i] = t + DESCE_S; self.corrente(canal, min(d, menor), da_barra=True)
        elif so_desce: pass
        elif d > k.pedida and t >= self._sobe_em[i] and not self._pendentes and self.pode_escolher(canal) and k.puxa and t - self._visto < FRESCA_S:
            novo = min(d, MINIMA if k.pedida < MINIMA else k.pedida + PASSO); self._sobe_em[i], self._andou[i], self._vez = t + (novo - k.pedida) / SOBE, t, i; self.corrente(canal, novo, da_barra=True)
        elif t - self._andou[i] >= DESISTE_S: self.esquece(canal)               # escolhido há muito tempo: não surpreende ninguém na próxima contração
    def pronto(self, *canais):
        """Um clique em contrair vale agora. Vale também com ordens de corrente a caminho: ele espera por elas. Ver toca()."""
        return self._ouve and not self.sem_noticia and self.estado.fase == 5 and self.estado.por_toque and not self._toque and all(p[0] == q.CORRENTE for p in self._pendentes.values()) and all(c in self.canais and not self.estado.canais[c - 1].falta_s for c in canais)
    @property
    def toque_espera(self): return bool(self._toque)
    def contraindo(self, canal):
        """Por toque: o canal está contraindo, ou ainda vai começar por causa do último clique. O que passa disso é descanso."""
        e, p = self.estado, self.programa
        if e is None or e.fase != 5 or not e.por_toque: return False
        k = e.canais[canal - 1]; return k.ligado or self.modo == COMANDO and canal in self.canais and k.falta_s - 1 >= round(p.repouso - p.inicio[canal - 1], 1)
    def toca(self, *canais):
        """Por toque: uma contração destes canais, de 1 a 3. Quem estiver contraindo e não for pedido solta. Sem canal, só solta, e vale mesmo com outra ordem sem resposta.
        O clique em contrair espera a placa responder às ordens que já saíram: a contração começa na corrente nova. Se uma delas se perder, tudo para em 1 s e a contração não vem."""
        e = self.estado
        if not self.pronto(*canais) if canais else self.modo != COMANDO or self.parada is not None or e is None or self.velho or e.fase != 5 or not e.por_toque: return False
        for c in (1, 2, 3): self._segue(c, so_desce=True) if canais else self.desiste(c)      # a descida que esperava a vez sai antes, e a contração já começa com ela. Soltar é também desistir da subida, como no aplicativo
        if self.modo != COMANDO: return False                                   # a porta caiu ao enviar
        self._toque = canais
        return self._contrai() if canais else self._ordem(q.DISPARAR, b'\0')
    def _contrai(self):
        if not self._toque or self._pendentes: return bool(self._toque)
        canais, self._toque = self._toque, ()
        if self.pronto(*canais): return self._ordem(q.DISPARAR, bytes((sum(1 << c - 1 for c in canais),)))
        if self.sem_noticia: self.avisa(DEMOROU)                                # a resposta veio, mas a tela já não vale
        return False

    # ---- por dentro ----
    def tique(self):
        """Chamar a cada 50 ms ou menos."""
        t = self.agora()
        if self.sem_noticia:
            if self.sai(): self.avisa(DEMOROU)
            self.estado = None
        if self.parada is not None:
            if t - self._parou_em >= PARAR_S: self._manda_parar()
            if self.modo == COMANDO and t - self._ouvido >= SESSAO_S: self._caiu()
            if self.modo != COMANDO: self._olha(t)
            return
        if self.modo == COMANDO:
            if t - self._ouvido >= SESSAO_S: self._caiu(); return
            for tipo, quando, *_ in list(self._pendentes.values()):
                if t - quando >= RESPOSTA_S: self.sem_resposta(tipo); return        # para() já esqueceu as outras
            if t - self._vivo >= VIVO_S: self._vivo = t; self._manda(q.VIVO)
            primeiro = self._vez + 1
            for i in range(3): self._segue((primeiro + i) % 3 + 1)              # com dois canais subindo, um passo de cada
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
        self._envia((b'\n' if tipo == q.PARAR else b'') + q.linha(q.monta(self._sessao, b'A', tipo, self._conta, dados if tipo == q.PARAR else (self._do_estado if tipo == q.CORRENTE else self._da_placa).to_bytes(4, 'little') + dados)))      # uma corrente cita o ESTADO que está na tela: por ele a placa sabe se a pessoa já viu que a carga soltou
        return self._conta
    def _ordem(self, tipo, dados=b'', da_barra=False, desce=False):
        conta = self._manda(tipo, dados)
        if self.modo != COMANDO: return False                                   # a porta caiu ao enviar
        self._pendentes[conta] = tipo, self.agora(), dados, da_barra, desce; return True
    def _manda_parar(self):
        self._parou_em = self.agora()
        if self._sessao: self._paradas.add(self._manda(q.PARAR)); return
        self._solta += 1; self._paradas.add(self._solta)
        self._envia(b'\n' + q.linha(q.monta(None, b'A', q.PARAR, self._solta)))
    def _fecha(self):
        self.modo, self._sessao, self._proposta, self._sorteado = OLHANDO, None, None, None
        self._pendentes.clear(); self._toque = (); self.esquece()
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
        if x.tipo == q.AVISO and x.sem_assinatura and len(d) == ESTADO_N + 9:             # só para mostrar: nunca confirma uma parada
            self.placa = d[ESTADO_N + 1:] if any(d[ESTADO_N + 1:]) else None
            if self.modo != COMANDO: self._ouvido = self._visto = self._chegou; self.quem = d[ESTADO_N]; self._novo(le_estado(d[:ESTADO_N]))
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
                self._conta, self._da_placa, self._do_estado, self._vivo = 1, x.conta, x.conta, -9.0
                self._ouvido = self._chegou; self.placa = self._id
                self.avisa('Este PC está no comando.')
                return
            if x.conta <= self._da_placa or not x.vale(self._sessao): return
            self._da_placa, self._ouvido = x.conta, self._chegou
            if x.tipo == q.ESTADO:
                self._visto, self._do_estado = self._chegou, x.conta
                if self.armar == 1: self.armar = 2
                self._novo(le_estado(d))
            elif len(d) == 10: self._resposta(d)
            self._contrai()
    def _novo(self, e):
        antes, self.estado = self.estado, e
        for c in (1, 2, 3):
            if e is None or not e.em_sessao or e.canais[c - 1].solto and not (antes and antes.canais[c - 1].solto): self.esquece(c)
            elif self._quer_subir(c) and (self._para_baixo[c - 1] or not self.pode_escolher(c)): self._acaba_subida(c)
            if e and e.em_sessao and self.modo == COMANDO and e.canais[c - 1].saturado and antes and not antes.canais[c - 1].saturado: self._limite(c - 1)      # o limite chegou nesta pegada, mesmo com a corrente já no ponto. pega() desfaz
            self._disse[c - 1] = False
        falhou = e and e.fase == 7 and (antes is None or antes.fase != 7)       # há falha que aparece com a placa parada
        if falhou or e and antes and antes.energizada and not e.energizada: self.avisa(('FALHA. ' if falhou else 'Parou. ') + textos.motivo(e.motivo, e.canal) + ' ' + textos.o_que_fazer(e.motivo), falhou or e.motivo == 7)
    def _resposta(self, d, solta=False):
        tipo, r, conta, extra = struct.unpack('<2B2I', d)
        if tipo == q.PARAR:
            if self.parada is not None and conta in self._paradas and r == 0: self.parada, self._antes = None, self.estado; self._vivo = -9.0; self.avisa('A placa confirmou a parada.')
            return
        if solta or conta not in self._pendentes: return                        # VIVO recusado: o problema aparece pelo silêncio
        _, _, dados, da_barra, desce = self._pendentes.pop(conta)
        if tipo == q.CORRENTE: c, k = struct.unpack('<BH', dados); x = self.estado and self.estado.canais[c]
        limite = tipo == q.CORRENTE and r in (0, 1, 10, 15) and bool(extra & 1)      # o canal já estava no limite de tensão quando a ordem chegou, com a corrente que a placa baixou sozinha. Um "+" recusado por ser grande demais é isso também
        if limite and x and not x.saturado: self._limite(c)                     # o ESTADO ainda não contou
        if r > 1 and tipo == q.CORRENTE:
            if da_barra and r in (10, 15, 18): self._nao_subiu(c + 1, k, continua=r == 18); return      # acabou a contração ou faltou tensão com a ordem a caminho
            self.esquece(c + 1) if r in (2, 4) else self.desiste(c + 1)
            if r == 2 and extra & 2: self.avisou(c, extra); return              # a carga soltou antes de este PC saber, e a placa não religou: o próximo ESTADO conta
            if da_barra and r in (2, 4): return                                 # a sessão acabou com a ordem a caminho: o ESTADO já conta
            if limite: self.negada(tipo, r); return                             # o registro já tem a linha dele
            if r == 18 and desce and not self.negada(tipo, r): return           # quem baixou não errou, a placa é que já tinha menos. Numa sequência a frase sai, para dizer por que ela acabou
        if r > 1:
            falta = f' {textos.CAMPO.get(extra & 255, "")}' + (f', canal {(extra >> 8 & 255) + 1}' if extra >> 8 & 255 < 3 else '') if tipo == q.PROGRAMA and r == 3 else ''
            self.negada(tipo, r); self.avisa(textos.RESULTADO.get(r, f'A placa respondeu {r}, que este programa não conhece.') + falta)
        elif tipo == q.PROGRAMA:
            resumo = q.crc16(self._programa)
            if extra == resumo: self._ordem(q.ARMAR, struct.pack('<H', resumo))
            else: self.avisa(textos.RESULTADO[6])
        elif tipo == q.ARMAR: self.armar = 1
        elif tipo == q.CORRENTE:
            if self.estado: self._mostra(c, k)                                  # aceita: não espera o próximo ESTADO para mostrar
            if self.estado and self._so_desce[c] and self._quer_subir(c + 1): self._acaba_subida(c + 1)      # a mão já tinha voltado para cima
            if extra & 3: self.avisou(c, extra)
        elif tipo == q.DISPARAR and self.estado: self.estado = replace(self.estado, canais=tuple(replace(x, falta_s=max(1, x.falta_s)) if dados[0] >> i & 1 else x for i, x in enumerate(self.estado.canais)))      # um segundo clique, antes do próximo ESTADO, não sai
    def avisou(self, canal, bits): pass                                         # aviso de saturado (1) ou solto (2) que a placa tinha antes desta ordem
    def negada(self, tipo, resultado): pass                                     # a sequência de ensaio usa os três. Verdadeiro: ela acabou por isso
    def limitou(self, canal): pass
