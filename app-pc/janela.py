"""Janela do PC para a placa T2, pela porta J5. SÓ PARA BANCADA, COM CARGA ARTIFICIAL. Nunca com uma pessoa ligada à placa.

Uso: o Python que vem com o KiCad já tem tudo:  pythonw.exe janela.py
Tudo corre na mesma linha de execução: se esta janela travar, os sinais de vida param e a placa desarma sozinha em até 1,5 s."""
import ctypes, math, os, sys, time, traceback
import wx
import barra, escolha, ligacao as lg, porta, programas, sequencia, textos

FUNDO, PAPEL, TINTA, CLARA, VERMELHO, ESCURO, AMBAR, VERDE, CINZA = '#EEF0F2', '#FFFFFF', '#1C2126', '#5B6570', '#C4231C', '#7A1510', '#B45F06', '#2E6B3A', '#69737D'
virg = lambda x, n=1: f'{x:.{n}f}'.replace('.', ',')
ma = lambda k: virg(k / 100, 1 if k % 10 == 0 else 2)
VALE_S = 60                              # quanto dura uma confirmação marcada e não usada
u32 = ctypes.windll.user32; u32.GetForegroundWindow.restype = u32.GetLastActivePopup.restype = ctypes.c_void_p
u32.GetLastActivePopup.argtypes = [ctypes.c_void_p]; u32.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]; u32.GetAsyncKeyState.restype = u32.GetKeyState.restype = ctypes.c_short

class Janela(wx.Frame):
    def __init__(self, fonte=porta, titulo='Placa T2: bancada pelo PC', agora=time.monotonic):
        super().__init__(None, title=titulo, style=wx.DEFAULT_FRAME_STYLE & ~wx.MINIMIZE_BOX)       # sem minimizar: o botão de parar fica à vista
        self.fonte, self.porta, self.seq, self.arquivo, self.origem, self.fechando, self.ativa = fonte, None, None, None, None, False, True
        self.defeito, self.dialogo, self.esc, self.marcou, self.agora = False, None, False, {}, agora      # dialogo: a janela de escolha aberta por cima desta
        self.estudo, self.firme = None, ''                   # (código, nome, valores que vieram do estudo, movimentos, extremos) e o ligado firme que esta tela preencheu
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
        self.parar.SetForegroundColour('white'); self.parar.Bind(wx.EVT_BUTTON, lambda e: self.para()); self.parar.Bind(wx.EVT_KEY_DOWN, self.tecla)      # com a barra na mão o Esc não passa pelo CHAR_HOOK, e quem tem o foco é este botão
        fora.Add(self.parar, 0, wx.EXPAND)
        self.nota = self.texto(p, '', cor=VERMELHO, negrito=True); fora.Add(self.nota, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 14)
        self.fase = self.texto(p, '', tam=20, negrito=True); fora.Add(self.fase, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 14)
        self.sobre = self.texto(p, '', cor=CLARA, linhas=2); fora.Add(self.sobre, 0, wx.EXPAND | wx.LEFT | wx.RIGHT, 14)
        meio = self.meio = wx.ScrolledWindow(p, style=wx.VSCROLL); meio.SetBackgroundColour(FUNDO); meio.SetScrollRate(0, D(16)); meio.Bind(wx.EVT_CHILD_FOCUS, self.segue_o_teclado); lado = wx.BoxSizer(wx.HORIZONTAL); esq, dir_ = wx.BoxSizer(wx.VERTICAL), wx.BoxSizer(wx.VERTICAL)
        self.caixa_ligacao(meio, esq); self.caixa_ensaio(meio, esq); self.caixa_passos(meio, dir_); self.caixa_canais(meio, dir_)
        lado.Add(esq, 7, wx.EXPAND | wx.RIGHT, 14); lado.Add(dir_, 10, wx.EXPAND); meio.SetSizer(lado); fora.Add(meio, 0, wx.EXPAND | wx.ALL, 14)
        self.registro = wx.TextCtrl(p, style=wx.TE_MULTILINE | wx.TE_READONLY | wx.BORDER_NONE, size=(-1, D(84))); self.registro.SetBackgroundColour(PAPEL)
        fora.Add(self.registro, 1, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 14)
        p.SetSizer(fora); tudo = wx.BoxSizer(); tudo.Add(p, 1, wx.EXPAND); self.SetSizer(tudo)
        self.alto = lado.CalcMin().height; meio.SetMinSize((-1, self.alto)); self.resto = fora.CalcMin().height - self.alto; p.Bind(wx.EVT_SIZE, self.cabe)      # resto: o que não rola, com o registro no menor tamanho
        self.SetClientSize((D(980) + wx.SystemSettings.GetMetric(wx.SYS_VSCROLL_X, self), self.alto + self.resto)); l, a = self.GetSize(); tela = wx.Display(max(0, wx.Display.GetFromWindow(self))).GetClientArea()
        self.SetMinSize((min(l, tela.width), min(a, D(520)))); self.SetSize((min(l, tela.width), min(a, tela.height))); self.CentreOnScreen()
    def cabe(self, e):
        """Numa tela baixa quem encolhe é o meio, que rola: parar, o estado e o registro ficam sempre à vista. Numa alta, a sobra é do registro."""
        self.meio.SetMinSize((-1, min(self.alto, max(self.FromDIP(120), self.p.GetClientSize().height - self.resto)))); e.Skip()
    def segue_o_teclado(self, e):
        """O meio rola até mostrar inteiro o controle que recebeu o teclado. Com o mouse apertado não: a tela andaria embaixo do clique."""
        e.Skip()
        if u32.GetKeyState(1) < 0: return                     # o botão como estava na hora desta mensagem: num toque rápido do touchpad ele já subiu
        m, x, folga = self.meio, e.GetWindow(), self.FromDIP(16); alto = m.ScreenToClient(x.GetScreenPosition()).y - folga; baixo = alto + x.GetSize().height + 2 * folga - m.GetClientSize().height; anda = alto if alto < 0 else max(0, baixo)
        if anda: m.Scroll(-1, max(0, m.GetViewStart()[1] + (math.floor if anda < 0 else math.ceil)(anda / m.GetScrollPixelsPerUnit()[1])))
    def texto(self, pai, t, tam=10, cor=TINTA, negrito=False, linhas=1, estilo=0):
        x = wx.StaticText(pai, label=t, style=wx.ST_NO_AUTORESIZE | estilo); f = wx.FontInfo(tam).FaceName('Segoe UI'); x.SetFont(wx.Font(f.Bold() if negrito else f)); x.SetForegroundColour(cor)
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
        self.escolha = wx.Choice(c); self.escolha.Bind(wx.EVT_LEFT_DOWN, lambda e: (self.lista_portas(), e.Skip())); self.escolha.Bind(wx.EVT_MOUSEWHEEL, lambda e: self.meio.GetEventHandler().ProcessEvent(e))      # senão a roda trocaria a porta. O meio soma os pedaços de giro de um touchpad
        self.b_porta = self.botao(c, 'Abrir a porta', self.abre_ou_fecha); self.linha(s, self.escolha, self.b_porta)
        self.t_chave = self.texto(c, 'Sem chave: dá para olhar e parar.', cor=CLARA); self.b_chave = self.botao(c, 'Escolher a chave...', self.escolhe_chave); self.linha(s, self.t_chave, self.b_chave)
        self.t_quem = self.texto(c, ''); self.b_comanda = self.botao(c, 'Comandar por este PC', self.comanda); self.linha(s, self.t_quem, self.b_comanda)
        self.t_recusa = self.texto(c, '', cor=AMBAR, linhas=3); s.Add(self.t_recusa, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
    def caixa_ensaio(self, p, onde):
        c, s = self.caixa(p, onde, 'Ensaio', 1); g = wx.FlexGridSizer(cols=4, hgap=8, vgap=6); self.campos = {}
        self.t_ensaio = self.texto(c, '', cor=CLARA, linhas=2, estilo=wx.ST_ELLIPSIZE_END); self.b_prog = self.botao(c, 'Escolher programa...', self.escolhe_programa); self.linha(s, self.t_ensaio, self.b_prog)
        for nome, rotulo in programas.CAMPOS.items():
            x = self.campos[nome] = wx.TextCtrl(c, value=str(getattr(lg.Programa, nome)), size=(self.FromDIP(62), -1)); g.Add(wx.StaticText(c, label=rotulo), 0, wx.ALIGN_CENTER_VERTICAL); g.Add(x)
        s.Add(g, 0, wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        s.Add(self.texto(c, 'Canais do ensaio e quando cada um começa (s)', cor=CLARA), 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        self.inclui = [wx.CheckBox(c, label=f'Canal {i}') for i in (1, 2, 3)]; self.inclui[0].SetValue(True); self.inicio = [wx.TextCtrl(c, value='0', size=(self.FromDIP(38), -1)) for _ in self.inclui]
        self.linha(s, *(x for par in zip(self.inclui, self.inicio) for x in par), estica=-1)
        self.toque = wx.CheckBox(c, label='Por toque: cada contração espera um clique'); self.linha(s, self.toque, estica=-1)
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
        c, s = self.caixa(p, onde, 'Corrente pedida', 1); self.canais, self.barras = [], []; s.Add(self.texto(c, 'Arraste a alça para escolher a corrente. Clicar na barra não muda nada.\nA placa não mede a corrente: quem mede é o osciloscópio, na carga.', cor=CLARA, linhas=2), 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        for i in (1, 2, 3):
            v, a = self.texto(c, '', 13, negrito=True), self.texto(c, '', 9, cor=CLARA); v.SetMinSize((self.FromDIP(84), -1)); bs = [self.botao(c, t, lambda i=i, k=k: self.corrente(i, k)) for t, k in (('Zerar', None), ('−', -lg.PASSO), ('+', lg.PASSO))]
            for b in bs: b.SetMinSize(self.FromDIP(wx.Size(52, 32)))
            b = barra.Barra(c, lg.TETO, lambda pedida, ponto: ('até ' if ponto > pedida else '') + ma(ponto) + ' mA', lambda i=i: self.pega(i), lambda x, i=i: self.l.leva(i, x), lambda i=i: self.l.larga(i), lambda i=i: self.l.desiste(i))
            meio = wx.BoxSizer(wx.VERTICAL); meio.Add(b, 0, wx.EXPAND); meio.Add(a, 0, wx.EXPAND); self.linha(s, self.texto(c, f'Canal {i}'), v, meio, *bs, estica=2); self.canais.append((v, a, bs)); self.barras.append(b)
        self.b_toque = [self.botao(c, f'Canal {i + 1}', lambda i=i: self.contrai(*self.movimentos[i][1])) for i in range(3)]; self.b_todos = self.botao(c, 'Todos', lambda: self.contrai(*self.l.canais)); self.b_solta = self.botao(c, 'Soltar', self.solta_contracao)
        for b in self.b_toque: b.SetMinSize(self.FromDIP(wx.Size(100, 32)))
        for b in (self.b_todos, self.b_solta): b.SetMinSize(self.FromDIP(wx.Size(60, 32)))
        s.Add(self.texto(c, 'Por toque: cada botão contrai uma vez', cor=CLARA), 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10); self.linha(s, *self.b_toque, self.b_todos, self.b_solta, estica=-1)
        for x in s.GetChildren()[-1].GetSizer().GetChildren(): x.SetFlag(x.GetFlag() | wx.RESERVE_SPACE_EVEN_IF_HIDDEN)      # botão que some não tira os outros do lugar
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
        self.parar.SetFocus(); [b.fim() for b in self.barras]
        for x in (self.b_porta, self.b_chave, self.b_comanda, self.b_seq, self.b_prog, self.b_testa, self.b_arma, self.b_inicia, self.b_reconhece, self.escolha, self.ok_vazias, self.ok_carga, self.ok_garra, *(b for c in self.canais for b in c[2]), *self.barras, *self.b_toque, self.b_todos, self.b_solta): x.Enable(False)
        self.registro.AppendText('\nDEFEITO NESTE PROGRAMA. Aperte o botão de parada da placa, feche esta janela e abra de novo.\n' + texto); Janela.mostra(self); wx.Bell()
    def some(self): [b.fim() for b in self.barras]; self.fechando = False; self.relogio.Stop(); self.porta and self.porta.fecha(); self.porta = None; self.Destroy()
    def olha_esc(self):
        """Esc também com o menu do sistema aberto, a janela em movimento ou o mouse preso: nesses casos a tecla não chega a tecla()."""
        baixa = u32.GetForegroundWindow() == self.GetHandle() and u32.GetAsyncKeyState(0x1B) < 0
        if baixa and not self.esc: self.para()
        self.esc = baixa
    def fecha_dialogo(self):
        """Apareceu energia com uma escolha aberta: a janela dela cobre o PARAR TUDO."""
        if isinstance(self.dialogo, escolha.Escolha):
            if self.dialogo.IsModal(): self.dialogo.EndModal(wx.ID_CANCEL)
            return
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
    def foco(self, e):
        """Só com esta janela na frente o Esc vale: atrás de outra, a barra sai da mão e nada que ela escolheu continua subindo. Uma sequência continua: quem mede olha o osciloscópio, que pode estar noutra janela, e com energia esta fica por cima."""
        self.ativa = e.GetActive(); e.Skip()
        if self.ativa or self.defeito: return
        subia = self.l.estado is not None and any(self.l.ponto(c) > self.l.estado.canais[c - 1].pedida for c in (1, 2, 3)); [b.perdeu(e) for b in self.barras if b.inicio is not None]; esperava = self.l.sai()
        if subia: self.avisa('A corrente parou de subir: esta janela saiu da frente.')
        if esperava: self.avisa('A contração não saiu: esta janela saiu da frente.')
    def fecha(self, e):
        manda = self.porta and (self.l.modo == lg.COMANDO or self.l.parada is not None)      # parada sem confirmação: talvez o celular esteja com pulsos
        self.encerra('a janela foi fechada')                 # só depois da conta: o PARAR dela pode ser o que descobre que o cabo caiu
        if manda or self.defeito: self.para()
        if manda and e.CanVeto() and not self.defeito and not self.l.parada_atrasada: self.fechando = True; e.Veto(); return      # espera a confirmação; sem ela, não fecha
        self.some()
    def pergunta(self, d):
        """Abre uma janela de escolha por cima desta. Verdadeiro se a pessoa escolheu e a placa continua sem energia."""
        self.dialogo = d
        try: escolheu = d.ShowModal() == wx.ID_OK
        finally:
            self.dialogo = None
            if not self.energia: self.esc = True              # o Esc que fechou a escolha ainda está embaixo: só vale de novo depois de solto
        return escolheu and not self.energia
    def abre_arquivo(self, titulo, tipo):
        with wx.FileDialog(self, titulo, wildcard=tipo, style=wx.FD_OPEN | wx.FD_FILE_MUST_EXIST) as d:
            if not self.pergunta(d): return None, None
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
    def escolhe_programa(self):
        try: d = escolha.Escolha(self, programas.Biblioteca(), self.estudo and self.estudo[0])
        except Exception as e: self.avisa(f'Não consegui ler os programas. Eles ficam em {programas.PASTA}. {e}', True); return      # sem eles o resto funciona
        with d:
            if not d.erro and self.pergunta(d) and not d.erro: self.poe_programa(d.programa, d.etapa, d.fase)
            if d.erro: self.avisa(f'A lista de programas deu erro e fechou. Eles ficam em {programas.PASTA}. {d.erro}', True)
        self.mostra()
    def poe_programa(self, p, etapa, fase):
        v, canais, toque = programas.ensaio(p, etapa, fase); ex = programas.extremos(p, etapa); a, b = ex.get('inteira', (0, 0)); sozinho = 0 < a == b; r = None if None in (v['subida'], v['descida']) else v['subida'] + v['descida']; falta = [programas.CAMPOS[n] for n in v if v[n] is None and not (n == 'ligado' and sozinho)]; nome = programas.nome(p, etapa)
        for n, x in self.campos.items(): x.SetValue('' if v[n] is None else programas.virg(v[n]))
        for i, x in enumerate(self.inclui, 1): x.SetValue(i in canais); self.inicio[i - 1].SetValue(programas.virg(canais.get(i, 0)))
        self.toque.SetValue(toque); self.estudo, self.firme = (p['codigo'], nome, self.valores(), programas.movimentos(p), ex), ''
        self.avisa(f'Programa: {nome}. No estudo: {programas.pulsos(p, etapa)}' + (f' Falta digitar: {programas.lista(falta)}.' if falta else '') + (f' O ligado firme sai sozinho: é o que as rampas deixam dos {programas.virg(a)} s.' if sozinho else ' O ligado firme é sem as rampas' + (f': de {programas.virg(a - r)} a {programas.virg(b - r)} s.' if r is not None else '.') if a else '') + f' O intervalo de {programas.INTERVALO} µs é o menor da placa; o estudo não o informa. Pelo PC o ensaio vai até {lg.Programa.DURACAO_MAX} s. A corrente começa em zero.')
    def valores(self):
        """O que está escrito no ensaio, menos a duração, que no PC é sempre curta, e o intervalo, que nenhum estudo informa. "35" e "35,0" são o mesmo valor."""
        def le(x):
            t = x.GetValue().strip().replace(',', '.')
            try: return float(t)
            except ValueError: return t
        return {**{n: le(x) for n, x in self.campos.items() if n not in ('duracao', 'intervalo')}, 'toque': self.toque.GetValue(), **{i: le(self.inicio[i - 1]) if x.GetValue() else None for i, x in enumerate(self.inclui, 1)}}
    @property
    def movimentos(self):
        """Por toque: o que cada botão contrai. São os movimentos do programa escolhido, enquanto os canais forem os dele, ou um canal por botão."""
        m = self.estudo[3] if self.estudo and not self.arquivo else []; canais = [i for i, x in enumerate(self.inclui, 1) if x.GetValue()]
        return m if m and sorted(c for _, cs in m for c in cs) == canais else [(f'Canal {i}', (i,)) for i in (1, 2, 3)]
    @property
    def do_estudo(self):
        """Só enquanto nenhum valor do estudo foi mudado, e o que ele dá em dois extremos ficou entre eles. Preencher o que ele não diz não conta."""
        if not self.estudo: return False
        def dentro(k): s = self.soma(*(('subida', 'ligado', 'descida') if k == 'inteira' else (k,))); a, b = self.estudo[4][k]; return s is None or a - .06 < s < b + .06
        agora = self.valores(); return all(v == '' or v == agora[n] for n, v in self.estudo[2].items()) and all(map(dentro, self.estudo[4]))
    def soma(self, *nomes):
        """Os segundos digitados nestes campos. None: falta algum."""
        try: return sum(float(self.campos[n].GetValue().replace(',', '.')) for n in nomes)
        except ValueError: return None
    def completa(self):
        """O estudo diz a contração inteira, mas não as rampas: digitadas elas, o ligado firme é o que sobra. O que a pessoa escreveu ali fica."""
        a, b = self.estudo[4].get('inteira', (0, 0)) if self.estudo and not self.arquivo else (0, 0); x = self.campos['ligado']
        if not a or a != b or x.HasFocus() or x.GetValue() not in ('', self.firme): return
        r = self.soma('subida', 'descida'); self.firme = programas.virg(round(a - r, 1)) if r is not None and 0 <= r < a else ''; x.GetValue() == self.firme or x.SetValue(self.firme)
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
        for i, x in enumerate(self.inclui): x.SetValue(i + 1 in p.canais); self.inicio[i].SetValue(f'{p.inicio[i]:g}'.replace('.', ','))
        self.toque.SetValue(p.toque); self.estudo, self.firme = None, ''      # os campos agora são os do arquivo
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
        def numero(x, onde, tipo):
            if not x.GetValue().strip(): raise ValueError(f'Falta digitar {onde}.')
            try: return tipo(x.GetValue().strip().replace(',', '.'))
            except ValueError: raise ValueError(f'Não entendi "{x.GetValue()}" em {onde}.') from None
        def inteiro(t):                                      # "40,0" também é 40
            if not float(t).is_integer(): raise ValueError
            return int(float(t))
        v = {n: numero(x, programas.CAMPOS[n], float if n in sequencia.SEGUNDOS else inteiro) for n, x in self.campos.items()}; canais = tuple(i + 1 for i, x in enumerate(self.inclui) if x.GetValue())
        return lg.Programa(canais=canais, toque=self.toque.GetValue(), inicio=tuple(numero(x, f'começo do canal {i}', float) if i in canais else 0 for i, x in enumerate(self.inicio, 1)), **v)
    def arma(self):
        self.desmarca()                                      # vale uma vez: cada Armar pede de novo
        try:
            if self.arquivo: self.confere_sequencia()
            p = self.programa()
            if p.problema(): raise ValueError(p.problema())
        except (ValueError, OverflowError) as e: self.avisa(str(e), True); self.mostra(); return
        if self.l.arma(p):
            self.avisa(f'Armar: {p.frequencia} Hz, fase de {p.fase} µs, {p.duracao} s, canais {", ".join(map(str, p.canais))}' + (', por toque' if p.toque else '') + (', com a sequência.' if self.arquivo else '.'))
            if self.arquivo: self.seq = sequencia.Sequencia(self.l, self.arquivo[1])
        self.mostra()
    def inicia(self): self.l.inicia(); self.mostra()
    def reconhece(self): self.l.reconhece(); self.mostra()
    def corrente(self, canal, passo):
        self.encerra('a pessoa mexeu na corrente'); self.l.passo(canal, passo)
        if passo and passo > 0: self.parar.SetFocus()         # cada subida é um clique: Enter preso não sobe sozinho, e o próximo para tudo
    def pega(self, canal): self.encerra('a pessoa mexeu na corrente'); self.parar.SetFocus(); return self.l.pega(canal)      # arrastando, Enter e Espaço também param
    def contrai(self, *canais): self.encerra('a pessoa pediu uma contração'); self.l.toca(*canais); self.mostra()
    def solta_contracao(self): self.encerra('a pessoa mandou soltar'); self.l.toca(); self.mostra()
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
        if self.defeito: self.barra('DEFEITO: aperte o botão de parada da placa', ESCURO); self.poe(self.fase, 'DEFEITO NESTE PROGRAMA', VERMELHO); self.poe(self.sobre, 'Esta tela não vale mais. Aperte o botão de parada da placa, feche esta janela e abra de novo.'); [self.poe(x, '') for v, a, _ in self.canais for x in (v, a)]; [b.mostra() for b in self.barras]; self.poe(self.t_numeros, ''); self.poe(self.nota, ''); return
        if not aberta: self.barra('Sem cabo: a parada é pelo botão da placa', CINZA)
        elif l.parada_atrasada: self.barra('NÃO CONFIRMADA: aperte agora o botão de parada da placa', ESCURO)
        elif l.parada is not None or l.velho: self.barra('Parando...', ESCURO)
        elif l.sem_noticia: self.barra('PARAR TUDO  (sem notícia: use o botão da placa)', ESCURO)
        else: self.barra('PARAR TUDO  (Esc)', VERMELHO)
        self.poe(self.nota, '' if not energia or self.ativa else 'Há uma escolha aberta por cima desta janela: para parar, use o botão da placa.' if self.dialogo else 'Esc não vale agora: esta janela não está na frente. ' + ('A sequência continua. ' if self.seq else '') + 'Clique em PARAR TUDO ou use o botão da placa.')
        if not aberta: self.poe(self.fase, 'Porta fechada', CLARA); self.poe(self.sobre, 'Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.')
        elif e is None: self.poe(self.fase, 'SEM NOTÍCIA DA PLACA', VERMELHO); self.poe(self.sobre, 'Não dá para saber se há energia nas saídas. Confira a porta, o cabo e os 12 V.')
        elif l.outra_placa: self.poe(self.fase, 'OUTRA PLACA' + (', COM ENERGIA' if energia else ''), VERMELHO); self.poe(self.sobre, self.quebra(self.sobre, 'A chave escolhida não é a da placa que está neste cabo. ' + (textos.QUEM[min(l.quem, 2)] + '. PARAR TUDO vale para ela.' if energia else '')))
        else:
            zero = not any(c.pedida for c in e.canais) or e.por_toque and any(c.ligado for c in e.canais) and not any(c.agora or c.pedida and (l.contraindo(i) or l.modo != lg.COMANDO and c.falta_s) for i, c in enumerate(e.canais, 1))      # por toque, a corrente guardada num canal em descanso não está saindo. Só olhando não dá para saber se ele descansa ou ainda vai começar
            self.poe(self.fase, 'LIGADA, corrente em zero' if e.fase == 5 and zero else ('LIGADA, vai contrair' if any(map(l.contraindo, (1, 2, 3))) else 'LIGADA, nenhum canal contraindo') if e.fase == 5 and e.por_toque and not any(c.ligado and (c.pedida or l.modo != lg.COMANDO) for c in e.canais) else textos.FASE[e.fase] if e.fase < 8 else f'Estado {e.fase}, que este programa não conhece', VERMELHO if e.fase == 7 else AMBAR if e.energizada else VERDE)
            self.poe(self.sobre, self.quebra(self.sobre, self.seq.texto() if self.seq else ' '.join(x for x in (textos.QUEM[min(l.quem, 2)] + '.', textos.motivo(e.motivo, e.canal) if not e.energizada else '', textos.o_que_fazer(e.motivo) if not e.energizada else '', f'Restam {e.resta_s // 60}:{e.resta_s % 60:02d}.' if e.em_sessao else '') if x)))
        self.poe(self.b_porta, 'Fechar a porta' if aberta else 'Abrir a porta'); self.liga(self.b_porta, l.modo != lg.COMANDO and (l.parada is None or l.parada_atrasada)); self.liga(self.escolha, not aberta)
        parado = not energia and not self.seq and not l.esperando and l.parada is None and not (aberta and l.quem == 1)      # abrir arquivo cobre a janela: só sem energia, e não com o celular podendo ligar
        for x, t in list(self.marcou.items()):
            if x.GetValue() and self.agora() - t > VALE_S: x.SetValue(False)
        self.liga(self.b_chave, parado and l.modo == lg.OLHANDO); self.liga(self.b_seq, parado); self.liga(self.b_prog, parado and not self.arquivo)
        self.completa(); self.poe(self.t_ensaio, self.quebra(self.t_ensaio, 'Os valores são os da sequência.' if self.arquivo else 'Digite os valores, ou copie os de um estudo.' if not self.estudo else self.estudo[1] if self.do_estudo else 'Os valores não são mais os do estudo escolhido.'))
        self.poe(self.b_seq, 'Tirar a sequência' if self.arquivo else 'Abrir sequência...'); self.poe(self.t_seq, self.quebra(self.t_seq, self.d_seq))
        self.poe(self.t_quem, 'Pedindo o comando...' if l.modo == lg.CHAMANDO else '' if l.modo == lg.COMANDO or not aberta else 'Só olhando.')
        self.poe(self.b_comanda, {lg.OLHANDO: 'Comandar por este PC', lg.CHAMANDO: 'Desistir', lg.COMANDO: 'Largar o comando'}[l.modo]); self.liga(self.b_comanda, aberta and l.tem_chave and not l.outra_placa and l.parada is None)
        self.poe(self.t_recusa, self.quebra(self.t_recusa, l.recusa if l.modo == lg.CHAMANDO else ''))
        for x in (*self.campos.values(), *self.inclui, *self.inicio, self.toque): self.liga(x, parado and not self.arquivo)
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
            self.poe(v, ma(k.pedida) + ' mA' if s else '--'); self.poe(a, self.quebra(a, '' if not s else 'carga solta: zerado' if k.solto else 'no limite: baixe e pegue a barra de novo' if k.saturado else 'para subir, solte e pegue a barra de novo' if l.presa(i + 1) else 'não dá para saber se há carga' if 100 <= k.pedida < 700 else 'vai contrair' if not k.ligado and l.contraindo(i + 1) else 'em repouso' if k.pedida and not k.ligado else ''), AMBAR if s and (k.solto or k.saturado or l.presa(i + 1)) else CLARA)
            pode = s and l.modo == lg.COMANDO and l.parada is None and not l.velho; ponto = l.ponto(i + 1); self.barras[i].mostra(*(pode and l.pode_arrastar(i + 1), k.pedida, k.agora, ponto) if s else ())
            self.liga(bs[0], pode and i + 1 in l.canais); self.liga(bs[1], pode and (k.pedida or ponto)); self.liga(bs[2], pode and i + 1 in l.canais and not k.saturado and e.fase == 5 and ponto < lg.TETO and not l.ocupada and (not e.por_toque or k.puxa))
        for i, b in enumerate(self.b_toque):
            nome, quais = (*self.movimentos, *(('', ()),) * 3)[i]; ks = [e.canais[c - 1] for c in quais] if e and e.em_sessao and e.por_toque else []; falta = max((k.falta_s for k in ks), default=0)
            b.IsShown() == bool(quais) or b.Show(bool(quais)); self.poe(b, 'Contraindo' if falta and any(k.ligado for k in ks) else 'Vai contrair' if falta and any(map(l.contraindo, quais)) else f'{nome}: {falta} s' if falta else nome); self.liga(b, bool(quais) and l.pronto(*quais))
        toque = bool(e and e.por_toque and e.fase == 5 and l.modo == lg.COMANDO and l.parada is None and not l.velho); self.liga(self.b_todos, len(l.canais) > 1 and self.movimentos[0][0] == 'Canal 1' and l.pronto(*l.canais)); self.liga(self.b_solta, toque and (l.toque_espera or any(map(l.contraindo, (1, 2, 3)))))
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
