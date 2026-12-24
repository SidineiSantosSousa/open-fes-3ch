"""Janela para escolher um programa tirado de estudo, com o desenho dos eletrodos.
Ela cobre o PARAR TUDO. Por isso só abre com a placa parada e se fecha sozinha se aparecer energia: quem cuida disso é janela.py."""
import wx
import programas

CORES = '#0A5C9E', '#A34A00', '#6A3D9A'          # canais 1, 2 e 3, como no aplicativo
TINTA, SUAVE, PELE, TRACO, VERMELHO, LARANJA = '#16323D', '#4C6570', '#EAF0F2', '#A9B8BE', '#C4231C', '#B45F06'
FACES = {'dorso': 'Costas do antebraço', 'palma': 'Lado da palma'}
TOPO, LARGO = 40, 232                             # mm do desenho: faixa do título e largura de cada vista

def caminho(gc, d, X, Y):
    p = gc.CreatePath()
    for c, v in programas.traco(d):
        q = [k for i in range(0, len(v), 2) for k in (X(v[i]), Y(v[i + 1]))]
        if c == 'M': p.MoveToPoint(*q)
        elif c == 'C':
            for i in range(0, len(q), 6): p.AddCurveToPoint(*q[i:i + 6])
        elif c == 'Q': p.AddQuadCurveToPoint(*q)
        else: p.CloseSubpath()
    return p

def desenha(gc, largura, altura, braco, e, esquerda=False):
    """As vistas que têm eletrodo, lado a lado. Borda tracejada: lugar aproximado."""
    faces = [f for f in FACES if any(p['face'] == f for p in e['pontos'])]; fim = braco['caixa'][3]; k = min(altura / (TOPO + fim), largura / (LARGO * len(faces)))
    firme = e['precisao'] in ('medida', 'marcos'); nenhuma = wx.TRANSPARENT_PEN; claro = wx.Brush(gc.GetWindow().GetBackgroundColour() if gc.GetWindow() else 'white')
    pena = lambda cor, l, estilo=wx.PENSTYLE_SOLID: gc.CreatePen(wx.GraphicsPenInfo(wx.Colour(cor), l * k, estilo).Cap(wx.CAP_ROUND if estilo == wx.PENSTYLE_SOLID else wx.CAP_BUTT))
    def escreve(t, x, y, mm, cor, forte=False, meio=False):
        f = wx.FontInfo(wx.Size(0, max(1, round(mm * k)))).FaceName('Segoe UI'); gc.SetFont(wx.Font(f.Bold() if forte else f), wx.Colour(cor)); l, a = gc.GetTextExtent(t); gc.DrawText(t, x - (l / 2 if meio else 0), y - a / 2)
    for i, face in enumerate(faces):
        lado = 1 if (face == 'dorso') != esquerda else -1; borda = (largura - LARGO * k * len(faces)) / 2 + LARGO * k * i; ox = borda + 92 * k
        X, Y = lambda x: ox + x * lado * k, lambda y: (TOPO + y) * k
        fora = caminho(gc, braco['contorno'], X, Y); gc.SetPen(nenhuma); gc.SetBrush(wx.Brush(PELE)); gc.FillPath(fora)
        gc.SetPen(pena(TRACO, 1.6))
        for d in braco[face]: gc.StrokePath(caminho(gc, d, X, Y))
        if e.get('linha') and face == 'dorso':
            (xa, ya), (xb, yb) = (braco['marcos'][m] for m in e['linha']); gc.SetPen(pena(TINTA, 2, wx.PENSTYLE_SHORT_DASH)); gc.StrokeLine(X(xa), Y(ya), X(xb), Y(yb)); gc.SetPen(nenhuma); gc.SetBrush(wx.Brush(TINTA))
            for t in (0, 1 / 3, 2 / 3, 1): gc.DrawEllipse(X(xa + (xb - xa) * t) - 3.6 * k, Y(ya + (yb - ya) * t) - 3.6 * k, 7.2 * k, 7.2 * k)
        pontos = [p for p in e['pontos'] if p['face'] == face]
        for p in pontos:
            cor = wx.Colour(CORES[p['canal'] - 1]); m = p.get('mm', 50); a, l = m * k, p.get('largo', m) * k; x, y = X(p['x']) - l / 2, Y(p['y']) - a / 2
            gc.SetPen(pena(cor, 3, wx.PENSTYLE_SOLID if firme else wx.PENSTYLE_SHORT_DASH)); gc.SetBrush(wx.Brush(cor if firme else wx.Colour(cor.Red(), cor.Green(), cor.Blue(), 199)))
            gc.DrawEllipse(x, y, l, a) if p.get('redondo') else gc.DrawRoundedRectangle(x, y, l, a, 6 * k)
        resto = gc.CreatePath(); resto.AddRectangle(borda, 0, LARGO * k, altura); resto.AddPath(fora); gc.SetPen(nenhuma); gc.SetBrush(claro); gc.FillPath(resto, wx.ODDEVEN_RULE)      # o que passa da borda do braço some
        gc.SetPen(pena(SUAVE, 2.4)); gc.StrokePath(fora)
        for p in pontos: escreve(str(p['canal']), X(p['x']), Y(p['y']), 34, '#FFFFFF', True, True)
        escreve(FACES[face], borda + 4 * k, 14 * k, 21, TINTA, True)
        for t, y in (('punho', 189), ('cotovelo', 457)): escreve(t, ox + 60 * k, Y(y), 18, SUAVE)

class Desenho(wx.Panel):
    def __init__(self, pai, braco, cuida):
        super().__init__(pai); self.braco, self.eletrodos, self.esquerda = braco, None, False
        self.SetBackgroundStyle(wx.BG_STYLE_PAINT); self.SetBackgroundColour('white'); self.Bind(wx.EVT_PAINT, cuida(self.pinta)); self.Bind(wx.EVT_SIZE, lambda e: self.Refresh())
    def poe(self, eletrodos, esquerda): self.eletrodos, self.esquerda = eletrodos, esquerda; self.Refresh()
    def pinta(self, _):
        dc = wx.AutoBufferedPaintDC(self); dc.SetBackground(wx.Brush(self.GetBackgroundColour())); dc.Clear(); l, a = self.GetClientSize()
        if self.eletrodos and l > 60 and a > 60: desenha(wx.GraphicsContext.Create(dc), l, a, self.braco, self.eletrodos, self.esquerda)

class Escolha(wx.Dialog):
    """Devolve wx.ID_OK com o que a pessoa escolheu em .programa, .etapa e .fase (None: ela digita no ensaio). Com algo em .erro, nada foi escolhido."""
    def __init__(self, pai, biblioteca, codigo=None):
        super().__init__(pai, title='Programas de estudos', style=wx.DEFAULT_DIALOG_STYLE | wx.RESIZE_BORDER); self.b, self.programa, self.erro = biblioteca, None, None
        self.cuida(lambda _: self.monta(pai, biblioteca, codigo))(None)
    def monta(self, pai, biblioteca, codigo):
        D, cuida = self.FromDIP, self.cuida
        self.SetFont(wx.Font(wx.FontInfo(10).FaceName('Segoe UI'))); self.SetBackgroundColour('white'); self.SetForegroundColour(TINTA); tudo = wx.BoxSizer(wx.VERTICAL)
        aviso = wx.StaticText(self, label='Registros de estudos, não recomendação. Aqui servem só para repetir a forma dos pulsos numa carga artificial. Nunca com uma pessoa ligada à placa.')
        aviso.SetForegroundColour(VERMELHO); aviso.SetFont(aviso.GetFont().Bold()); tudo.Add(aviso, 0, wx.EXPAND | wx.ALL, D(12)); meio = wx.BoxSizer(wx.HORIZONTAL)
        self.arvore = wx.TreeCtrl(self, size=(D(290), -1), style=wx.TR_HIDE_ROOT | wx.TR_NO_LINES | wx.TR_FULL_ROW_HIGHLIGHT | wx.TR_SINGLE | wx.BORDER_NONE); raiz = self.arvore.AddRoot(''); self.itens = {}
        for g in biblioteca.grupos:
            if not biblioteca.do_grupo(g['codigo']): continue
            pai_ = self.arvore.AppendItem(raiz, g['nome'], data=g); self.arvore.SetItemBold(pai_)
            for p in biblioteca.do_grupo(g['codigo']): self.itens[p['codigo']] = self.arvore.AppendItem(pai_, p['nome'], data=p)
        self.arvore.ExpandAll(); self.arvore.Bind(wx.EVT_TREE_ITEM_COLLAPSING, lambda e: e.Veto()); self.arvore.Bind(wx.EVT_TREE_SEL_CHANGED, cuida(lambda e: self.arvore and self.mostra(self.arvore.GetItemData(e.GetItem()))))      # ao se desfazer, a lista ainda avisa
        meio.Add(self.arvore, 0, wx.EXPAND)
        self.texto = wx.TextCtrl(self, size=(D(380), D(440)), style=wx.TE_MULTILINE | wx.TE_READONLY | wx.TE_RICH2 | wx.BORDER_NONE); self.texto.SetBackgroundColour('white'); meio.Add(self.texto, 5, wx.EXPAND | wx.LEFT, D(12))
        self.desenho = Desenho(self, biblioteca.braco, cuida); self.desenho.SetMinSize((D(340), D(420))); meio.Add(self.desenho, 6, wx.EXPAND | wx.LEFT, D(12)); tudo.Add(meio, 1, wx.EXPAND | wx.LEFT | wx.RIGHT, D(12))
        baixo = wx.BoxSizer(wx.HORIZONTAL); self.c_etapa, self.c_fase = wx.Choice(self, size=(D(180), -1)), wx.Choice(self, size=(D(290), -1)); self.t_fase = wx.StaticText(self, label=''); self.t_fase.SetForegroundColour(SUAVE)
        self.esquerda = wx.CheckBox(self, label='Desenhar a mão esquerda'); self.usar = wx.Button(self, wx.ID_OK, 'Usar no ensaio'); self.usar.SetDefault()
        self.c_etapa.Bind(wx.EVT_CHOICE, cuida(lambda e: self.escreve())); self.c_fase.Bind(wx.EVT_CHOICE, cuida(lambda e: self.acende())); self.esquerda.Bind(wx.EVT_CHECKBOX, cuida(lambda e: self.desenho.poe(self.programa and self.programa.get('eletrodos'), self.esquerda.GetValue())))
        tudo.Add(self.t_fase, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, D(12))
        for x in (self.c_etapa, self.c_fase): baixo.Add(x, 0, wx.ALIGN_CENTER_VERTICAL | wx.RIGHT, D(8))
        baixo.AddStretchSpacer(); baixo.Add(self.esquerda, 0, wx.ALIGN_CENTER_VERTICAL | wx.RIGHT, D(16)); baixo.Add(wx.Button(self, wx.ID_CANCEL, 'Cancelar'), 0, wx.RIGHT, D(8)); baixo.Add(self.usar); tudo.Add(baixo, 0, wx.EXPAND | wx.ALL, D(12))
        self.SetSizer(tudo); self.SetClientSize(D(wx.Size(1120, 640))); self.SetMinSize(D(wx.Size(980, 520))); l, a = self.GetSize(); tela = wx.Display(max(0, wx.Display.GetFromWindow(pai))).GetClientArea(); self.SetSize((min(l, tela.width), min(a, tela.height))); self.CentreOnParent()
        self.arvore.SelectItem(self.itens.get(codigo) or next(iter(self.itens.values()))); self.arvore.SetFocus()

    def cuida(self, f):
        """Um erro aqui fecha só a lista, com aviso. Solto, ele calaria a janela de trás, que é quem para a placa. Guarda só o texto: o erro inteiro segura o desenho pela metade, e o Windows derruba o programa quando ele se desfaz depois da lista."""
        def g(e):
            try: f(e)
            except Exception as x: self.erro = self.erro or f'{type(x).__name__}: {x}'; wx.CallAfter(lambda: self and self.IsModal() and self.EndModal(wx.ID_CANCEL))
        return g
    @property
    def etapa(self): return max(0, self.c_etapa.GetSelection())
    @property
    def fase(self): i, f = self.c_fase.GetSelection(), programas.fases(self.programa); return f[0] if len(f) == 1 else f[i - 1] if f and i > 0 else None
    def mostra(self, x):
        """Um programa ou, no título, o grupo dele."""
        p = self.programa = x if 'valores' in x else None; f = programas.fases(p) if p else []
        self.c_etapa.Set([e['nome'] for e in p.get('etapas', [])] if p else []); self.c_etapa.Show(self.c_etapa.GetCount() > 0); self.c_etapa.GetCount() and self.c_etapa.SetSelection(0)
        self.c_fase.Show(len(f) > 1); self.c_fase.Set([f'Como usar os {p["fase_us"]} µs do artigo?', *(f'{v} µs em cada fase' + (f' ({p["fase_us"]} no pulso inteiro)' if v != p['fase_us'] else '') for v in f)] if len(f) > 1 else []); len(f) > 1 and self.c_fase.SetSelection(0)
        self.desenho.poe(p and p.get('eletrodos'), self.esquerda.GetValue()); self.escreve(x); self.Layout()
    def escreve(self, x=None):
        p, t = self.programa, self.texto; t.Freeze(); t.Clear()
        def junta(s, forte=False, tam=10, cor=TINTA): f = wx.FontInfo(tam).FaceName('Segoe UI'); t.SetDefaultStyle(wx.TextAttr(wx.Colour(cor), wx.Colour('white'), wx.Font(f.Bold() if forte else f))); t.AppendText(s)
        def fato(nome, s): s and (junta(nome + ' ', True), junta(s + '\n\n'))
        if not p: junta(x['nome'] + '\n\n', True, 13); x.get('resumo') and junta(x['resumo'] + '\n\n'); junta('Escolha na lista um dos programas deste título.\n')
        else:
            e = p.get('eletrodos'); junta(p['nome'] + '\n\n', True, 13); junta(p['para'] + '\n\n'); fato('No estudo:', p['dose']); fato('Resultado:', p['resultado']); fato('Neste grupo:', self.b.grupo(p['grupo']).get('resumo')); fato('Pulsos:', programas.pulsos(p, self.etapa)); fato('Atenção:', p.get('observacao')); junta(p['onde'] + '.\n')
            if e:
                for c in sorted({q['canal'] for q in e['pontos']}): junta(f'\nEletrodos do canal {c}\n', True, cor=CORES[c - 1]); junta('\n'.join(q['lugar'] for q in e['pontos'] if q['canal'] == c) + '\n')
                junta(f'\n{self.b.precisao[e["precisao"]]} {e["texto"]}'.rstrip() + ' ' + (f'Tamanho no estudo: {e["tamanho"]}.' if e.get('tamanho') else 'O estudo não diz o tamanho.') + ' É uma região aproximada, não o ponto certo para cada pessoa.\n'); e.get('fonte') and junta(f'Lugar tirado de: {e["fonte"]}\n', cor=SUAVE)
            junta(f'\n{p["fonte"]}\n{p["link"]}\n', cor=SUAVE)
        junta('\n' + self.b.palavras, cor=SUAVE)
        t.SetInsertionPoint(0); t.ShowPosition(0); t.Thaw(); self.acende()
    def acende(self):
        """O botão só acende com a duração do pulso resolvida, e a frase de cima diz o que falta."""
        p = self.programa; f = programas.fases(p) if p else []; falta = len(f) > 1 and self.fase is None; de = p.get('fase_us', 0) if p else 0
        self.t_fase.SetLabel('' if not p else f'Falta escolher como usar os {de} µs do artigo. {f[0]} µs em cada fase dá metade da carga de {f[1]}.' if falta else '' if len(f) > 1 else 'A fase é digitada no ensaio.' if not f else f'Fase de {f[0]} µs.' if 'por_fase' in p
                             else f'Fase de {de} µs, a leitura de maior carga: a placa não faz a outra, {de // 2} µs.' if f[0] == de else f'Fase de {f[0]} µs, a leitura de menor carga: a placa não faz a outra, {de} µs.')
        self.t_fase.SetForegroundColour(LARANJA if falta else SUAVE); self.t_fase.Refresh(); self.usar.Enable(bool(p) and not falta)
