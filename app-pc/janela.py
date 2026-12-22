"""Janela do PC para a placa T2, pela porta J5. SÓ PARA BANCADA, COM CARGA ARTIFICIAL. Nunca com uma pessoa ligada à placa.

Uso: o Python que vem com o KiCad já tem tudo:  pythonw.exe janela.py
Tudo corre na mesma linha de execução: se esta janela travar, os sinais de vida param e a placa desarma sozinha em até 1,5 s."""
import ctypes, os, sys, time, traceback
import wx
import ligacao as lg, porta, sequencia, textos

FUNDO, PAPEL, TINTA, CLARA, VERMELHO, ESCURO, AMBAR, VERDE, CINZA = '#EEF0F2', '#FFFFFF', '#1C2126', '#5B6570', '#C4231C', '#7A1510', '#B45F06', '#2E6B3A', '#69737D'
virg = lambda x, n=1: f'{x:.{n}f}'.replace('.', ',')
ma = lambda k: virg(k / 100, 1 if k % 10 == 0 else 2)
VALE_S = 60                              # quanto dura uma confirmação marcada e não usada
u32 = ctypes.windll.user32; u32.GetForegroundWindow.restype = u32.GetLastActivePopup.restype = ctypes.c_void_p
u32.GetLastActivePopup.argtypes = [ctypes.c_void_p]; u32.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]; u32.GetAsyncKeyState.restype = ctypes.c_short

class Janela(wx.Frame):
    def __init__(self, fonte=porta, titulo='Placa T2: bancada pelo PC', agora=time.monotonic):
        super().__init__(None, title=titulo, style=wx.DEFAULT_FRAME_STYLE & ~wx.MINIMIZE_BOX)       # sem minimizar: o botão de parar fica à vista
        self.fonte, self.porta, self.seq, self.arquivo, self.origem, self.fechando, self.ativa = fonte, None, None, None, None, False, True
        self.defeito, self.dialogo, self.esc, self.marcou, self.agora = False, False, False, {}, agora
        self.l = lg.Ligacao(self.envia, agora, os.urandom, self.avisa)
        self.monta()
        self.Bind(wx.EVT_CHAR_HOOK, self.tecla); self.Bind(wx.EVT_ACTIVATE, self.foco); self.Bind(wx.EVT_CLOSE, self.fecha)
        self.relogio = wx.Timer(self); self.Bind(wx.EVT_TIMER, self.tique, self.relogio); self.relogio.Start(20)
        self.lista_portas(); self.mostra()

    # ---- montagem ----
    def monta(self):
        self.SetFont(wx.Font(wx.FontInfo(10).FaceName('Segoe UI'))); self.SetBackgroundColour(FUNDO)
        p = self.p = wx.Panel(self); p.SetBackgroundColour(FUNDO); p.SetForegroundColour(TINTA)
        fora = wx.BoxSizer(wx.VERTICAL); D = self.FromDIP
        self.parar = wx.Button(p, label='', size=(-1, D(64)), style=wx.BORDER_NONE); self.parar.SetFont(wx.Font(wx.FontInfo(19).Bold().FaceName('Segoe UI')))
        self.parar.SetForegroundColour('white'); self.parar.Bind(wx.EVT_BUTTON, lambda e: self.para())
        fora.Add(self.parar, 0, wx.EXPAND)
        self.nota = self.texto(p, '', cor=VERMELHO, negrito=True); fora.Add(self.nota, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 14)
        self.fase = self.texto(p, '', tam=20, negrito=True); fora.Add(self.fase, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 14)
        self.sobre = self.texto(p, '', cor=CLARA, linhas=2); fora.Add(self.sobre, 0, wx.EXPAND | wx.LEFT | wx.RIGHT, 14)
        lado = wx.BoxSizer(wx.HORIZONTAL); esq, dir_ = wx.BoxSizer(wx.VERTICAL), wx.BoxSizer(wx.VERTICAL)
        self.caixa_ligacao(p, esq); self.caixa_ensaio(p, esq); self.caixa_passos(p, dir_); self.caixa_canais(p, dir_)
        lado.Add(esq, 10, wx.EXPAND | wx.RIGHT, 14); lado.Add(dir_, 11, wx.EXPAND); fora.Add(lado, 0, wx.EXPAND | wx.ALL, 14)
        self.registro = wx.TextCtrl(p, style=wx.TE_MULTILINE | wx.TE_READONLY | wx.BORDER_NONE, size=(-1, D(84))); self.registro.SetBackgroundColour(PAPEL)
        fora.Add(self.registro, 1, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 14)
        p.SetSizer(fora); tudo = wx.BoxSizer(); tudo.Add(p, 1, wx.EXPAND); self.SetSizer(tudo); self.SetClientSize((D(980), p.GetBestSize().height)); self.SetMinSize(self.GetSize())
    def texto(self, pai, t, tam=10, cor=TINTA, negrito=False, linhas=1):
        x = wx.StaticText(pai, label=t, style=wx.ST_NO_AUTORESIZE); f = wx.FontInfo(tam).FaceName('Segoe UI'); x.SetFont(wx.Font(f.Bold() if negrito else f)); x.SetForegroundColour(cor)
        x.SetMinSize((-1, x.GetTextExtent('Ág').height * linhas + 2)); return x
    def caixa(self, p, onde, titulo, estica=0):
        c = wx.Panel(p); c.SetBackgroundColour(PAPEL); s = wx.BoxSizer(wx.VERTICAL); s.Add(self.texto(c, titulo, 11, negrito=True), 0, wx.EXPAND | wx.ALL, 10)
        c.SetSizer(s); onde.Add(c, estica, wx.EXPAND | wx.BOTTOM, 14); return c, s
    def botao(self, c, t, f): b = wx.Button(c, label=t, size=(-1, self.FromDIP(28))); b.Bind(wx.EVT_BUTTON, lambda e: f()); return b
    def linha(self, s, *itens, estica=0):
        h = wx.BoxSizer(wx.HORIZONTAL)
        for i, x in enumerate(itens): h.Add(x, 1 if i == estica else 0, wx.ALIGN_CENTER_VERTICAL | wx.RIGHT, 8)
        s.Add(h, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
    def caixa_ligacao(self, p, onde):
        c, s = self.caixa(p, onde, 'Ligação')
        self.escolha = wx.Choice(c); self.escolha.Bind(wx.EVT_LEFT_DOWN, lambda e: (self.lista_portas(), e.Skip())); self.b_porta = self.botao(c, 'Abrir a porta', self.abre_ou_fecha); self.linha(s, self.escolha, self.b_porta)
        self.t_chave = self.texto(c, 'Sem chave: dá para olhar e parar.', cor=CLARA); self.b_chave = self.botao(c, 'Escolher a chave...', self.escolhe_chave); self.linha(s, self.t_chave, self.b_chave)
        self.t_quem = self.texto(c, ''); self.b_comanda = self.botao(c, 'Comandar por este PC', self.comanda); self.linha(s, self.t_quem, self.b_comanda)
        self.t_recusa = self.texto(c, '', cor=AMBAR, linhas=3); s.Add(self.t_recusa, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
    def caixa_ensaio(self, p, onde):
        c, s = self.caixa(p, onde, 'Ensaio', 1); g = wx.FlexGridSizer(cols=4, hgap=8, vgap=6); self.campos = {}
        for nome, rotulo in (('frequencia', 'Frequência (Hz)'), ('fase', 'Fase (µs)'), ('intervalo', 'Intervalo (µs)'), ('duracao', 'Duração (s)'), ('ligado', 'Ligado (s)'), ('repouso', 'Repouso (s)'), ('subida', 'Subida (s)'), ('descida', 'Descida (s)')):
            x = self.campos[nome] = wx.TextCtrl(c, value=str(getattr(lg.Programa, nome)), size=(self.FromDIP(62), -1)); g.Add(wx.StaticText(c, label=rotulo), 0, wx.ALIGN_CENTER_VERTICAL); g.Add(x)
        s.Add(g, 0, wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        self.inclui = [wx.CheckBox(c, label=f'Canal {i}') for i in (1, 2, 3)]; self.inclui[0].SetValue(True); self.linha(s, *self.inclui, estica=-1)
        self.d_seq = 'Sem sequência: a corrente é ajustada à mão.'; self.t_seq = self.texto(c, '', cor=CLARA, linhas=2); self.b_seq = self.botao(c, 'Abrir sequência...', self.escolhe_sequencia); self.linha(s, self.t_seq, self.b_seq)
    def caixa_passos(self, p, onde):
        c, s = self.caixa(p, onde, 'Ordens')
        self.ok_vazias = wx.CheckBox(c, label='As três saídas estão vazias'); self.b_testa = self.botao(c, 'Testar', self.testa); self.linha(s, self.ok_vazias, self.b_testa)
        self.ok_carga, self.ok_garra = (wx.CheckBox(c, label=t) for t in ('Só há carga artificial nas saídas', 'Osciloscópio só com ponta diferencial, ou a bateria e sem USB')); v = wx.BoxSizer(wx.VERTICAL); v.Add(self.ok_carga, 0, wx.BOTTOM, 6); v.Add(self.ok_garra)
        self.b_arma = self.botao(c, 'Armar', self.arma); self.linha(s, v, self.b_arma)
        for b in (self.b_testa, self.b_arma): b.SetMinSize(self.FromDIP(wx.Size(112, 28)))
        self.t_dica = self.texto(c, '', cor=AMBAR, linhas=2); self.b_inicia = self.botao(c, 'Iniciar', self.inicia); self.b_reconhece = self.botao(c, 'Reconhecer a falha', self.reconhece); self.linha(s, self.t_dica, self.b_reconhece, self.b_inicia)
        for x in (self.ok_vazias, self.ok_carga, self.ok_garra): x.Bind(wx.EVT_CHECKBOX, self.marca)
    def caixa_canais(self, p, onde):
        c, s = self.caixa(p, onde, 'Corrente pedida', 1); self.canais = []; s.Add(self.texto(c, 'A placa não mede a corrente: quem mede é o osciloscópio, na carga.', cor=CLARA), 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        for i in (1, 2, 3):
            v, a = self.texto(c, '', 13, negrito=True), self.texto(c, '', 9, cor=CLARA, linhas=2); v.SetMinSize((self.FromDIP(84), -1)); bs = [self.botao(c, t, lambda i=i, k=k: self.corrente(i, k)) for t, k in (('Zerar', None), ('−', -lg.PASSO), ('+', lg.PASSO))]
            for b in bs: b.SetMinSize(self.FromDIP(wx.Size(52, 32)))
            self.linha(s, self.texto(c, f'Canal {i}'), v, a, *bs, estica=2); self.canais.append((v, a, bs))
        self.t_numeros = self.texto(c, '', cor=CLARA, linhas=2); s.Add(self.t_numeros, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)

    # ---- cabo ----
    def envia(self, b):
        if self.porta:
            try: self.porta.escreve(b)
            except OSError as e: self.caiu(e)
    def caiu(self, e):
        if self.porta: self.porta.fecha(); self.porta = None
        self.avisa(f'{e} Se a placa estava ligada, aperte o botão de parada dela.', True); self.encerra('o cabo caiu'); self.l._fecha(); self.l.estado = None
    def lista_portas(self):
        """Nenhuma porta vem escolhida: ela pode ser de outro aparelho, e abrir já escreve nela."""
        if self.porta: return
        ps, antes = self.fonte.portas(), self.escolha.GetStringSelection(); self.escolha.Set(['Escolha a porta do adaptador' if ps else 'Nenhuma porta: ligue o adaptador', *ps]); self.escolha.SetSelection(ps.index(antes) + 1 if antes in ps else 0)
    def abre_ou_fecha(self):
        if self.porta: self.porta.fecha(); self.porta = None; self.l.solta(); self.l.parada = None; self.l.estado = None; self.mostra(); return      # só com o comando já largado: ver mostra()
        if self.escolha.GetSelection() < 1: self.avisa('Escolha na lista a porta do adaptador USB (sinais de 3,3 V). Para saber qual é: olhe a lista sem ele, ligue o adaptador e clique na lista de novo.'); return
        nome = self.escolha.GetStringSelection()
        try: self.porta = self.fonte.Porta(nome); self.avisa(f'Porta {nome} aberta. Confira se é a do cabo da J5.')
        except OSError as e: self.avisa(str(e), True)
        self.mostra()
    def tique(self, _):
        try:
            if self.porta:
                try: self.l.recebe(self.porta.le())
                except OSError as e: self.caiu(e)
            if self.porta: self.l.tique()
            self.olha_esc()
            if self.dialogo and self.energia: self.fecha_dialogo()
            if self.seq:
                self.seq.tique()
                if self.seq.fim: self.avisa(self.seq.texto() + ' ' + textos.MEXER_NA_CARGA); self.seq = None
            self.mostra()
        except Exception: self.quebrou(traceback.format_exc()); return
        if self.fechando and self.l.parada is not None and (not self.porta or self.l.parada_atrasada): self.fechando = False; self.avisa('Não fechei: a parada não foi confirmada. Aperte o botão de parada da placa. Depois feche de novo.', True)
        elif self.fechando and self.l.parada is None: self.some()
    def quebrou(self, texto):
        """Defeito deste programa. Manda parar uma vez e se cala: se era este PC no comando, a placa também para sozinha em até 1,5 s."""
        if self.defeito: return
        self.defeito = True; self.relogio.Stop()
        try: self.porta and self.l.para()
        except Exception: pass
        self.parar.SetFocus()
        for x in (self.b_porta, self.b_chave, self.b_comanda, self.b_seq, self.b_testa, self.b_arma, self.b_inicia, self.b_reconhece, self.escolha, self.ok_vazias, self.ok_carga, self.ok_garra, *(b for c in self.canais for b in c[2])): x.Enable(False)
        self.registro.AppendText('\nDEFEITO NESTE PROGRAMA. Aperte o botão de parada da placa, feche esta janela e abra de novo.\n' + texto); Janela.mostra(self); wx.Bell()
    def some(self): self.fechando = False; self.relogio.Stop(); self.porta and self.porta.fecha(); self.porta = None; self.Destroy()
    def olha_esc(self):
        """Esc também com o menu do sistema aberto, a janela em movimento ou o mouse preso: nesses casos a tecla não chega a tecla()."""
        baixa = u32.GetForegroundWindow() == self.GetHandle() and u32.GetAsyncKeyState(0x1B) < 0
        if baixa and not self.esc: self.para()
        self.esc = baixa
    def fecha_dialogo(self):
        """Apareceu energia com um arquivo sendo escolhido: a janela de arquivo cobre o PARAR TUDO."""
        h = u32.GetLastActivePopup(self.GetHandle())
        if h and h != self.GetHandle(): u32.PostMessageW(h, 0x0111, 2, 0)       # WM_COMMAND, IDCANCEL
    @property
    def energia(self): return self.porta is not None and (self.l.estado.energizada if self.l.estado else self.l.modo == lg.COMANDO)

    # ---- pessoa ----
    def para(self):
        self.encerra('parada pedida')
        if self.porta:
            try: self.l.para()
            except Exception: self.quebrou(traceback.format_exc())
        self.mostra()
    def encerra(self, porque):
        if self.seq: self.seq.acaba(porque)
    def tecla(self, e):
        if e.GetKeyCode() != wx.WXK_ESCAPE: e.Skip(); return
        if self.esc and not self.energia and e.GetRawKeyFlags() & 0x40000000: return      # repetição de um aperto já tratado, como o que fechou o arquivo. Com energia, todo Esc para
        self.esc = True; self.para()
    def marca(self, e): self.marcou[e.GetEventObject()] = self.agora(); self.mostra()
    def foco(self, e): self.ativa = e.GetActive(); e.Skip()
    def fecha(self, e):
        manda = self.porta and (self.l.modo == lg.COMANDO or self.l.parada is not None)      # parada sem confirmação: talvez o celular esteja com pulsos
        self.encerra('a janela foi fechada')                 # só depois da conta: o PARAR dela pode ser o que descobre que o cabo caiu
        if manda or self.defeito: self.para()
        if manda and e.CanVeto() and not self.defeito and not self.l.parada_atrasada: self.fechando = True; e.Veto(); return      # espera a confirmação; sem ela, não fecha
        self.some()
    def abre_arquivo(self, titulo, tipo):
        with wx.FileDialog(self, titulo, wildcard=tipo, style=wx.FD_OPEN | wx.FD_FILE_MUST_EXIST) as d:
            self.dialogo = True
            try: escolheu = d.ShowModal() == wx.ID_OK
            finally:
                self.dialogo = False
                if not self.energia: self.esc = True          # o Esc que fechou o arquivo ainda está embaixo: só vale de novo depois de solto
            if not escolheu or self.energia: return None, None
            nome = d.GetPath()
        try: return nome, self.le_arquivo(nome)
        except (OSError, ValueError) as e: self.avisa(f'Não consegui ler {os.path.basename(nome)}: {getattr(e, "strerror", None) or e}', True); return None, None
    def le_arquivo(self, nome):
        if os.path.getsize(nome) > 65536: raise ValueError('o arquivo é grande demais.')
        with open(nome, encoding='utf-8-sig') as f:
            try: return f.read()
            except UnicodeDecodeError: raise ValueError('o texto não está em UTF-8. Salve de novo com essa codificação.') from None
    def escolhe_chave(self):
        nome, t = self.abre_arquivo('Chave da placa', 'Chave (chave-*.txt)|chave-*.txt|Todos|*.*')
        if t is None: return
        try: self.l.usa_chave(t); self.t_chave.SetLabel(os.path.basename(nome)); self.avisa('Chave lida. Ela fica só na memória deste programa, até fechar a janela.')
        except ValueError as e: self.avisa(str(e), True)
    def escolhe_sequencia(self):
        if self.arquivo: self.arquivo = None; self.d_seq = 'Sem sequência: a corrente é ajustada à mão.'; self.mostra(); return
        nome, t = self.abre_arquivo('Sequência de ensaio', 'Sequência (*.txt)|*.txt')
        if t is None: return
        try: self.poe_sequencia(nome, t)
        except ValueError as e: self.avisa(f'{os.path.basename(nome)}: {e}', True)
        self.mostra()
    def poe_sequencia(self, nome, t):
        p, passos = sequencia.le(t)
        for n, x in self.campos.items(): x.SetValue(virg(getattr(p, n)).replace(',0', '') if n in sequencia.SEGUNDOS else str(getattr(p, n)))
        for i, x in enumerate(self.inclui): x.SetValue(i + 1 in p.canais)
        self.arquivo, self.origem = (p, passos), (nome, t); nome = os.path.basename(nome); pico = max([x[2] for x in passos if x[0] == 'corrente'], default=0)
        d = f'{len(passos)} passo{"s"[:len(passos) - 1]}, até {ma(pico)} mA pedidos, {sum(x[1] for x in passos if x[0] == "espera"):g} s de espera'.replace('.', ',')
        self.d_seq = f'{d}: {nome if len(nome) < 25 else nome[:12] + "…" + nome[-11:]}'; self.avisa(f'Sequência {nome}: {d}.')      # os números primeiro: um nome comprido não os esconde
    def confere_sequencia(self):
        """Só roda o que está na tela. Se o arquivo mudou no disco, mostra os valores novos e não arma: a pessoa confere e confirma de novo."""
        caminho, antes = self.origem; nome = os.path.basename(caminho)
        try: t = self.le_arquivo(caminho)
        except (OSError, ValueError) as e: raise ValueError(f'Não armei: não consegui reler {nome}: {getattr(e, "strerror", None) or e}') from None
        if t == antes: return
        try: self.poe_sequencia(caminho, t)
        except ValueError as e: raise ValueError(f'Não armei: {nome} mudou e agora tem um erro. {e}') from None
        raise ValueError(f'Não armei: {nome} mudou depois de aberto. Os valores novos já estão na tela: confira, confirme de novo e clique outra vez.')
    def comanda(self): self.l.solta() if self.l.modo != lg.OLHANDO else self.l.comanda(); self.mostra()
    def testa(self): self.l.testa(); self.desmarca(); self.mostra()
    def desmarca(self):
        for x in (self.ok_vazias, self.ok_carga, self.ok_garra): x.SetValue(False)
    def programa(self):
        if self.arquivo: return self.arquivo[0]
        v = {}
        for n, x in self.campos.items():
            t = x.GetValue().strip().replace(',', '.')
            try: v[n] = float(t) if n in sequencia.SEGUNDOS else int(t)
            except ValueError: raise ValueError(f'Não entendi "{x.GetValue()}" em {n}.') from None
        return lg.Programa(canais=tuple(i + 1 for i, x in enumerate(self.inclui) if x.GetValue()), **v)
    def arma(self):
        self.desmarca()                                      # vale uma vez: cada Armar pede de novo
        try:
            if self.arquivo: self.confere_sequencia()
            p = self.programa()
            if p.problema(): raise ValueError(p.problema())
        except (ValueError, OverflowError) as e: self.avisa(str(e), True); self.mostra(); return
        if self.l.arma(p):
            self.avisa(f'Armar: {p.frequencia} Hz, fase de {p.fase} µs, {p.duracao} s, canais {", ".join(map(str, p.canais))}' + (', com a sequência.' if self.arquivo else '.'))
            if self.arquivo: self.seq = sequencia.Sequencia(self.l, self.arquivo[1])
        self.mostra()
    def inicia(self): self.l.inicia(); self.mostra()
    def reconhece(self): self.l.reconhece(); self.mostra()
    def corrente(self, canal, passo):
        self.encerra('a pessoa mexeu na corrente'); e = self.l.estado
        if not e: return
        v = e.canais[canal - 1].pedida
        novo = 0 if passo is None or v + passo < lg.MINIMA and passo < 0 else max(lg.MINIMA, v + passo)
        self.l.corrente(canal, novo)
        if novo > v: self.parar.SetFocus()                    # cada subida é um clique: Enter preso não sobe sozinho, e o próximo para tudo
    def avisa(self, t, grave=False): self.registro.AppendText(('\n' if self.registro.GetValue() else '') + time.strftime('%H:%M:%S  ') + t.strip()); grave and wx.Bell()

    # ---- o que se vê ----
    def poe(self, x, t, cor=None):
        if x.GetLabel() != t.replace('&', '&&') and x.GetLabel() != t: x.SetLabel(t); x.Refresh()
        if cor and x.GetForegroundColour() != wx.Colour(cor): x.SetForegroundColour(cor); x.Refresh()
    def liga(self, x, sim):
        if x.IsEnabled() == bool(sim): return
        if not sim and x.HasFocus(): self.parar.SetFocus()    # senão o Windows passa o foco ao botão seguinte, que pode ser o "+"
        if not sim and x in (self.ok_vazias, self.ok_carga, self.ok_garra): x.SetValue(False)
        x.Enable(bool(sim))
    def barra(self, t, cor):
        if self.parar.GetLabel() != t: self.parar.SetLabel(t)
        if self.parar.GetBackgroundColour() != wx.Colour(cor): self.parar.SetBackgroundColour(cor)
    def mostra(self):
        l, e, aberta = self.l, self.l.estado, self.porta is not None
        energia = self.energia
        if self.defeito: self.barra('DEFEITO: aperte o botão de parada da placa', ESCURO); self.poe(self.fase, 'DEFEITO NESTE PROGRAMA', VERMELHO); self.poe(self.sobre, 'Esta tela não vale mais. Aperte o botão de parada da placa, feche esta janela e abra de novo.'); [self.poe(x, '') for v, a, _ in self.canais for x in (v, a)]; self.poe(self.t_numeros, ''); self.poe(self.nota, ''); return
        if not aberta: self.barra('Sem cabo: a parada é pelo botão da placa', CINZA)
        elif l.parada_atrasada: self.barra('NÃO CONFIRMADA: aperte agora o botão de parada da placa', ESCURO)
        elif l.parada is not None or l.velho: self.barra('Parando...', ESCURO)
        elif l.sem_noticia: self.barra('PARAR TUDO  (sem notícia: use o botão da placa)', ESCURO)
        else: self.barra('PARAR TUDO  (Esc)', VERMELHO)
        self.poe(self.nota, '' if not energia or self.ativa else 'Há um arquivo sendo escolhido: para parar, use o botão da placa.' if self.dialogo else 'Esc não vale agora: esta janela não está na frente. Clique em PARAR TUDO ou use o botão da placa.')
        if not aberta: self.poe(self.fase, 'Porta fechada', CLARA); self.poe(self.sobre, 'Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.')
        elif e is None: self.poe(self.fase, 'SEM NOTÍCIA DA PLACA', VERMELHO); self.poe(self.sobre, 'Não dá para saber se há energia nas saídas. Confira a porta, o cabo e os 12 V.')
        elif l.outra_placa: self.poe(self.fase, 'OUTRA PLACA' + (', COM ENERGIA' if energia else ''), VERMELHO); self.poe(self.sobre, self.quebra(self.sobre, 'A chave escolhida não é a da placa que está neste cabo. ' + (textos.QUEM[min(l.quem, 2)] + '. PARAR TUDO vale para ela.' if energia else '')))
        else:
            self.poe(self.fase, 'LIGADA, corrente em zero' if e.fase == 5 and not any(c.pedida for c in e.canais) else textos.FASE[e.fase] if e.fase < 8 else f'Estado {e.fase}, que este programa não conhece', VERMELHO if e.fase == 7 else AMBAR if e.energizada else VERDE)
            self.poe(self.sobre, self.quebra(self.sobre, self.seq.texto() if self.seq else ' '.join(x for x in (textos.QUEM[min(l.quem, 2)] + '.', textos.motivo(e.motivo, e.canal) if not e.energizada else '', textos.o_que_fazer(e.motivo) if not e.energizada else '', f'Restam {e.resta_s // 60}:{e.resta_s % 60:02d}.' if e.em_sessao else '') if x)))
        self.poe(self.b_porta, 'Fechar a porta' if aberta else 'Abrir a porta'); self.liga(self.b_porta, l.modo != lg.COMANDO and (l.parada is None or l.parada_atrasada)); self.liga(self.escolha, not aberta)
        parado = not energia and not self.seq and not l.esperando and l.parada is None and not (aberta and l.quem == 1)      # abrir arquivo cobre a janela: só sem energia, e não com o celular podendo ligar
        for x, t in list(self.marcou.items()):
            if x.GetValue() and self.agora() - t > VALE_S: x.SetValue(False)
        self.liga(self.b_chave, parado and l.modo == lg.OLHANDO); self.liga(self.b_seq, parado)
        self.poe(self.b_seq, 'Tirar a sequência' if self.arquivo else 'Abrir sequência...'); self.poe(self.t_seq, self.quebra(self.t_seq, self.d_seq))
        self.poe(self.t_quem, 'Pedindo o comando...' if l.modo == lg.CHAMANDO else '' if l.modo == lg.COMANDO or not aberta else 'Só olhando.')
        self.poe(self.b_comanda, {lg.OLHANDO: 'Comandar por este PC', lg.CHAMANDO: 'Desistir', lg.COMANDO: 'Largar o comando'}[l.modo]); self.liga(self.b_comanda, aberta and l.tem_chave and not l.outra_placa and l.parada is None)
        self.poe(self.t_recusa, self.quebra(self.t_recusa, l.recusa if l.modo == lg.CHAMANDO else ''))
        for x in (*self.campos.values(), *self.inclui): self.liga(x, parado and not self.arquivo)
        pronta = l.pode(1) and not self.seq and not e.parada_apertada and not e.espera_s
        self.liga(self.ok_vazias, pronta); self.liga(self.b_testa, pronta and self.ok_vazias.GetValue()); arma = pronta and e.testada
        self.liga(self.ok_carga, arma); self.liga(self.ok_garra, arma); self.liga(self.b_arma, arma and self.ok_carga.GetValue() and self.ok_garra.GetValue()); self.poe(self.b_arma, 'Armar e rodar' if self.arquivo else 'Armar')
        self.liga(self.b_inicia, l.pode(4) and not self.seq); self.liga(self.b_reconhece, l.pode(7))
        d = ''
        if aberta and e and l.modo == lg.COMANDO:
            if e.fase == 2: d = 'Aperte e solte o botão de parada da placa.' if e.passo == 4 else f'Teste, passo {e.passo} de 9.'
            elif e.parada_apertada: d = 'O botão de parada está apertado.'
            elif e.fase == 1: d = f'Espere {e.espera_s} s.' if e.espera_s else '' if e.testada else 'Falta o teste de partida.'
        self.poe(self.t_dica, self.quebra(self.t_dica, d))
        for i, (v, a, bs) in enumerate(self.canais):
            k = e.canais[i] if e else None; s = bool(e and e.em_sessao)
            self.poe(v, ma(k.pedida) + ' mA' if s else '--'); self.poe(a, self.quebra(a, '' if not s else 'carga solta: zerado' if k.solto else 'no limite de tensão' if k.saturado else 'não dá para saber se a carga está ligada' if 100 <= k.pedida < 700 else 'em repouso' if k.pedida and not k.ligado else ''), AMBAR if s and (k.solto or k.saturado) else CLARA)
            pode = s and l.modo == lg.COMANDO and l.parada is None and not l.velho
            self.liga(bs[0], pode and i + 1 in l.canais); self.liga(bs[1], pode and k.pedida); self.liga(bs[2], pode and i + 1 in l.canais and not k.saturado and e.fase == 5 and k.pedida < lg.TETO and not l._pendentes)
        self.poe(self.t_numeros, '' if not e else f'Entrada {virg(e.entrada_mv / 1000)} V     PAR {virg(e.par_mv / 1000, 2)} V     SAI {virg(e.sai_mv / 1000, 2)} V\nPulsos pulados: {e.pulados}     Mensagens recusadas: {e.recusados}')
        cima = self.GetWindowStyleFlag() & wx.STAY_ON_TOP
        if bool(cima) != bool(energia): self.SetWindowStyleFlag(self.GetWindowStyleFlag() ^ wx.STAY_ON_TOP)
    def quebra(self, x, t):
        largura, linhas = max(120, x.GetSize().width), ['']
        for w in t.split():
            if linhas[-1] and x.GetTextExtent(linhas[-1] + ' ' + w).width > largura: linhas.append(w)
            else: linhas[-1] = (linhas[-1] + ' ' + w).strip()
        return '\n'.join(linhas)

def abre(*a):
    ctypes.windll.shcore.SetProcessDpiAwareness(1)
    app = wx.App(); j = Janela(*a); j.Show()
    sys.excepthook = lambda *x: j and j.quebrou(''.join(traceback.format_exception(*x)))      # erro dentro de um botão também cala o programa
    return app, j

if __name__ == '__main__': abre()[0].MainLoop()
