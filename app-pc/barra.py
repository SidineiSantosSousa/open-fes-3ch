"""Barra de corrente de um canal, de zero até o que a placa aceita. Arrastar a alça escolhe um ponto; quem leva a corrente até ele, aos poucos, é a ligação.

Só vale começando na alça, e o que conta é quanto o mouse anda: um clique na barra não muda nada. Não recebe o teclado nem a roda do mouse: para isso há os botões "−", "+" e "Zerar"."""
import wx

FUNDO, TRILHO, CHEIO, CLARO, TINTA, SUAVE, APAGADO, PEGO = '#FFFFFF', '#CBD2D8', '#1F5F8B', '#8FAFC5', '#1C2126', '#5B6570', '#AEB7BE', '#DCE7EE'

class Barra(wx.Control):
    """pega() -> pode; leva(centésimos de mA) -> ainda está na mão; larga(); desiste()."""
    def __init__(self, pai, teto, mostra, pega, leva, larga, desiste):
        super().__init__(pai, style=wx.BORDER_NONE | wx.FULL_REPAINT_ON_RESIZE)
        self.teto, self.texto, self._pega, self._leva, self._larga, self._desiste = teto, mostra, pega, leva, larga, desiste
        self.estado = (False, None, None, None)      # pode mexer, pedida, pedida agora, ponto. None: não se sabe, e a barra não mostra valor nenhum
        self.inicio, self.pegou, self.lugar = None, None, None       # onde o botão do mouse desceu; o ponto na hora em que a mão passou do tremor e a ligação aceitou; onde a barra estava na tela
        self.SetBackgroundStyle(wx.BG_STYLE_PAINT); self.SetFont(wx.Font(wx.FontInfo(9).FaceName('Segoe UI'))); self.forte = wx.Font(wx.FontInfo(9).Bold().FaceName('Segoe UI'))
        self.alca, self.alto = self.FromDIP(18), self.FromDIP(24); self.SetMinSize((self.FromDIP(200), self.alto + self.GetTextExtent('0').height + self.FromDIP(3)))
        for e, f in ((wx.EVT_PAINT, self.pinta), (wx.EVT_LEFT_DOWN, self.desce), (wx.EVT_LEFT_DCLICK, self.desce), (wx.EVT_MOTION, self.anda), (wx.EVT_LEFT_UP, self.sobe), (wx.EVT_MOUSE_CAPTURE_LOST, self.perdeu)): self.Bind(e, f)
    def AcceptsFocus(self): return False
    def AcceptsFocusFromKeyboard(self): return False
    def AcceptsFocusRecursively(self): return False

    def mostra(self, pode=False, pedida=None, agora=None, ponto=None):
        antes, self.estado = self.estado, (bool(pode), pedida, agora, ponto)
        if antes[0] != self.estado[0]: self.SetCursor(wx.Cursor(wx.CURSOR_HAND if pode else wx.CURSOR_ARROW))
        if antes != self.estado: self.Refresh()
    def x(self, corrente): return self.alca / 2 + (self.GetClientSize().width - self.alca) * min(1, corrente / self.teto)

    # ---- mouse ----
    def onde(self): r = self.GetScreenRect(); return r.x, r.width
    def desce(self, e):
        if self.estado[0] and self.IsEnabled() and abs(e.GetX() - self.x(self.estado[3])) <= self.alca and e.GetY() <= self.alto + self.FromDIP(4) and not self.HasCapture(): self.inicio, self.pegou, self.lugar = e.GetX(), None, self.onde(); self.CaptureMouse()
    def anda(self, e):
        if self.inicio is None: return
        if not e.LeftIsDown() or self.onde() != self.lugar: self.perdeu(e); return      # o botão subiu fora daqui, sem aviso; ou a janela mudou de lugar ou de tamanho, e o caminho da mão não vale mais
        dx = e.GetX() - self.inicio
        if self.pegou is None:
            if abs(dx) < self.FromDIP(3): return                      # a mão treme num clique
            if not self._pega(): self.fim(); return
            self.pegou = self.estado[3]
        if not self._leva(max(0, min(self.teto, round(self.pegou + dx * self.teto / (self.GetClientSize().width - self.alca))))): self.fim()
        self.Refresh()
    def sobe(self, e):
        pegou = self.pegou is not None; self.fim()
        if pegou: self._larga()
    def perdeu(self, e):
        pegou = self.pegou is not None; self.fim()
        if pegou: self._desiste()
    def fim(self):
        self.inicio, self.pegou = None, None
        if self.HasCapture(): self.ReleaseMouse()
        self.Refresh()

    # ---- desenho ----
    def pinta(self, _):
        dc = wx.AutoBufferedPaintDC(self); dc.SetBackground(wx.Brush(FUNDO)); dc.Clear(); g = wx.GraphicsContext.Create(dc); D = self.FromDIP
        pode, pedida, agora, ponto = self.estado; pode = pode and self.IsEnabled(); l = self.GetClientSize().width; meio, grosso, x = self.alto / 2, D(6), self.x(ponto or 0)
        def faixa(ate, cor): g.SetPen(wx.TRANSPARENT_PEN); g.SetBrush(wx.Brush(cor)); g.DrawRoundedRectangle(self.alca / 2 - grosso / 2, meio - grosso / 2, ate - self.alca / 2 + grosso, grosso, grosso / 2)
        faixa(self.x(self.teto), TRILHO)
        if pedida: faixa(self.x(pedida), CLARO)
        if agora: faixa(self.x(agora), CHEIO)
        y, a, w = self.alto + D(2), l / 2, 0
        if ponto is not None:
            tinta = TINTA if pode else APAGADO; g.SetPen(g.CreatePen(wx.GraphicsPenInfo(tinta).Width(D(1) * 1.4 if self.pegou is None else D(2)))); g.SetBrush(wx.Brush(FUNDO if self.pegou is None else PEGO)); g.DrawRoundedRectangle(x - self.alca / 2 + 1, 1, self.alca - 2, self.alto - 2, D(4))
            g.SetPen(wx.TRANSPARENT_PEN); g.SetBrush(wx.Brush(tinta))
            for k in (-1, 0, 1): g.DrawRectangle(x + k * D(4) - D(1) * .7, meio - D(5), D(1) * 1.4, D(10))
            g.SetFont(self.forte, TINTA if pode else SUAVE); t = self.texto(pedida, ponto); w = g.GetTextExtent(t)[0]; a = max(0, min(l - w, x - w / 2)); g.DrawText(t, a, y)
        # zero e o fim da escala; o número da ponta sai quando o da alça chega perto
        g.SetFont(self.GetFont(), SUAVE); f = f'{self.teto // 100} mA'; wf, folga = g.GetTextExtent(f)[0], D(6)
        if a >= g.GetTextExtent('0 mA')[0] + folga: g.DrawText('0 mA', 0, y)
        if a + w + folga <= l - wf: g.DrawText(f, l - wf, y)
