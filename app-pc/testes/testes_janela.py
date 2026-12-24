"""Aperta os botões e as teclas da janela, numa área de trabalho à parte do Windows (nada aparece na tela), com o programa real da placa do outro lado. O tempo é o da placa de mentira, então corre depressa.
Uso: python testes_janela.py [--fotos pasta] [Janela.test_nome ...]"""
import ctypes, os, sys, tempfile, time, traceback, unittest
from ctypes import wintypes as w

u = ctypes.WinDLL('user32', use_last_error=True)
u.CreateDesktopW.restype = w.HANDLE; u.CreateDesktopW.argtypes = [w.LPCWSTR, ctypes.c_void_p, ctypes.c_void_p, w.DWORD, w.DWORD, ctypes.c_void_p]; u.SetThreadDesktop.argtypes = [w.HANDLE]
u.PostMessageW.argtypes = u.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
AREA = u.CreateDesktopW(f'testesFES{os.getpid()}', None, None, 0, 0x10000000, None)
if not AREA or not u.SetThreadDesktop(AREA): raise SystemExit('O Windows não deu uma área de trabalho para os testes.')
from viva import Viva
import wx
import escolha, janela, ligacao as lg, programas, quadro as q, textos

ctypes.windll.shcore.SetProcessDpiAwareness(1)
APP = wx.App(); FOTOS = None

class Cabo:
    def __init__(self): self.v = Viva(); self.cai = self.corta = self.nega = False; self.saiu = []; self.relogio = None; self.lista = ['COM3', 'COM7']; self.abertas = []; self.ida = self.volta = 0; self._indo, self._vindo = [], []      # atraso em cada sentido, em ms
    def portas(self): return self.lista
    def Porta(self, nome): self.abertas.append(nome); return self
    def le(self):
        if self.cai: raise OSError('A porta COM7 parou de responder.')
        n = 20
        if self.relogio is not None: n = min(900, int((time.monotonic() - self.relogio) * 1000)); self.relogio += n / 1000
        b = self.v.anda(n) if n > 0 else b''
        if b: self._vindo.append((self.v.ms + self.volta, b)); b = b''
        while self._vindo and self._vindo[0][0] <= self.v.ms: b += self._vindo.pop(0)[1]
        self._entrega(); return b'' if self.corta else b
    def _entrega(self):
        while self._indo and self._indo[0][0] <= self.v.ms: self.v.pc(self._indo.pop(0)[1])
    def escreve(self, b):
        if self.nega: raise OSError('A porta não aceitou os dados.')
        self.saiu += [x.tipo for x in q.Leitor().recebe(b)]
        if not self.corta: self._indo.append((self.v.ms + self.ida, b)); self._entrega()
    def fecha(self): pass

def foto(j, nome):
    """Guarda o que a janela desenha, mesmo fora da tela."""
    if not FOTOS: return
    for _ in range(12): wx.MilliSleep(40); wx.Yield()                # os botões do Windows mudam de cor aos poucos
    l, a = j.GetSize(); b = wx.Bitmap(l, a); d = wx.MemoryDC(b)
    for _ in (1, 2): ctypes.windll.user32.PrintWindow(w.HWND(j.GetHandle()), w.HDC(int(d.GetHandle())), 2)      # a primeira às vezes pega um texto ainda por desenhar
    d.SelectObject(wx.NullBitmap); b.SaveFile(os.path.join(FOTOS, nome + '.png'), wx.BITMAP_TYPE_PNG)

class Janela(unittest.TestCase):
    def setUp(self):
        self.erros = []; sys.excepthook = lambda *x: self.erros.append(''.join(traceback.format_exception(*x))); self.addCleanup(lambda: self.assertEqual(self.erros, [], 'erro dentro de um evento: no programa de verdade vira DEFEITO'))
        self.addCleanup(wx.SafeYield)                        # as janelas só somem de fato aqui
        self.c = Cabo(); self.v = self.c.v; self.j = janela.Janela(self.c, agora=lambda: self.v.ms / 1000); self.j.relogio.Stop(); self.j.Show()
        self.addCleanup(self.v.fecha); self.addCleanup(lambda: self.j and self.j.Destroy()); p = tempfile.TemporaryDirectory(); self.addCleanup(p.cleanup); self.pasta = p.name
    def abre(self): self.j.escolha.SetStringSelection('COM7'); self.clica(self.j.b_porta); self.assertTrue(self.j.porta)
    def escolhe(self, texto, nome='ensaio.txt'):
        """Grava um arquivo de verdade e faz a escolha de arquivo devolver ele."""
        c = os.path.join(self.pasta, nome)
        with open(c, 'w', encoding='utf-8') as f: f.write(texto)
        self.j.abre_arquivo = lambda *a: (c, self.j.le_arquivo(c)); return c
    def confirma(self): j = self.j; self.assertTrue(self.anda(15, lambda: j.ok_carga.IsEnabled())); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_carga); self.marca(j.ok_garra)
    def anda(self, s, ate=None):
        for _ in range(round(s / 0.02)):
            self.j.tique(None)
            if ate and ate(): return True
        return ate is None
    def clica(self, b): self.assertTrue(b.IsEnabled(), b.GetLabel()); e = wx.CommandEvent(wx.wxEVT_BUTTON, b.GetId()); e.SetEventObject(b); b.ProcessEvent(e); wx.SafeYield(self.j)
    def marca(self, x): self.assertTrue(x.IsEnabled(), x.GetLabel()); x.SetValue(True); self.j.mostra()
    def comanda(self):
        j = self.j; self.abre(); self.anda(0.6); self.assertFalse(j.b_comanda.IsEnabled(), 'sem chave não comanda'); j.l.usa_chave(self.v.chave()); self.anda(0.1)
        self.clica(j.b_comanda); self.anda(1.5); self.assertIn('PAREAR', j.t_recusa.GetLabel()); foto(j, '1-pareando'); self.v.diz('parear 1'); self.anda(3.2); self.v.diz('parear 0'); self.assertTrue(self.anda(3, lambda: j.l.modo == lg.COMANDO))
    def faz_teste(self):
        j = self.j; self.v.diz('ohms 1 0', 'ohms 2 0', 'ohms 3 0'); self.assertTrue(self.anda(12, lambda: j.ok_vazias.IsEnabled())); self.assertFalse(j.b_testa.IsEnabled() or j.b_arma.IsEnabled()); self.marca(j.ok_vazias); self.clica(j.b_testa)
        self.assertTrue(self.anda(20, lambda: j.l.estado and j.l.estado.passo == 4)); self.anda(0.7); self.assertIn('Aperte e solte', j.t_dica.GetLabel()); self.v.diz('parada 1'); self.anda(0.5); self.v.diz('parada 0'); self.assertTrue(self.anda(60, lambda: j.ok_carga.IsEnabled()))
        self.v.diz('ohms 1 470', 'ohms 2 470', 'ohms 3 470')
    def pulsa(self):
        self.comanda(); self.faz_teste(); self.arma_e_inicia(); j = self.j
        mais = j.canais[0][2][2]
        for _ in range(9): self.assertTrue(self.anda(2, mais.IsEnabled)); self.clica(mais)
        self.anda(1); self.assertEqual(j.canais[0][0].GetLabel(), '5,0 mA'); self.assertIn('não dá para saber', j.canais[0][1].GetLabel().replace('\n', ' '))
    def arma_e_inicia(self):
        j = self.j; self.assertTrue(self.anda(15, lambda: j.ok_carga.IsEnabled())); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_carga); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_garra); self.clica(j.b_arma); self.assertTrue(self.anda(3, lambda: j.b_inicia.IsEnabled())); self.assertTrue(j.GetWindowStyleFlag() & wx.STAY_ON_TOP); self.clica(j.b_inicia); self.assertTrue(self.anda(2, lambda: j.l.estado and j.l.estado.fase == 5))
    def laco(self, s, ate=None):
        """O laço de verdade do Windows, em tempo real: as teclas chegam como chegariam da mão da pessoa."""
        self.c.relogio = time.monotonic(); self.j.relogio.Start(20); fim = time.monotonic() + s; l = wx.GUIEventLoop(); dono = wx.EventLoopActivator(l)
        try:
            while time.monotonic() < fim:
                while l.Pending(): l.Dispatch()
                if ate and ate(): return True
                u.MsgWaitForMultipleObjects(0, None, False, 5, 0x04FF)
        finally:
            del dono; self.c.relogio = None
            if self.j: self.j.relogio.Stop()
        return ate is None
    def tecla(self, vk, vezes=1, alvo=None):
        """Aperta, segura (vezes) e solta. Como o Windows, cada repetição vai para quem tem o foco naquela hora."""
        for i in range(vezes): u.PostMessageW((alvo or wx.Window.FindFocus()).GetHandle(), 0x100, vk, 1 | (0x40000000 if i else 0)); self.laco(0.035)
        x = alvo or wx.Window.FindFocus(); x and u.PostMessageW(x.GetHandle(), 0x101, vk, 0xC0000001); self.laco(0.06)
    def parada(self): self.assertEqual((self.v.e['ilhas'], self.v.e['fase'] in '17'), ('0', True), self.v.e)

    # ---- a barra de corrente, com as mensagens que o Windows manda quando a mão mexe no mouse ----
    def mouse(self, b, o_que, x, y=None, botao=None):
        """desce, anda, sobe ou duplo, em pontos da tela contados do canto da barra."""
        n = dict(anda=0x200, desce=0x201, sobe=0x202, duplo=0x203)[o_que]; y = b.alto // 2 if y is None else y; botao = o_que != 'sobe' if botao is None else botao
        u.SendMessageW(b.GetHandle(), n, int(botao), (round(y) & 0xFFFF) << 16 | round(x) & 0xFFFF)
    def pronta(self, **campos):
        """Com pulsos, corrente em zero, canais 1 e 2."""
        j = self.j; self.comanda(); self.faz_teste(); j.inclui[1].SetValue(True)
        for n, x in campos.items(): j.campos[n].SetValue(x) if n in j.campos else j.toque.SetValue(x)
        self.arma_e_inicia(); self.anda(0.3)
    def arrasta(self, canal, ate, larga=True, passos=5):
        b = self.j.barras[canal - 1]; de, para = b.x(b.estado[3]), b.x(ate); self.mouse(b, 'desce', de)
        for k in range(1, passos + 1): self.mouse(b, 'anda', de + (para - de) * k / passos); self.anda(0.02)
        if larga: self.mouse(b, 'sobe', para); self.anda(0.02)
    def alvo(self, canal=1): return int(self.v.e['alvo'].split(',')[canal - 1]) // 10
    def test_barra_escolhe_a_corrente(self):
        self.pronta(); j = self.j; b = j.barras[0]; j.registro.SetFocus(); self.arrasta(1, 2000); p = j.l.ponto(1); self.assertLessEqual(abs(p - 2000), 50); self.assertIs(wx.Window.FindFocus(), j.parar, 'Enter e Espaço param'); self.assertFalse(b.HasCapture()); self.assertLess(self.alvo(), 300, 'sobe aos poucos')
        self.assertEqual(b.texto(*[b.estado[k] for k in (1, 3)]), f'até {janela.ma(p)} mA'); foto(j, '15-barra-subindo'); self.assertTrue(self.anda(5, lambda: self.alvo() == p)); self.anda(0.4); self.assertEqual((j.canais[0][0].GetLabel(), b.texto(*[b.estado[k] for k in (1, 3)])), (f'{janela.ma(p)} mA',) * 2)
        self.arrasta(1, 500); self.anda(0.2); p = self.alvo(); self.assertLessEqual(abs(p - 500), 50); self.arrasta(1, 9000); self.assertEqual(j.l.ponto(1), lg.TETO, 'fora da janela vale o fim da barra'); self.arrasta(1, -900); self.anda(0.2); self.assertEqual((self.alvo(), j.l.ponto(1), self.alvo(2)), (0, 0, 0)); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_so_vale_na_alca(self):
        """Clique, clique duplo, mão que treme, arrastar fora da alça, roda do mouse: nada disso muda a corrente nem tira o foco de onde está."""
        self.pronta(); j = self.j; b = j.barras[0]; l = b.GetClientSize().width; self.clica(j.canais[0][2][2]); self.anda(1); v = self.alvo(); self.assertEqual(v, 100); self.c.saiu.clear(); j.registro.SetFocus(); a = b.x(v)
        for x in (a, a + b.alca * 1.2, l / 2, l - 2): self.mouse(b, 'desce', x); self.mouse(b, 'sobe', x); self.mouse(b, 'duplo', x); self.mouse(b, 'sobe', x); self.anda(0.1); self.assertFalse(b.HasCapture())
        self.mouse(b, 'desce', a); self.mouse(b, 'anda', a + b.FromDIP(2)); self.mouse(b, 'anda', a - b.FromDIP(2)); self.mouse(b, 'sobe', a); self.anda(0.1)
        for x, y in ((l / 2, None), (a, b.GetClientSize().height - 1)): self.mouse(b, 'desce', x, y); self.mouse(b, 'anda', x + 30, y); self.mouse(b, 'anda', l - 5, y); self.mouse(b, 'sobe', l - 5, y); self.anda(0.1)
        self.mouse(b, 'anda', l - 5); u.SendMessageW(b.GetHandle(), 0x20A, 120 << 16, 0); self.anda(0.5)
        self.assertNotIn(q.CORRENTE, self.c.saiu); self.assertEqual((self.alvo(), j.l.destino), (v, [None] * 3)); self.assertIs(wx.Window.FindFocus(), j.registro)
        self.assertFalse(b.AcceptsFocusFromKeyboard() or b.AcceptsFocus() or b.CanAcceptFocus())
        self.mouse(b, 'duplo', a); self.mouse(b, 'anda', a + 60); self.mouse(b, 'sobe', a + 60); self.assertGreater(j.l.ponto(1), 500, 'o segundo clique já arrastando vale'); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_parar_no_meio(self):
        self.pronta(); j = self.j; b = j.barras[0]
        for tecla in (wx.WXK_ESCAPE, wx.WXK_RETURN, wx.WXK_SPACE):
            if j.l.estado.fase != 5: self.arma_e_inicia()
            self.arrasta(1, 3000, larga=False); self.anda(1); self.assertTrue(b.HasCapture()); self.assertGreater(self.alvo(), 300); self.tecla(tecla); self.anda(0.4); self.parada(); x = b.x(3000)
            for k in range(5): self.mouse(b, 'anda', x + 8 * k); self.anda(0.05)
            self.assertFalse(b.HasCapture()); self.mouse(b, 'sobe', x); self.assertEqual(j.l.destino, [None] * 3); self.assertEqual(b.estado, (False, None, None, None)); self.anda(5)
        self.arma_e_inicia(); self.anda(3); self.assertEqual(self.alvo(), 0, 'nada fica para a sessão seguinte'); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_perde_o_mouse(self):
        """O Windows toma o mouse, ou o botão sobe sem aviso: a corrente fica onde está."""
        self.pronta(); j = self.j; b = j.barras[0]; self.arrasta(1, 4000, larga=False); self.anda(0.6); u.ReleaseCapture(); self.anda(0.2); v = self.alvo(); self.assertTrue(200 < v < 1200, v); self.mouse(b, 'anda', b.x(4500)); self.anda(2); self.assertEqual((self.alvo(), j.l.ponto(1), b.inicio), (v, v, None))
        self.arrasta(1, 4000, larga=False); self.anda(0.4); self.mouse(b, 'anda', b.x(4200), botao=False); self.anda(0.2); v = self.alvo(); self.anda(2); self.assertEqual((self.alvo(), j.l.ponto(1)), (v, v)); self.assertFalse(b.HasCapture()); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_janela_muda(self):
        """Com a barra na mão a janela anda ou muda de tamanho por conta do Windows: a barra larga, e o ponto não salta."""
        self.pronta(ligado='60'); j = self.j; b = j.barras[0]; mexe = lambda **k: (j.SetSize(**k) if 'width' in k else j.SetPosition((k['x'], k['y'])), j.Layout())
        for muda in (dict(width=j.GetSize().width + 500, height=j.GetSize().height), dict(x=j.GetPosition().x - 300, y=j.GetPosition().y), dict(width=j.GetSize().width, height=j.GetSize().height), dict(x=j.GetPosition().x + 200, y=j.GetPosition().y)):
            self.arrasta(1, 1500, larga=False); self.assertTrue(b.HasCapture()); self.anda(0.2); x = b.x(b.estado[3]); mexe(**muda); self.mouse(b, 'anda', x + 1); self.anda(0.1); v = self.alvo()
            self.assertFalse(b.HasCapture(), muda); self.assertLessEqual(v, 1550); self.mouse(b, 'anda', x + 90); self.anda(4); self.assertEqual((self.alvo(), j.l.destino[0]), (v, None), muda); self.mouse(b, 'sobe', x); self.clica(j.canais[0][2][0]); self.anda(0.4)
        self.arrasta(1, 1500); self.assertTrue(self.anda(5, lambda: self.alvo() == j.l.ponto(1) >= 1450), 'pegando de novo, vale'); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_sem_a_janela_na_frente(self):
        """Atrás de outra janela o Esc não vale: a corrente para de subir, e não volta sozinha. O que já saiu fica, e descer continua valendo."""
        self.pronta(ligado='60'); j = self.j; b = j.barras[0]; frente = lambda sim: u.SendMessageW(j.GetHandle(), 0x0006, int(sim), 0)
        for larga in (True, False):
            frente(True); self.arrasta(1, 4000, larga=larga); self.anda(1); frente(False); self.anda(0.3); v = self.alvo(); self.assertTrue(300 < v < 2500, v); self.anda(3); self.assertEqual((self.alvo(), j.l.destino), (v, [None] * 3)); self.assertIn('saiu da frente', j.registro.GetValue())
            self.mouse(b, 'anda', b.x(4500)); self.assertFalse(b.HasCapture()); frente(True); self.anda(2); self.assertEqual(self.alvo(), v, 'voltar para a frente não retoma'); self.mouse(b, 'sobe', 0); self.clica(j.canais[0][2][0]); self.anda(0.4)
        n = j.registro.GetValue().count('saiu da frente'); frente(False); frente(True); self.assertEqual((n, j.registro.GetValue().count('saiu da frente')), (2, 2), 'sem nada subindo, não diz nada')
        self.arrasta(1, 800, larga=False); self.assertTrue(self.anda(5, lambda: j.l.destino[0] is None)); v = self.alvo(); frente(False); self.assertFalse(b.HasCapture(), 'com o ponto já alcançado também sai da mão'); self.mouse(b, 'anda', b.x(2500)); self.anda(1.5); self.assertEqual((self.alvo(), j.l.destino[0]), (v, None)); self.mouse(b, 'sobe', 0)
        frente(True); self.arrasta(2, 4000); self.anda(1); frente(False); self.anda(0.3); v = self.alvo(2); self.assertGreater(v, 300); self.anda(3); self.assertEqual((self.alvo(2), j.l.destino), (v, [None] * 3), 'em qualquer canal')
        frente(True); self.assertTrue(j.l.pega(2) and j.l.leva(2, 250) and j.l.leva(2, 100)); self.assertEqual(j.l.menor(2), 250); frente(False); self.anda(0.3); self.assertEqual(self.alvo(2), 100, 'a descida que esperava a vez sai'); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_sequencia_com_a_janela_atras(self):
        """Quem mede olha o osciloscópio, que pode estar noutra janela: a sequência vai até o fim, e a tela diz que ela continua e que o Esc não vale."""
        j = self.j; self.comanda(); self.faz_teste(); self.escolhe('corrente 1 2\ncorrente 1 4\nespera 3\ncorrente 1 6\nespera 1\n'); self.clica(j.b_seq); self.confirma(); self.clica(j.b_arma); self.assertTrue(self.anda(8, lambda: self.alvo() == 400)); u.SendMessageW(j.GetHandle(), 0x0006, 0, 0); self.anda(0.2)
        t = j.nota.GetLabel(); self.assertRegex(t, 'Esc não vale agora.* A sequência continua. .*PARAR TUDO'); self.assertLessEqual(j.nota.GetTextExtent(t).width, j.nota.GetSize().width); foto(j, '18-sequencia-atras'); self.assertTrue(self.anda(10, lambda: self.alvo() == 600)); self.assertTrue(self.anda(4, lambda: j.seq is None)); self.assertIn('fim da sequência', j.registro.GetValue()); self.assertNotIn('saiu da frente', j.registro.GetValue()); self.anda(0.3); self.parada()
    def test_barra_pega_no_meio(self):
        """Pegar a alça de novo no meio da subida continua do ponto escolhido, e não da corrente que já saiu."""
        self.pronta(ligado='60'); j = self.j; b = j.barras[0]; self.arrasta(1, 3000); self.anda(0.6); p = j.l.ponto(1); self.assertLess(self.alvo(), 800); x = b.x(p); self.mouse(b, 'desce', x); self.mouse(b, 'anda', x + b.FromDIP(4)); self.anda(0.05); self.assertTrue(p <= j.l.ponto(1) <= p + 200, (p, j.l.ponto(1)))
        self.mouse(b, 'sobe', x + b.FromDIP(4)); p = j.l.ponto(1); self.assertTrue(self.anda(8, lambda: self.alvo() == p)); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_soltar_com_a_barra_subindo(self):
        """"Soltar" também larga o ponto da barra: um clique depois do descanso não sobe a corrente."""
        self.pronta(toque=True, ligado='6', repouso='2', subida='1', descida='1'); j = self.j; b = j.barras[0]; self.clica(j.b_toque[0]); self.assertTrue(self.anda(2, lambda: j.l.estado.canais[0].puxa)); self.arrasta(1, 4000); self.assertTrue(self.anda(4, lambda: self.alvo() >= 550)); self.assertIn('até', b.texto(b.estado[1], b.estado[3]))
        self.clica(j.b_solta); self.anda(0.3); self.assertNotIn('até', b.texto(b.estado[1], b.estado[3])); self.assertTrue(self.anda(6, j.b_toque[0].IsEnabled)); v = self.alvo(); self.clica(j.b_toque[0]); self.anda(5); self.assertEqual(self.alvo(), v); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_vai_contrair(self):
        """Canal que começa mais tarde: a tela avisa desde o clique, e "Soltar" cancela antes de sair o primeiro pulso."""
        j = self.j; self.comanda(); self.faz_teste(); j.inclui[1].SetValue(True); j.inicio[1].SetValue('5'); j.toque.SetValue(True); [j.campos[n].SetValue(v) for n, v in (('ligado', '2'), ('repouso', '8'), ('subida', '0,5'), ('descida', '0,5'))]; self.arma_e_inicia(); self.anda(0.3)
        for i in (0, 1):
            self.assertTrue(self.anda(12, lambda: j.l.pronto(i + 1))); self.clica(j.b_toque[i]); self.assertTrue(self.anda(1.2, lambda: j.l.estado.canais[i].puxa) if i == 0 else True); i or self.clica(j.canais[0][2][2]); self.anda(0.6)
        pulsos = lambda: int(self.v.e['pulsos'].split(',')[1]); n = pulsos(); self.assertTrue(self.anda(3, lambda: j.fase.GetLabel() == 'LIGADA, vai contrair')); self.assertEqual((j.b_toque[1].GetLabel(), j.canais[1][1].GetLabel()), ('Vai contrair', 'vai contrair')); self.assertTrue(j.b_solta.IsEnabled()); foto(j, '16-vai-contrair')
        self.assertLessEqual(j.b_toque[1].GetTextExtent('Vai contrair').width + j.FromDIP(12), j.b_toque[1].GetSize().width); self.clica(j.b_solta); self.anda(0.4); self.assertRegex(j.b_toque[1].GetLabel(), r'^Canal 2: \d s$'); self.assertEqual(j.fase.GetLabel(), 'LIGADA, nenhum canal contraindo'); self.assertFalse(j.b_solta.IsEnabled()); self.anda(6); self.assertEqual(pulsos(), n); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_titulo_com_um_canal_esperando(self):
        """O canal 2 contrai em zero, e o 1, com corrente guardada, ainda vai começar: o título não diz corrente em zero."""
        j = self.j; self.comanda(); self.faz_teste(); j.inclui[1].SetValue(True); j.inicio[0].SetValue('3'); j.toque.SetValue(True); [j.campos[n].SetValue(v) for n, v in (('ligado', '6'), ('repouso', '6'), ('subida', '0,5'), ('descida', '0,5'))]; self.arma_e_inicia(); self.anda(0.3)
        self.clica(j.b_toque[0]); self.assertTrue(self.anda(6, lambda: j.l.estado.canais[0].puxa)); self.arrasta(1, 1000); self.assertTrue(self.anda(30, j.b_todos.IsEnabled)); self.assertEqual(self.alvo(1), 1000); self.clica(j.b_todos); self.assertTrue(self.anda(1, lambda: j.l.estado.canais[1].ligado)); self.anda(1); self.assertFalse(j.l.estado.canais[0].ligado)
        self.assertEqual((j.canais[0][1].GetLabel(), j.fase.GetLabel()), ('vai contrair', 'LIGADA, vai contrair')); self.assertTrue(self.anda(3, lambda: j.fase.GetLabel() == 'COM PULSOS')); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_titulo_so_olhando(self):
        """Sem o comando a tela não sabe se um canal descansa ou ainda vai começar: com corrente guardada, não diz corrente em zero nem que ninguém contrai."""
        j = self.j; self.abre(); self.anda(0.6); m = j.l._novo
        for a, b, quer in ((lg.Canal(1300, 0, False, False, False, True, False, 13), lg.Canal(0, 0, False, False, True, True, True, 8), 'COM PULSOS'), (lg.Canal(1300, 0, False, False, False, True, False, 0), lg.Canal(0, 0, False, False, True, True, True, 8), 'LIGADA, corrente em zero'), (lg.Canal(1300, 0, False, False, False, True, False, 0), lg.Canal(0, 0, False, False, False, True, False, 8), 'LIGADA, nenhum canal contraindo')):
            j.l._novo = lambda e: m(lg.replace(e, fase=5, por_toque=True, canais=(a, b, e.canais[2]))); self.anda(0.5); self.assertEqual(j.fase.GetLabel(), quer)
        j.l._novo = m; self.anda(0.5); self.clica(j.b_porta); self.anda(0.1)
    def test_no_limite_a_tela_diz_o_que_fazer(self):
        """No limite de tensão o "+" apaga, e o canal diz como sair dali. O texto cabe embaixo da barra."""
        self.pronta(); j = self.j; self.v.diz('ohms 1 2400'); self.arrasta(1, 4000); _, a, bs = j.canais[0]; self.assertTrue(self.anda(15, lambda: j.l.estado.canais[0].saturado)); self.anda(0.1); self.assertIn('baixe', a.GetLabel()); self.assertFalse(bs[2].IsEnabled()); foto(j, '19-no-limite')
        for t in (a.GetLabel(), 'não dá para saber se há carga'): self.assertNotIn('\n', t); self.assertLessEqual(a.GetTextExtent(t).width, a.GetSize().width, t)
        self.clica(bs[1]); self.anda(0.4); self.assertNotIn('baixe', a.GetLabel()); self.assertTrue(bs[2].IsEnabled()); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_limite_que_a_descida_apagou(self):
        """A mão baixa a barra no instante em que a placa chega ao limite, antes de a tela saber. A barra passa a só descer, e a tela diz por quê: no registro e embaixo da barra."""
        self.pronta(ligado='60'); j = self.j; b = j.barras[0]; a = j.canais[0][1]; self.v.diz('ohms 1 2400'); self.c.ida = self.c.volta = 20; self.arrasta(1, 1800, larga=False); self.assertTrue(self.anda(15, lambda: int(self.v.e['avisos'].split(',')[0]) & 1)); self.assertFalse(j.l.estado.canais[0].saturado)
        x = b.x(j.l.ponto(1)); por_px = lg.TETO / (b.GetClientSize().width - b.alca); self.mouse(b, 'anda', x - 900 / por_px); self.anda(0.7); v = self.alvo(); self.assertLess(v, 1100); self.assertFalse(j.l.estado.canais[0].saturado); self.assertEqual(j.registro.GetValue().count('Canal 1 chegou ao limite de tensão') + j.registro.GetValue().count('canal 1 chegou ao limite de tensão'), 1)
        self.assertEqual(' '.join(a.GetLabel().split()), 'para subir, solte e pegue a barra de novo'); foto(j, '20-solte-e-pegue'); self.assertLessEqual(max(a.GetTextExtent(t).width for t in a.GetLabel().split('\n')), a.GetSize().width); self.assertLessEqual(a.GetTextExtent('X').height * len(a.GetLabel().split('\n')), a.GetSize().height)
        self.mouse(b, 'anda', x); self.anda(1.5); self.assertEqual(self.alvo(), v, 'na mesma pegada só desce'); self.mouse(b, 'sobe', x); self.anda(0.1); self.assertNotIn('solte', a.GetLabel()); self.c.ida = self.c.volta = 0; self.anda(0.1); self.arrasta(1, 1200); self.assertTrue(self.anda(3, lambda: self.alvo() == j.l.ponto(1) > v)); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_contrair_que_espera(self):
        """Contrair logo depois de "−" vale, e espera a placa. Nessa espera "Soltar" está aceso e cancela; sair da frente também cancela, e o registro diz."""
        self.pronta(toque=True, ligado='4', repouso='1'); j = self.j; pulsos = lambda: int(self.v.e['pulsos'].split(',')[0]); livre = lambda: self.assertTrue(self.anda(9, j.b_toque[0].IsEnabled)) or self.anda(0.4)
        self.clica(j.b_toque[0]); self.assertTrue(self.anda(1, lambda: j.l.estado.canais[0].puxa)); self.arrasta(1, 900); self.assertTrue(self.anda(4, lambda: j.l.destino[0] is None)); v = self.alvo(); self.assertGreater(v, 700); livre(); self.c.ida = self.c.volta = 60; self.anda(0.3)
        for cancela in (None, 'soltar', 'sair'):
            livre(); n = pulsos(); self.clica(j.canais[0][2][1]); v -= 50; self.assertTrue(j.b_toque[0].IsEnabled()); self.clica(j.b_toque[0]); self.anda(0.02); self.assertTrue(j.l.toque_espera and j.b_solta.IsEnabled()); self.assertFalse(j.b_toque[0].IsEnabled())
            if cancela == 'soltar': self.clica(j.b_solta)
            if cancela == 'sair': u.SendMessageW(j.GetHandle(), 0x0006, 0, 0)
            self.anda(1.5); self.assertEqual((pulsos() > n, self.alvo()), (cancela is None, v), cancela); self.assertEqual('A contração não saiu: esta janela saiu da frente.' in j.registro.GetValue(), cancela == 'sair')
        u.SendMessageW(j.GetHandle(), 0x0006, 1, 0); self.anda(1.5); self.assertEqual(pulsos(), n, 'voltar para a frente não contrai'); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_menos_de_1_ma_nao_conta(self):
        """"+" no fim de uma contração: não deu tempo de sair 1 mA. O canal fica em zero, e a contração seguinte não aparece como se tivesse pulsos."""
        self.pronta(toque=True, frequencia='35', ligado='1', repouso='1'); j = self.j; pulsos = lambda: int(self.v.e['pulsos'].split(',')[0]); zeros = 0
        for falta in (180, 200, 220, 240, 260, 280):
            self.assertTrue(self.anda(6, j.b_toque[0].IsEnabled)); j.canais[0][2][0].IsEnabled() and self.clica(j.canais[0][2][0]); self.anda(0.4); self.clica(j.b_toque[0]); self.assertTrue(self.anda(2, lambda: j.l.estado.canais[0].puxa)); self.anda(1 - falta / 1000 - 0.14); j.canais[0][2][2].IsEnabled() and self.clica(j.canais[0][2][2]); self.assertTrue(self.anda(3, j.b_toque[0].IsEnabled)); self.anda(0.4)
            k = j.l.estado.canais[0].pedida; zeros += not k; self.assertTrue(k == 0 or k >= 100, k); n = pulsos(); self.clica(j.b_toque[0]); self.assertTrue(self.anda(2, lambda: j.l.estado.canais[0].puxa)); self.anda(0.4); self.assertEqual((pulsos() > n, j.fase.GetLabel() == 'COM PULSOS'), (k > 0,) * 2, (falta, k, j.fase.GetLabel()))
        self.assertGreater(zeros, 0); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_clique_encerra_a_sequencia_por_toque(self):
        """Um canal, "Todos" ou "Soltar" com a sequência viva: ela acaba com PARAR, e nada mais contrai."""
        j = self.j; self.comanda(); self.faz_teste()
        for faz in ('canal', 'todos', 'soltar'):
            self.escolhe('modo toque\ncanais 1 2\nligado 3\nrepouso 0,5\nduracao 60\n' + ('toque 1\nespera 30\n' if faz != 'soltar' else 'toque 1 2\nespera 30\n')); j.arquivo or self.clica(j.b_seq); j.arquivo and faz != 'canal' and (self.clica(j.b_seq), self.clica(j.b_seq)); self.confirma(); self.clica(j.b_arma); self.assertTrue(self.anda(8, lambda: j.l.estado and j.l.estado.canais[0].ligado))
            b = dict(canal=j.b_toque[1], todos=j.b_todos, soltar=j.b_solta)[faz]; self.assertTrue(self.anda(6, b.IsEnabled), faz); self.assertIsNone(j.seq.fim); self.clica(b); self.anda(0.4); self.assertIsNone(j.seq); self.assertIn('Sequência encerrada: a pessoa', j.registro.GetValue().split('Armar:')[-1]); self.parada()
    def test_barra_encerra_a_sequencia(self):
        j = self.j; self.comanda(); self.faz_teste(); self.escolhe('ligado 60\nrepouso 0\ncorrente 1 2\ncorrente 1 4\nespera 50\n'); self.clica(j.b_seq); self.confirma(); self.clica(j.b_arma); self.assertTrue(self.anda(8, lambda: j.l.estado and j.l.estado.canais[0].pedida == 400)); self.anda(0.1); b = j.barras[0]
        self.mouse(b, 'desce', b.x(400)); self.mouse(b, 'sobe', b.x(400)); self.anda(0.5); self.assertIsNone(j.seq.fim, 'só encostar não encerra'); self.arrasta(1, 3000); self.assertIn('mexeu na corrente', j.registro.GetValue()); self.anda(0.4); self.parada(); self.assertEqual(j.l.destino, [None] * 3)
    def test_barra_nao_apaga_botao(self):
        """Com um canal subindo pela barra, os botões dos outros continuam acesos a cada volta: nenhum clique se perde."""
        self.pronta(ligado='20', repouso='0'); j = self.j; self.arrasta(1, 4800); n = 0
        while self.alvo() < 4000: self.anda(0.02); n += 1; self.assertTrue(all(x.IsEnabled() for i in (0, 1) for x in j.canais[i][2][::2]), n); self.assertLess(n, 600)
        v = j.l.ponto(1); mais, menos = j.canais[0][2][2], j.canais[0][2][1]; self.clica(menos); self.anda(1); a = self.alvo(); self.assertLess(a, 4100); self.assertEqual(j.l.ponto(1), a); self.arrasta(1, a + 600); v = j.l.ponto(1); self.clica(mais); self.assertEqual(j.l.ponto(1), v + 50, 'o "+" leva o ponto adiante'); self.clica(j.canais[0][2][0]); self.anda(0.5); self.assertEqual((self.alvo(), j.l.ponto(1)), (0, 0)); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_por_toque_na_tela(self):
        self.pronta(porToque=True, ligado='4', repouso='2', subida='1', descida='1'); j = self.j; self.arrasta(1, 1000); self.anda(3); p = j.l.ponto(1); self.assertEqual(self.alvo(), 0); self.assertFalse(j.canais[0][2][2].IsEnabled()); foto(j, '16-barra-esperando-o-clique'); self.clica(j.b_toque[0]); n = 0
        while self.alvo() < p: self.anda(0.02); n += 1; self.assertTrue(j.b_solta.IsEnabled() or n < 15, n); self.assertTrue(j.b_toque[1].IsEnabled() or n < 15, n); self.assertLess(n, 300)
        self.assertTrue(self.anda(1, j.canais[0][2][2].IsEnabled)); self.clica(j.b_solta); self.assertTrue(self.anda(1, lambda: j.l.estado.canais[0].ligado and not j.l.estado.canais[0].puxa)); self.assertFalse(j.canais[0][2][2].IsEnabled(), 'na rampa de descida nada sobe'); self.assertTrue(j.canais[0][2][1].IsEnabled())
        self.clica(j.parar); self.anda(0.3); self.parada()
    def test_barra_so_olhando(self):
        """Sem o comando, ou com os pulsos parados, a barra não sai do lugar. Com o celular no comando ela mostra a corrente, apagada."""
        j = self.j; self.abre(); self.anda(0.6); b = j.barras[0]; self.assertEqual(b.estado, (False, None, None, None)); m = j.l._novo; j.l._novo = lambda e: m(lg.replace(e, fase=5, canais=(lg.Canal(2000, 1500, False, False, True, True, True), *e.canais[1:]))); self.anda(0.5)
        self.assertEqual(b.estado, (False, 2000, 1500, 2000)); foto(j, '17-barra-so-olhando'); self.c.saiu.clear(); self.arrasta(1, 4000); self.anda(0.3); self.assertEqual((b.estado[3], b.HasCapture(), set(self.c.saiu) - {q.OLHAR}), (2000, False, set())); j.l._novo = m; self.anda(0.5); self.assertEqual(b.estado, (False, None, None, None)); self.clica(j.b_porta); self.anda(0.1)
    def test_barra_com_defeito(self):
        """Um erro no meio do arrasto: o mouse volta para a pessoa e a placa para."""
        self.pronta(); j = self.j; b = j.barras[0]; self.arrasta(1, 3000, larga=False); self.anda(0.5); j.quebrou('erro de teste'); self.assertFalse(b.HasCapture() or b.IsEnabled()); self.v.anda(300); self.parada(); self.assertEqual(b.estado, (False, None, None, None)); self.mouse(b, 'anda', 200); self.mouse(b, 'desce', 11); self.mouse(b, 'anda', 90); self.assertIsNone(b.inicio)
    def test_barra_textos_cabem(self):
        """O valor da alça e os dois fins da escala nunca se encostam, em toda a barra."""
        for b in self.j.barras[:1]:
            L, A = b.GetClientSize(); dc = wx.MemoryDC(wx.Bitmap(L, A)); g = wx.GraphicsContext.Create(dc)
            for p in range(0, lg.TETO + 1, 50):
                for pedida in (p, 0):
                    g.SetFont(b.forte, wx.BLACK); t = b.texto(pedida, p); l = g.GetTextExtent(t)[0]; self.assertLess(l, L * .5, t); self.assertLessEqual(b.alto + b.FromDIP(2) + g.GetTextExtent(t)[1], A + 1, t)
    def test_ensaio_a_mao(self):
        j = self.j; foto(j, '0-fechada'); self.pulsa(); foto(j, '2-pulsos'); self.assertFalse(j.b_chave.IsEnabled() or j.b_seq.IsEnabled() or j.b_porta.IsEnabled() or j.campos['fase'].IsEnabled())
        self.clica(j.parar); self.anda(0.2); self.parada(); self.assertFalse(j.ok_carga.GetValue(), 'cada Armar pede a confirmação de novo'); foto(j, '3-parada'); self.anda(5); self.parada(); self.assertFalse(j.b_arma.IsEnabled())
    def test_esc(self):
        self.pulsa(); e = wx.KeyEvent(wx.wxEVT_CHAR_HOOK); e.SetKeyCode(wx.WXK_ESCAPE); self.j.ProcessEvent(e); self.anda(0.2); self.parada()
    def test_cabo_cai(self):
        self.pulsa(); self.c.cai = True; self.anda(0.1); self.assertIn('Sem cabo', self.j.parar.GetLabel()); self.assertIn('botão de parada', self.j.registro.GetValue()); self.v.anda(1700); self.parada(); self.c.cai = False; self.anda(3); self.assertIsNone(self.j.porta)
    def test_calada(self):
        self.pulsa(); self.c.corta = True; self.clica(self.j.parar); self.anda(1.2); self.assertIn('NÃO CONFIRMADA', self.j.parar.GetLabel()); foto(self.j, '4-sem-confirmacao'); self.anda(1); self.parada()
    def test_fechar(self):
        self.pulsa(); self.j.Close(); self.anda(0.1); self.parada(); wx.SafeYield(); self.assertFalse(self.j, 'não fechou'); self.j = None
    def test_fechar_sem_resposta(self):
        self.pulsa(); self.c.corta = True; self.j.Close(); self.anda(2.5); self.assertTrue(self.j, 'fechou sem a parada confirmada'); self.assertIn('NÃO CONFIRMADA', self.j.parar.GetLabel()); self.assertIn('Não fechei', self.j.registro.GetValue())
        self.j.Close(); wx.SafeYield(); self.assertFalse(self.j, 'o segundo X fecha'); self.j = None
    def test_fechar_com_parada_pendente(self):
        """O X com um PARAR ainda sem confirmação espera, mesmo sem este PC no comando: pode ser o celular com pulsos."""
        j = self.j; self.abre(); self.anda(0.6); self.c.corta = True; self.clica(j.parar); j.Close(); self.anda(0.5); self.assertTrue(j, 'fechou sem a parada confirmada'); self.anda(0.7); self.assertIn('Não fechei', j.registro.GetValue())
        self.c.corta = False; self.anda(0.3); self.assertIsNone(j.l.parada); self.assertTrue(j); j.Close(); wx.SafeYield(); self.assertFalse(j); self.j = None
    def test_parando_ate_o_estado_novo(self):
        """A placa confirmou, mas os valores na tela ainda são de antes: continua "Parando...", sem "+" nem "−", até chegar um ESTADO."""
        self.pulsa(); j = self.j; e = j.l.estado; self.anda(0.5, lambda: j.l.estado is not e); self.clica(j.parar); self.assertTrue(self.anda(0.1, lambda: j.l.parada is None)); self.assertIs(j.l.estado, j.l._antes)
        self.assertEqual(j.parar.GetLabel(), 'Parando...'); self.assertFalse(any(b.IsEnabled() for b in j.canais[0][2])); self.anda(0.3); self.assertIn('PARAR TUDO', j.parar.GetLabel()); self.assertNotIn('PULSOS', j.fase.GetLabel())
    def test_largar_e_fechar(self):
        self.pulsa(); self.c.corta = True; self.clica(self.j.b_comanda); self.j.Close(); self.anda(0.1); self.assertTrue(self.j); self.c.corta = False; self.anda(0.3); self.parada(); wx.SafeYield(); self.assertFalse(self.j, 'confirmada, fecha'); self.j = None
    def test_cabo_cai_ao_fechar(self):
        self.pulsa(); self.c.corta = True; self.j.Close(); self.anda(0.2); self.c.cai = True; self.anda(0.2); self.assertTrue(self.j, 'fechou com a parada sem confirmação'); self.assertIn('Não fechei', self.j.registro.GetValue()); self.j.Close(); wx.SafeYield(); self.assertFalse(self.j); self.j = None
    def test_sequencia_viva_trava_os_botoes(self):
        j = self.j; self.comanda(); self.faz_teste(); self.escolhe('corrente 1 2\nespera 50\n'); self.clica(j.b_seq); self.confirma(); self.clica(j.b_arma)
        while j.seq.n < 1: self.anda(0.02); self.assertTrue(j.seq); self.assertFalse(j.b_seq.IsEnabled() or j.b_arma.IsEnabled() or j.b_testa.IsEnabled() or j.ok_carga.IsEnabled() or j.b_chave.IsEnabled())
    def test_esc_que_fechou_o_arquivo(self):
        """O Esc que desistiu do arquivo ainda está embaixo quando a janela volta: não é um PARAR TUDO. O aperto seguinte é."""
        j = self.j; self.abre(); self.anda(0.6); baixo = [True]; certo = janela.u32.GetAsyncKeyState, janela.u32.GetForegroundWindow, wx.FileDialog
        class Desiste:
            def __init__(self, *a, **k): pass
            def __enter__(self): return self
            def __exit__(self, *a): pass
            def ShowModal(self): return wx.ID_CANCEL
        try:
            janela.u32.GetAsyncKeyState = lambda k: -1 if baixo[0] else 0; janela.u32.GetForegroundWindow = j.GetHandle; wx.FileDialog = Desiste; self.c.saiu.clear()
            j.abre_arquivo('Teste', '*.*'); self.anda(0.2); self.assertNotIn(q.PARAR, self.c.saiu); baixo[0] = False; self.anda(0.04); baixo[0] = True; self.anda(0.04); self.assertIn(q.PARAR, self.c.saiu)
            baixo[0] = False; self.anda(1); baixo[0] = True; j.abre_arquivo('Teste', '*.*'); self.c.saiu.clear(); j.parar.SetFocus()      # segurado: o Windows repete a tecla para a janela
            def repete(): u.PostMessageW(wx.Window.FindFocus().GetHandle(), 0x100, 0x1B, 0x40010001); self.laco(0.035)
            for _ in range(12): repete()
            self.assertNotIn(q.PARAR, self.c.saiu); m = j.l._novo; j.l._novo = lambda e: m(lg.replace(e, fase=5)); self.laco(0.4); self.assertTrue(j.energia); self.assertNotIn(q.PARAR, self.c.saiu); repete(); self.assertIn(q.PARAR, self.c.saiu, 'com energia, até a repetição para')
        finally: janela.u32.GetAsyncKeyState, janela.u32.GetForegroundWindow, wx.FileDialog = certo
    def test_fechar_a_forca(self):
        self.pulsa(); self.c.saiu.clear(); self.j.Close(True); self.assertIn(q.PARAR, self.c.saiu); self.v.anda(20); self.parada(); wx.SafeYield(); self.j = None
    def test_menos_ate_zero_nao_vira_mais(self):
        """Tecla no "−": ao chegar a zero o botão se desliga, e o Windows passaria o foco ao "+"."""
        for vk, vezes in ((wx.WXK_SPACE, 1), (wx.WXK_RETURN, 60)):
            self.pulsa(); menos = self.j.canais[0][2][1]; menos.SetFocus(); maior = 500
            for _ in range(14 if vezes == 1 else 1):
                self.tecla(vk, vezes); e = self.j.l.estado; v = e.canais[0].pedida if e and e.em_sessao else 0; self.assertLessEqual(v, maior); maior = v
            self.laco(0.3); self.assertEqual(maior, 0); self.parada(); self.tearDown_janela(); self.setUp()
    def tearDown_janela(self): self.j.Destroy(); self.j = None; wx.SafeYield()
    def test_enter_preso_no_mais(self):
        self.pulsa(); mais = self.j.canais[0][2][2]; self.anda(0.3); mais.SetFocus(); self.tecla(wx.WXK_RETURN, 40); self.parada(); self.assertLessEqual(max(int(x) for x in self.v.e['alvo'].split(',')), 5500)
    def test_esc_de_qualquer_lugar(self):
        self.pulsa(); self.anda(0.3)
        for x in (self.j.parar, self.j.registro, self.j.canais[0][2][0], self.j.canais[0][2][2], self.j.b_comanda):
            self.anda(0.4)                                   # espera o ESTADO de depois da parada
            if self.j.l.estado.fase != 5: self.arma_e_inicia()
            self.assertTrue(self.anda(2, x.IsEnabled), x.GetLabel()); x.SetFocus(); self.assertIs(wx.Window.FindFocus(), x); self.laco(0.05); self.tecla(wx.WXK_ESCAPE); self.laco(0.15); self.parada()
    def test_confirmacao_nao_sobrevive(self):
        j = self.j; self.comanda(); self.faz_teste(); self.marca(j.ok_carga); self.marca(j.ok_garra); self.assertTrue(j.b_arma.IsEnabled()); self.clica(j.b_comanda); self.anda(2); self.clica(j.b_comanda); self.assertTrue(self.anda(5, lambda: j.ok_carga.IsEnabled())); self.assertFalse(j.b_arma.IsEnabled() or j.ok_carga.GetValue() or j.ok_garra.GetValue())
        self.marca(j.ok_vazias); self.marca(j.ok_carga); self.marca(j.ok_garra); self.clica(j.b_testa); self.assertFalse(j.ok_vazias.GetValue() or j.ok_carga.GetValue() or j.ok_garra.GetValue()); self.clica(j.parar); self.assertTrue(self.anda(15, lambda: j.ok_vazias.IsEnabled())); self.assertFalse(j.b_testa.IsEnabled())
        j.ok_vazias.SetValue(True); e = wx.CommandEvent(wx.wxEVT_CHECKBOX, j.ok_vazias.GetId()); e.SetEventObject(j.ok_vazias); j.ok_vazias.ProcessEvent(e); self.assertTrue(j.b_testa.IsEnabled()); self.anda(janela.VALE_S + 1); self.assertFalse(j.b_testa.IsEnabled() or j.ok_vazias.GetValue(), 'marca velha')
    def test_com_ordem_a_caminho(self):
        j = self.j; self.comanda(); self.faz_teste(); self.marca(j.ok_carga); self.marca(j.ok_garra); self.clica(j.b_arma); self.assertFalse(j.b_seq.IsEnabled() or j.b_porta.IsEnabled() or j.b_chave.IsEnabled()); self.clica(j.b_comanda); self.anda(0.08); self.parada(); self.anda(3); self.parada(); self.assertEqual(j.l.modo, lg.OLHANDO)
    def test_textos_cabem(self):
        j = self.j; self.abre(); self.anda(0.5); base = j.l.estado; linhas = round(j.sobre.GetMinSize().height / j.sobre.GetTextExtent('Ág').height)
        for n in textos._MOTIVO:
            for quem in (0, 1, 2):
                j.l.estado = lg.replace(base, fase=7 if n >= 20 else 1, motivo=n, canal=1); j.l.quem = quem; j.l._visto = j.l.agora(); j.mostra()
                t = j.sobre.GetLabel(); self.assertLessEqual(len(t.split('\n')), linhas, t); self.assertLessEqual(max(j.sobre.GetTextExtent(x).width for x in t.split('\n')), j.sobre.GetSize().width, t); self.assertIn(textos.o_que_fazer(n), t.replace('\n', ' '))
        for x in (j.ok_vazias, j.ok_carga, j.ok_garra): self.assertLessEqual(x.GetBestSize().width, x.GetSize().width, x.GetLabel())
        for v, _, _ in j.canais:
            for k in (1727, 4995, 5000): self.assertLessEqual(v.GetTextExtent(janela.ma(k) + ' mA').width, v.GetSize().width)
        for nome in ('a.txt', 'ensaio-2026-12-22-canal-2.txt', 'ensaio-canal-2-resistor-de-470-ohm-ate-20-mA.txt', 'M' * 60 + '.txt', 'um nome com muitos espaços no meio dele.txt'):
            j.poe_sequencia(nome, 'duracao 300\n' + ''.join(f'corrente 1 {k}\n' for k in range(2, 21, 2)) + 'espera 110\n' * 2); t = j.quebra(j.t_seq, j.d_seq).split('\n'); self.assertTrue(t[0]); self.assertIn('12 passos, até 20,0 mA pedidos, 220 s de espera', ' '.join(t[:2])); 'M' in nome or self.assertLessEqual(len(t), 2, t); self.assertLessEqual(max(j.t_seq.GetTextExtent(x).width for x in t[:2]), j.t_seq.GetSize().width, t)
        self.assertEqual(j.quebra(j.t_seq, 'W' * 90), 'W' * 90, 'sem linha vazia antes'); j.arquivo = None
        for r in textos.RECUSA.values(): self.assertLessEqual(len(j.quebra(j.t_recusa, r).split('\n')), 3, r)
    def test_falha_com_a_placa_parada(self):
        self.comanda(); self.faz_teste(); self.v.diz('defeito q1_curto 1', 'defeito q2_curto 1', 'defeito q3_curto 1'); self.assertTrue(self.anda(3, lambda: self.j.l.estado and self.j.l.estado.fase == 7), self.v.e); self.assertIn('FALHA.', self.j.registro.GetValue())
    def test_ligada_sem_corrente(self):
        self.pulsa(); self.clica(self.j.canais[0][2][0]); self.anda(0.4); self.assertEqual(self.j.fase.GetLabel(), 'LIGADA, corrente em zero')
    def test_outra_placa_com_energia(self):
        j = self.j; self.abre(); j.l.usa_chave('FES1:' + 'B' * 32); self.anda(0.6); self.assertEqual(j.fase.GetLabel(), 'OUTRA PLACA'); j.l.estado = lg.replace(j.l.estado, fase=5); j.mostra(); self.assertIn('COM ENERGIA', j.fase.GetLabel())
    def test_arquivo_aberto_com_energia(self):
        """O celular liga a placa com a escolha de arquivo aberta: ela se fecha, e o PARAR TUDO volta a valer."""
        j = self.j; self.abre(); self.anda(0.6); m = j.l._novo; ligou = []
        def novo(e): m(lg.replace(e, fase=5) if ligou else e)
        j.l._novo = novo; wx.CallLater(1500, lambda: ligou.append(1)); self.c.relogio = time.monotonic(); j.relogio.Start(20); t = time.monotonic(); l = wx.GUIEventLoop(); dono = wx.EventLoopActivator(l); r = j.abre_arquivo('Teste', '*.*'); del dono; j.relogio.Stop(); self.c.relogio = None
        self.assertEqual((r, j.dialogo), ((None, None), None)); self.assertTrue(ligou); self.assertLess(time.monotonic() - t, 6)
        self.anda(0.3); self.assertFalse(j.b_chave.IsEnabled() or j.b_seq.IsEnabled())
    def test_celular_no_comando(self):
        """Com o celular no comando e a placa ainda parada, não se abre arquivo: ele pode ligar a qualquer hora."""
        j = self.j; self.abre(); self.anda(0.6); self.assertTrue(j.b_chave.IsEnabled()); j.l.quem = 1; j.mostra(); self.assertFalse(j.b_chave.IsEnabled() or j.b_seq.IsEnabled())
    def test_defeito_cala(self):
        self.pulsa(); self.c.saiu.clear(); self.j.mostra = lambda: 1 / 0; self.j.tique(None); self.assertIn('DEFEITO', self.j.parar.GetLabel()); self.assertIn(q.PARAR, self.c.saiu); del self.j.mostra
        self.j.mostra(); self.clica(self.j.parar); self.assertIn('DEFEITO', self.j.parar.GetLabel(), 'o aviso sumiu'); self.assertNotIn('PULSOS', self.j.fase.GetLabel()); foto(self.j, '6-defeito'); self.j.Close(); wx.SafeYield(); self.assertFalse(self.j, 'não fecha'); self.j = None; self.v.anda(1700); self.parada()
    def test_sequencia(self):
        j = self.j; self.comanda(); self.faz_teste()
        self.escolhe('canais 1 2\nduracao 60\ncorrente 1 2\nespera 1\ncorrente 1 4\ncorrente 2 1,5\nespera 3\n', 'dois-canais.txt'); self.clica(j.b_seq)
        self.assertIn('até 4,0 mA', j.d_seq); self.assertTrue(j.inclui[1].GetValue() and not j.campos['fase'].IsEnabled()); self.assertEqual(self.v.e['fase'], '1', 'abrir o arquivo não arma')
        for vez in (1, 2):
            self.assertTrue(self.anda(8, lambda: j.ok_carga.IsEnabled())); self.marca(j.ok_carga); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_garra); self.clica(j.b_arma); self.assertTrue(self.anda(6, lambda: j.l.estado and j.l.estado.canais[1].pedida == 150)); vez == 1 and foto(j, '5-sequencia')
            if vez == 1: self.assertTrue(self.anda(6, lambda: j.seq is None)); self.assertIn('fim da sequência', j.registro.GetValue())
            else: self.clica(j.canais[0][2][1]); self.assertIn('mexeu na corrente', j.seq.fim)
            self.anda(0.3); self.parada(); self.anda(4); self.parada()
    def test_por_toque(self):
        """Só sai pulso depois do clique em um canal; o "+" só acende durante a contração; no descanso o botão diz quanto falta."""
        j = self.j; self.comanda(); self.faz_teste(); j.toque.SetValue(True); j.inclui[1].SetValue(True); j.inicio[1].SetValue('1,5')
        for n, x in (('ligado', '6'), ('repouso', '3'), ('subida', '1'), ('descida', '1'), ('duracao', '120')): j.campos[n].SetValue(x)
        self.arma_e_inicia(); self.assertIn('por toque', j.registro.GetValue()); mais = [j.canais[i][2][2] for i in (0, 1)]; pulsos = lambda: [int(x) for x in self.v.e['pulsos'].split(',')]
        p = pulsos(); self.anda(5); self.assertEqual(pulsos(), p); self.assertFalse(mais[0].IsEnabled() or j.b_solta.IsEnabled() or j.b_toque[2].IsEnabled()); self.assertTrue(j.b_todos.IsEnabled()); foto(j, '7-por-toque-pronto')
        self.clica(j.b_toque[0]); self.assertFalse(j.b_toque[0].IsEnabled(), 'um clique, uma contração'); self.assertTrue(self.anda(1, mais[0].IsEnabled)); self.assertFalse(mais[1].IsEnabled())
        for _ in range(4): self.assertTrue(self.anda(1, mais[0].IsEnabled)); self.clica(mais[0])
        self.anda(0.6); self.assertEqual((j.canais[0][0].GetLabel(), j.b_toque[0].GetLabel(), j.fase.GetLabel()), ('2,5 mA', 'Contraindo', 'COM PULSOS')); self.assertGreater(pulsos()[0], p[0]); foto(j, '8-por-toque-contraindo')
        self.clica(j.b_solta); self.assertTrue(self.anda(1.6, lambda: j.fase.GetLabel() == 'LIGADA, nenhum canal contraindo')); self.assertRegex(j.b_toque[0].GetLabel(), r'^Canal 1: [23] s$'); self.assertFalse(mais[0].IsEnabled() or j.b_todos.IsEnabled()); self.assertTrue(j.b_toque[1].IsEnabled(), 'o descanso é de cada canal')
        foto(j, '9-por-toque-descanso'); self.assertTrue(self.anda(5, j.b_todos.IsEnabled)); p = pulsos(); self.clica(j.b_todos); self.assertTrue(self.anda(2, mais[1].IsEnabled), 'o canal 2 começa 1,5 s depois'); self.clica(mais[1]); self.anda(1); q_ = pulsos(); self.assertTrue(q_[0] > p[0] and q_[1] > p[1])
        self.anda(12); p = pulsos(); self.anda(8); self.assertEqual(pulsos(), p, 'não repete sozinho')
        # o canal 1 descansa com mais de 2 mA guardados e o 2, em zero, é o único que contrai: não sai nada, e a tela diz isso
        self.clica(j.canais[1][2][0]); self.anda(0.3); self.clica(j.b_toque[1]); self.assertTrue(self.anda(3, lambda: j.l.estado.canais[1].ligado)); self.anda(0.3); self.assertRegex(j.canais[0][0].GetLabel(), r'^2,\d+ mA$'); self.assertEqual((j.fase.GetLabel(), pulsos()), ('LIGADA, corrente em zero', p)); self.clica(mais[1]); self.assertTrue(self.anda(1, lambda: j.fase.GetLabel() == 'COM PULSOS'))
        self.clica(j.parar); self.anda(0.4); self.parada(); self.assertFalse(any(b.IsEnabled() for b in (*j.b_toque, j.b_todos, j.b_solta)))
        for b in (*j.b_toque, j.b_todos, j.b_solta):
            for t in (('Contraindo', 'Canal 3: 255 s') if b in j.b_toque else (b.GetLabel(),)): self.assertLessEqual(b.GetTextExtent(t).width + j.FromDIP(12), b.GetSize().width, t)
    def test_toque_segurado(self):
        """Enter preso no botão do canal: uma contração só, e a repetição cai no PARAR TUDO."""
        j = self.j; self.comanda(); self.faz_teste(); j.toque.SetValue(True); j.campos['ligado'].SetValue('3'); j.campos['repouso'].SetValue('1'); self.arma_e_inicia(); self.anda(0.3); j.b_toque[0].SetFocus(); self.c.saiu.clear(); self.tecla(wx.WXK_RETURN, 40); self.assertEqual(self.c.saiu.count(q.DISPARAR), 1); self.parada()
    def test_sequencia_por_toque_na_tela(self):
        j = self.j; self.comanda(); self.faz_teste(); self.escolhe('modo toque\ncanais 1 2\ninicio 2 0,5\nligado 5\nrepouso 1\nsubida 1\ndescida 1\nduracao 60\ntoque 1 2\nespera 1\ncorrente 1 2\nespera 9\n'); self.clica(j.b_seq); self.assertTrue(j.toque.GetValue()); self.assertEqual([x.GetValue() for x in j.inicio], ['0', '0,5', '0'])
        self.confirma(); self.clica(j.b_arma); self.assertTrue(self.anda(8, lambda: j.l.estado and j.l.estado.canais[0].pedida == 200)); self.assertTrue(self.anda(12, lambda: j.seq is None)); self.assertIn('fim da sequência', j.registro.GetValue()); self.anda(0.3); self.parada()
    def test_sequencia_mudou_no_disco(self):
        """Roda só o que está na tela: arquivo corrigido depois de aberto mostra os valores novos e pede a confirmação de novo."""
        j = self.j; self.comanda(); self.faz_teste(); c = self.escolhe('corrente 1 2\ncorrente 1 4\nespera 2\n'); self.clica(j.b_seq); self.assertIn('3 passos, até 4,0 mA pedidos, 2 s', j.d_seq); n = self.v.e['armadas']
        def recusa(aviso): self.confirma(); self.clica(j.b_arma); self.anda(0.5); self.assertEqual((self.v.e['armadas'], self.v.e['ilhas'], j.seq), (n, '0', None)); self.assertIn(aviso, j.registro.GetValue().split('\n')[-1]); self.assertFalse(j.b_arma.IsEnabled() or j.ok_carga.GetValue() or j.ok_garra.GetValue())
        self.escolhe('corrente 1 1\nespera 2,5\n'); recusa('mudou depois de aberto'); self.assertIn('2 passos, até 1,0 mA pedidos, 2,5 s', j.d_seq)
        self.escolhe('corente 1 2\n'); recusa('não conheço "corente"'); os.remove(c); recusa('não consegui reler'); self.assertIn('até 1,0 mA', j.d_seq)
        self.escolhe('corrente 1 1\nespera 2,5\n'); self.confirma(); self.clica(j.b_arma); maior = [0]
        def olha(): maior[0] = max(maior[0], int(self.v.e['alvo'].split(',')[0])); return j.seq is None
        self.assertTrue(self.anda(12, olha)); self.assertEqual(maior[0], 1000); self.assertIn('fim da sequência', j.registro.GetValue())
    def test_porta_nao_vem_escolhida(self):
        """A porta que sobra na lista pode ser de outro aparelho: só abre a que a pessoa escolheu."""
        j, c = self.j, self.c; self.assertIn('Escolha a porta', j.escolha.GetStringSelection())
        def nada(): n = len(c.abertas); self.clica(j.b_porta); self.anda(0.2); self.assertIsNone(j.porta); self.assertEqual((len(c.abertas), c.saiu), (n, [])); self.assertIn('Escolha na lista', j.registro.GetValue().split('\n')[-1])
        nada(); j.escolha.SetStringSelection('COM7'); c.lista = ['COM3', 'COM7', 'COM9']; j.lista_portas(); self.assertEqual(j.escolha.GetStringSelection(), 'COM7', 'a escolha da pessoa fica'); self.clica(j.b_porta); self.assertEqual(c.abertas, ['COM7']); self.anda(0.5); c.cai = True; self.anda(0.1); self.assertIsNone(j.porta); c.cai = False; c.saiu.clear()
        c.lista = ['COM3']; j.lista_portas(); nada(); c.lista = []; j.lista_portas(); self.assertIn('Nenhuma porta', j.escolha.GetStringSelection()); nada(); c.lista = ['COM3', 'COM7']; j.lista_portas(); nada()
    def test_fechar_com_sequencia_e_cabo_caindo(self):
        """O PARAR que o X manda é o que descobre que o cabo caiu: com a sequência viva também não fecha sem confirmação."""
        j = self.j; self.comanda(); self.faz_teste(); self.escolhe('corrente 1 2\nespera 50\n'); self.clica(j.b_seq); self.confirma(); self.clica(j.b_arma); self.assertTrue(self.anda(6, lambda: j.l.estado and j.l.estado.canais[0].pedida == 200))
        self.c.nega = True; j.Close(); wx.SafeYield(); self.assertTrue(j, 'fechou com pulsos na placa'); self.anda(0.1); self.assertIn('Não fechei', j.registro.GetValue()); self.v.anda(1700); self.parada(); j.Close(); wx.SafeYield(); self.assertFalse(j); self.j = None
    def test_programa_de_estudo(self):
        """Escolhe pela janela de verdade: os valores do estudo vão para o ensaio, e o título diz de onde vieram enquanto ninguém mexe neles."""
        j = self.j; self.comanda(); self.faz_teste(); d = []
        def faz(codigo, etapa=0, fase=0, sai=wx.ID_OK):
            def age():
                x = j.dialogo; d.append(x); x.arvore.SelectItem(x.itens[codigo]); x.c_etapa.GetCount() and x.c_etapa.SetSelection(etapa); f = programas.fases(x.programa)
                if len(f) > 1: x.acende(); d.append(x.usar.IsEnabled()); x.c_fase.SetSelection(fase); x.acende()
                foto(x, f'10-programa-{codigo}'); d.append((x.programa['codigo'], x.usar.IsEnabled())); x.EndModal(sai)
            wx.CallLater(200, age); d.clear(); self.clica(j.b_prog); self.assertIsNone(j.dialogo); return d[1:]
        self.assertEqual(faz('stowe', fase=1), [False, ('stowe', True)], 'sem dizer como usar os 300 µs não dá para seguir')
        self.assertEqual({n: x.GetValue() for n, x in j.campos.items()}, dict(frequencia='40', fase='150', intervalo='80', duracao='300', ligado='6', repouso='50', subida='2', descida='2'))
        self.assertEqual([x.GetValue() for x in (*j.inclui, *j.inicio, j.toque)], [True, True, False, '0', '30', '0', False]); j.mostra(); titulo = lambda: j.t_ensaio.GetLabel().replace('\n', ' '); self.assertEqual(titulo(), 'Extensores e flexores alternados'); foto(j, '11-com-programa')
        j.campos['duracao'].SetValue('60'); j.mostra(); self.assertIn('Extensores', titulo(), 'a duração do ensaio é do PC'); self.assertIn('O intervalo de 80 µs é o menor da placa; o estudo não o informa.', j.registro.GetValue()); j.campos['intervalo'].SetValue('100'); j.mostra(); self.assertIn('Extensores', titulo(), 'o intervalo é da placa'); j.campos['intervalo'].SetValue('80'); [(j.campos['frequencia'].SetValue(x), j.mostra(), self.assertEqual('Extensores' in titulo(), fica, x)) for x, fica in (('40,0', True), (' 40.0 ', True), ('41', False), ('4x', False), ('40', True))]; j.campos['repouso'].SetValue('20'); j.mostra(); self.assertIn('não são mais os do estudo', titulo()); j.campos['repouso'].SetValue('50'); j.mostra(); self.assertIn('Extensores', titulo())
        j.campos['frequencia'].SetValue('40,0'); j.campos['fase'].SetValue('150,0'); self.arma_e_inicia(); self.assertIn('Armar: 40 Hz, fase de 150 µs', j.registro.GetValue()); self.assertFalse(j.b_prog.IsEnabled(), 'com energia não se abre nada por cima'); self.clica(j.parar); self.anda(0.4); self.parada(); j.campos['frequencia'].SetValue('40'); j.campos['fase'].SetValue('150')
        n = self.v.e['armadas']; j.campos['frequencia'].SetValue('40,5'); self.confirma(); self.clica(j.b_arma); self.anda(0.4); self.assertIn('Não entendi "40,5" em Frequência (Hz).', j.registro.GetValue().split('\n')[-1]); self.assertEqual(self.v.e['armadas'], n); j.campos['frequencia'].SetValue('40'); j.mostra()
        antes = j.valores(); self.assertEqual(faz('huang', fase=1, sai=wx.ID_CANCEL)[-1], ('huang', True)); self.assertEqual(j.valores(), antes, 'cancelar não muda nada')
        faz('wilson', etapa=1, fase=2); self.assertEqual([j.campos[n].GetValue() for n in ('frequencia', 'fase', 'ligado', 'repouso', 'subida')], ['', '300', '', '15', '']); self.assertIn('Falta digitar: Frequência (Hz), Subida (s) e Descida (s). O ligado firme sai sozinho: é o que as rampas deixam dos 5 s.', j.registro.GetValue())
        n = self.v.e['armadas']; self.confirma(); self.clica(j.b_arma); self.anda(0.4); self.assertIn('Falta digitar Frequência (Hz).', j.registro.GetValue().split('\n')[-1]); self.assertEqual(self.v.e['armadas'], n)
        for c, v in (('frequencia', '30'), ('subida', '1'), ('descida', '1')): j.campos[c].SetValue(v)
        j.mostra(); self.assertEqual(j.campos['ligado'].GetValue(), '3'); self.assertIn('Extensão com descanso decrescente, descanso 15 s', titulo()); self.arma_e_inicia(); self.clica(j.parar); self.anda(0.4); self.parada()
    def test_ligado_firme_sozinho(self):
        """O estudo diz a contração inteira e não as rampas: o ligado firme é o que elas deixam. Quem escreve outro valor fica com ele, mas o ensaio perde o nome do estudo."""
        j = self.j; b = programas.Biblioteca(); um = lambda c: next(p for p in b.programas if p['codigo'] == c); firme = j.campos['ligado']; titulo = lambda: j.t_ensaio.GetLabel().replace('\n', ' ')
        def poe(**k): [j.campos[n].SetValue(v) for n, v in k.items()]; j.mostra(); return firme.GetValue(), 'não são mais' not in titulo()
        self.assertIn('copie os de um estudo', titulo()); j.poe_programa(um('huang'), 0, 200)
        for k, quer in ((dict(), ('', True)), (dict(subida='1'), ('', True)), (dict(descida='1'), ('8', True)), (dict(descida='2,5'), ('6,5', True)), (dict(descida='x'), ('', True)), (dict(descida='0'), ('9', True)), (dict(subida='6', descida='5'), ('', True)), (dict(subida='1', descida='1'), ('8', True)),
                        (dict(ligado='10'), ('10', False)), (dict(subida='2'), ('10', False)), (dict(ligado='7'), ('7', True)), (dict(subida='1'), ('7', False)), (dict(ligado=''), ('8', True))): self.assertEqual(poe(**k), quer, k)
        firme.SetFocus(); self.assertTrue(firme.HasFocus()); self.assertEqual(poe(ligado='')[0], '', 'não escreve por cima de quem apagou para digitar'); j.parar.SetFocus(); self.assertEqual(poe()[0], '8')
        j.poe_programa(um('ramirez'), 0, None); self.assertIn('O ligado firme é sem as rampas: de 2 a 3 s.', j.registro.GetValue())      # o que o estudo dá em dois extremos
        for k, quer in ((dict(), ('', True)), (dict(ligado='4'), ('4', False)), (dict(ligado='3'), ('3', True)), (dict(ligado='2'), ('2', True)), (dict(ligado='1'), ('1', False)), (dict(ligado='2', fase='149'), ('2', False)), (dict(fase='150'), ('2', True)), (dict(fase='500'), ('2', True))): self.assertEqual(poe(**k), quer, k)
        j.poe_programa(um('nussbaum'), 0, 150); self.assertEqual([poe(frequencia=x)[1] for x in ('29', '30', '40', '41')], [False, True, True, False])
        for p in b.programas:
            for i in range(max(1, len(p.get('etapas', [])))):
                for f in programas.fases(p) or [None]: j.poe_programa(p, i, f); j.mostra(); self.assertEqual(titulo(), programas.nome(p, i)); self.assertLessEqual(len(j.t_ensaio.GetLabel().split('\n')), 2)
    def test_tela_baixa(self):
        """Num notebook a janela cabe na tela: o meio rola, e parar, o estado e o registro ficam sempre à vista."""
        j = self.j; tela = wx.Display(0).GetClientArea(); self.assertLessEqual(j.GetSize().height, tela.height); D = j.FromDIP; fixos = (j.parar, j.fase, j.sobre, j.registro)
        def dentro(x, de): r = wx.Rect(de.ScreenToClient(x.GetScreenPosition()), x.GetSize()); return wx.Rect(de.GetClientSize()).Contains(r)
        def altura(a): j.SetClientSize((j.GetClientSize().width, a)); wx.SafeYield(j); j.mostra(); return j.meio.HasScrollbar(wx.VERTICAL)
        j.SetMinSize((-1, -1)); cheia = j.alto + j.resto
        for a in (cheia + D(200), cheia, cheia - D(60), D(816 - 31), D(672 - 31), D(520 - 31)):
            rola = altura(a); self.assertEqual(rola, a < cheia, a)
            for x in fixos: self.assertTrue(dentro(x, j), (a, x.GetLabel() or 'registro'))
            self.assertGreaterEqual(j.registro.GetSize().height, D(80)); self.assertLessEqual(j.meio.GetVirtualSize().width, j.meio.GetClientSize().width, 'cortado na direita'); j.meio.Scroll(0, 0); self.assertTrue(dentro(j.escolha, j.meio)); j.meio.Scroll(0, 9999); self.assertTrue(dentro(j.t_numeros, j.meio), a); self.assertTrue(dentro(j.t_seq, j.meio), a)
            foto(j, f'15-tela-{a}')
        j.meio.Scroll(0, 0); j.escolha.SetStringSelection('COM3'); antes = j.meio.GetViewStart()[1]; u.SendMessageW(j.escolha.GetHandle(), 0x020A, (-120 & 0xffff) << 16, 0); wx.SafeYield(j)      # WM_MOUSEWHEEL
        self.assertEqual(j.escolha.GetStringSelection(), 'COM3', 'a roda trocou a porta'); self.assertGreater(j.meio.GetViewStart()[1], antes); j.meio.Scroll(0, 0)
        def gira(k): [u.SendMessageW(j.escolha.GetHandle(), 0x020A, (k & 0xffff) << 16, 0) for _ in range(8)]; wx.SafeYield(j); return j.meio.GetViewStart()[1]
        self.assertGreater(gira(-30), 2, 'touchpad: pedaços pequenos de giro também rolam'); self.assertEqual((gira(30), j.escolha.GetStringSelection()), (0, 'COM3'))
    def test_teclado_sempre_a_vista(self):
        """Numa tela baixa a tecla Tab não leva a campo nem a botão que não se vê. E o clique num botão cortado na borda vale: a tela não anda embaixo dele."""
        j = self.j; m = j.meio; pai = lambda x: x and (x is m or pai(x.GetParent())); baixa = lambda: (j.SetMinSize((-1, -1)), j.SetClientSize((j.GetClientSize().width, j.FromDIP(489))), wx.SafeYield(j), m.Scroll(0, 0)); topo = lambda x: m.ScreenToClient(x.GetScreenPosition()).y
        def volta(quer):
            vistos = []                                      # uma caixa sem nada aceso também recebe o teclado, e nela nenhuma tecla faz nada
            for _ in range(60):
                self.tecla(wx.WXK_TAB); x = wx.Window.FindFocus()
                if x in vistos[1:2]: break
                vistos.append(x)
                if pai(x) and type(x) is not wx.Panel: self.assertTrue(0 <= topo(x) and topo(x) + x.GetSize().height <= m.GetClientSize().height, (type(x).__name__, x.GetLabel(), topo(x), m.GetClientSize().height))
            self.assertEqual([x.GetLabel() for x in quer if x not in vistos], [])
        baixa(); self.assertTrue(m.HasScrollbar(wx.VERTICAL)); j.parar.SetFocus(); volta((*j.campos.values(), *j.inclui, *j.inicio, j.toque, j.b_seq, j.b_prog, j.escolha)); self.pronta(); baixa(); j.parar.SetFocus(); volta([j.canais[i][2][2] for i in (0, 1)])
        def aperta(sim): t = (ctypes.c_ubyte * 256)(); u.GetKeyboardState(t); t[1] = 0x80 * sim; u.SetKeyboardState(t)      # o botão do mouse, como o Windows o conta a esta linha de execução
        self.addCleanup(aperta, 0); zera, mais = j.canais[0][2][0], j.canais[0][2][2]; self.clica(mais); self.anda(0.6); self.assertEqual(self.alvo(), 100); j.parar.SetFocus(); passo = m.GetScrollPixelsPerUnit()[1]; m.Scroll(0, 0); m.Scroll(0, (topo(zera) + zera.GetSize().height // 2) // passo); y = topo(zera); self.assertTrue(-zera.GetSize().height < y < 0, y)
        aperta(1); u.SendMessageW(zera.GetHandle(), 0x201, 1, (zera.GetSize().height - 3) << 16 | 20); self.assertEqual(topo(zera), y, 'a tela andou no meio do clique'); aperta(0); u.SendMessageW(zera.GetHandle(), 0x202, 0, (zera.GetSize().height - 3) << 16 | 20); self.anda(0.4); self.assertEqual(self.alvo(), 0); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_escolha_diz_o_que_falta(self):
        """O botão de usar só acende com a duração do pulso resolvida, e a janela diz por que ele está apagado."""
        b = programas.Biblioteca(); d = escolha.Escolha(self.j, b); self.addCleanup(d.Destroy); d.Show()
        for p in b.programas:
            d.arvore.SelectItem(d.itens[p['codigo']]); f = programas.fases(p); t = d.t_fase.GetLabel(); self.assertEqual((d.usar.IsEnabled(), 'Falta escolher' in t), (len(f) < 2, len(f) > 1), p['codigo']); self.assertLessEqual(d.t_fase.GetTextExtent(t).width, d.t_fase.GetSize().width, t)
            if len(f) > 1: d.c_fase.SetSelection(1); d.acende(); self.assertTrue(d.usar.IsEnabled()); self.assertEqual(d.t_fase.GetLabel(), '')
        for g in b.grupos: d.mostra(g); self.assertFalse(d.usar.IsEnabled()); self.assertIn('Escolha na lista um dos programas', d.texto.GetValue())
        self.assertIn(b.palavras, d.texto.GetValue())
    def test_movimentos_do_programa(self):
        """Programa com movimentos: cada botão contrai os canais do movimento dele, um movimento solta o outro, e nada muda de lugar."""
        j = self.j; self.comanda(); self.faz_teste(); b = programas.Biblioteca(); um = lambda c: next(p for p in b.programas if p['codigo'] == c); nomes = lambda: [x.GetLabel() if x.IsShown() else None for x in j.b_toque]; lugar = lambda: [x.GetPosition().Get() for x in (*j.b_toque, j.b_todos, j.b_solta)]
        self.assertEqual(nomes(), ['Canal 1', 'Canal 2', 'Canal 3']); antes = lugar(); j.poe_programa(um('ramirez'), 0, None); j.mostra(); self.assertEqual(nomes(), ['Abrir', 'Pegar', None]); self.assertEqual([x.GetValue() for x in j.inicio], ['0', '0,5', '0'])
        for c, v in (('fase', '300'), ('ligado', '4'), ('repouso', '2')): j.campos[c].SetValue(v)
        self.arma_e_inicia(); self.anda(0.3); foto(j, '13-movimentos-pronto'); self.assertFalse(j.b_todos.IsEnabled(), 'abrir e pegar ao mesmo tempo não é movimento'); self.assertTrue(j.b_toque[0].IsEnabled() and j.b_toque[1].IsEnabled()); mais = [j.canais[i][2][2] for i in range(3)]; ligados = lambda: [k.ligado for k in j.l.estado.canais]
        self.clica(j.b_toque[0]); self.assertTrue(self.anda(1.5, lambda: ligados() == [True, True, False])); self.assertEqual(nomes(), ['Contraindo', 'Pegar', None]); self.assertFalse(j.b_toque[0].IsEnabled()); self.assertTrue(self.anda(1, lambda: mais[0].IsEnabled() and mais[1].IsEnabled())); self.assertFalse(mais[2].IsEnabled())
        self.clica(mais[0]); self.anda(0.2); foto(j, '14-movimentos-abrindo'); self.clica(j.b_toque[1]); self.assertTrue(self.anda(3, lambda: ligados() == [False, False, True])); self.assertRegex(nomes()[0], r'^Abrir: [12] s$'); self.assertEqual(nomes()[1], 'Contraindo'); self.assertEqual(lugar(), antes)
        self.clica(j.parar); self.anda(0.4); self.parada(); self.assertFalse(any(x.IsEnabled() for x in (*j.b_toque, j.b_todos, j.b_solta)))
        j.inclui[1].SetValue(False); j.mostra(); self.assertEqual(nomes(), ['Canal 1', 'Canal 2', 'Canal 3'], 'mudou os canais: um botão por canal'); j.inclui[1].SetValue(True); j.mostra(); self.assertEqual(nomes(), ['Abrir', 'Pegar', None])
        self.escolhe('modo toque\ncanais 1 2\nligado 5\nrepouso 1\nduracao 60\ntoque 1\nespera 1\n'); self.clica(j.b_seq); self.assertEqual(nomes(), ['Canal 1', 'Canal 2', 'Canal 3'], 'na sequência quem manda é o arquivo'); self.clica(j.b_seq); self.assertEqual(nomes(), ['Canal 1', 'Canal 2', 'Canal 3'], 'tirada a sequência, os valores são os dela, e não os do estudo de antes'); self.assertIn('copie os de um estudo', j.t_ensaio.GetLabel().replace('\n', ' '))
        for c, visto in (('leguillou', ['Abrir', None, None]), ('stowe', ['Canal 1', 'Canal 2', 'Canal 3'])): j.poe_programa(um(c), 0, None); j.mostra(); self.assertEqual(nomes(), visto)
        for x in j.b_toque:
            for t in (f'{m}: 255 s' for p in b.programas for m in p.get('movimentos', [])): self.assertLessEqual(x.GetTextExtent(t).width + j.FromDIP(12), x.GetSize().width, t)
        self.assertEqual(lugar(), antes)
    def test_energia_fecha_os_programas(self):
        """O celular liga a placa com a lista de programas aberta: ela se fecha, e o PARAR TUDO volta a valer."""
        j = self.j; self.abre(); self.anda(0.6); m = j.l._novo; ligou = []; antes = j.valores()
        def novo(e): m(lg.replace(e, fase=5) if ligou else e)
        j.l._novo = novo; wx.CallLater(800, lambda: ligou.append(1)); self.c.relogio = time.monotonic(); j.relogio.Start(20); t = time.monotonic(); l = wx.GUIEventLoop(); dono = wx.EventLoopActivator(l); j.escolhe_programa(); del dono; j.relogio.Stop(); self.c.relogio = None
        self.assertTrue(ligou); self.assertIsNone(j.dialogo); self.assertLess(time.monotonic() - t, 6); self.assertEqual(j.valores(), antes); self.assertFalse(j.defeito); self.anda(0.3); self.assertFalse(j.b_prog.IsEnabled() or j.b_seq.IsEnabled())
    def test_programas_na_tela(self):
        """Todos os programas: o texto traz as ressalvas, o desenho tem os eletrodos nas cores dos canais, e nas duas mãos."""
        b = programas.Biblioteca(); d = escolha.Escolha(self.j, b); self.addCleanup(d.Destroy); d.Show(); self.assertEqual(set(d.itens), {p['codigo'] for p in b.programas}); self.assertIn('Nunca com uma pessoa', d.GetChildren()[0].GetLabel())
        for p in b.programas:
            d.arvore.SelectItem(d.itens[p['codigo']]); t = d.texto.GetValue()
            for x in (p['nome'], p['para'], p['resultado'], p['link'], p.get('observacao', ''), 'não o ponto certo para cada pessoa'): self.assertIn(x, t)
            for lado in (False, True):
                L, A = d.desenho.GetClientSize(); m = wx.Bitmap(L, A); dc = wx.MemoryDC(m); dc.SetBackground(wx.WHITE_BRUSH); dc.Clear(); g = wx.GraphicsContext.Create(dc); escolha.desenha(g, L, A, b.braco, p['eletrodos'], lado); g.Flush(); dc.SelectObject(wx.NullBitmap); im = m.ConvertToImage(); dados = bytes(im.GetData()); cores = {dados[i:i + 3] for i in range(0, len(dados), 3)}
                for c in {q_['canal'] for q_ in p['eletrodos']['pontos']}: cor = wx.Colour(escolha.CORES[c - 1]); self.assertIn(bytes((cor.Red(), cor.Green(), cor.Blue())), cores, (p['codigo'], c))
            foto(d, f'12-lista-{p["codigo"]}')
        for g in b.grupos:
            if g.get('resumo'): d.mostra(g); self.assertIn(g['resumo'], d.texto.GetValue()); self.assertFalse(d.usar.IsEnabled())
    def test_desenho_no_lado_certo(self):
        """Mão direita vista pelas costas: o polegar fica à esquerda. Pela palma, ou na mão esquerda, o contrário. E cada eletrodo cai onde o arquivo manda."""
        b = programas.Biblioteca(); L, A = 470, 545; n = [x for _, v in programas.traco(b.braco['contorno']) for x in v]; px, py = min(zip(n[::2], n[1::2]))      # a ponta do polegar
        for p in b.programas:
            faces = [f for f in ('dorso', 'palma') if any(x['face'] == f for x in p['eletrodos']['pontos'])]; l = 232 * len(faces)
            for esquerda in (False, True):
                m = wx.Bitmap(l, A); dc = wx.MemoryDC(m); dc.SetBackground(wx.WHITE_BRUSH); dc.Clear(); g = wx.GraphicsContext.Create(dc); escolha.desenha(g, l, A, b.braco, p['eletrodos'], esquerda); g.Flush(); dc.SelectObject(wx.NullBitmap); im = m.ConvertToImage(); cor = lambda x, y: (im.GetRed(round(x), round(y)), im.GetGreen(round(x), round(y)), im.GetBlue(round(x), round(y)))
                for i, face in enumerate(faces):
                    lado = {('dorso', False): 1, ('palma', False): -1, ('dorso', True): -1, ('palma', True): 1}[face, esquerda]; meio = 232 * i + 92; self.assertNotEqual(cor(meio + lado * (px + 6), 40 + py), (255, 255, 255), (p['codigo'], face, esquerda)); self.assertEqual(cor(meio - lado * (px + 6), 40 + py), (255, 255, 255)) if 0 < meio - lado * (px + 6) - 232 * i < 232 else None
                    for x in p['eletrodos']['pontos']:
                        if x['face'] == face: k = wx.Colour(escolha.CORES[x['canal'] - 1]); c = cor(meio + lado * x['x'], 40 + x['y'] + .36 * x.get('mm', 50)); self.assertLess(max(abs(a - q_) for a, q_ in zip(c, (k.Red(), k.Green(), k.Blue()))), 70, (p['codigo'], x['lugar'], esquerda, c))
    def test_programas_estragados(self):
        """Falta um campo, ou ele veio errado: a janela diz que não leu os programas, e o resto continua."""
        import json; certo = programas.PASTA; self.addCleanup(lambda: setattr(programas, 'PASTA', certo)); programas.PASTA = self.pasta; j = self.j
        def le(n):
            with open(os.path.join(certo, n), encoding='utf-8') as f: return json.load(f)
        def escreve(n, t):
            with open(os.path.join(self.pasta, n), 'w', encoding='utf-8') as f: f.write(t)
        def grava(d, b): escreve('programas.json', json.dumps(d)); escreve('braco.json', json.dumps(b))
        j.pergunta = lambda d: False                         # se a lista abrisse, o teste ficaria preso nela
        def tira(x, *onde): [x := x[k] for k in onde[:-1]]; del x[onde[-1]]
        def poe(x, v, *onde): [x := x[k] for k in onde[:-1]]; x[onde[-1]] = v
        P = 'programas'; casos = [lambda d, b, k=k: tira(d, P, 3, k) for k in ('nome', 'para', 'dose', 'resultado', 'onde', 'fonte', 'link', 'grupo', 'valores', 'eletrodos')] + [lambda d, b, k=k: tira(d, k) for k in ('grupos', 'precisao', 'palavras', P, 'formato')] + [lambda d, b, k=k: tira(b, k) for k in ('caixa', 'contorno', 'dorso', 'palma')]
        casos += [lambda d, b: d[P].clear(), lambda d, b: tira(d, P, 0, 'etapas', 1, 'nome'), lambda d, b: tira(d, P, 0, 'etapas', 1, 'muda'), lambda d, b: poe(d, 'x', P, 2, 'valores', 'hz'), lambda d, b: poe(d, [], P, 2, 'valores', 'canais'), lambda d, b: poe(d, 4, P, 2, 'valores', 'canais', 0, 'canal'), lambda d, b: poe(d, 'nada', P, 2, 'grupo'), lambda d, b: poe(d, None, P, 5, 'dose'), lambda d, b: poe(d, 7, P, 5, 'eletrodos', 'pontos', 0, 'canal'), lambda d, b: poe(d, 'lado', P, 5, 'eletrodos', 'pontos', 0, 'face'), lambda d, b: poe(d, 2, 'formato')]
        um = lambda d, c: next(p for p in d[P] if p['codigo'] == c); canal = lambda d: um(d, 'stowe')['valores']['canais'][1]
        def corta(d, b): t = b['contorno'].split(' '); b['contorno'] = ' '.join(t[:-2] + t[-1:])
        casos += [corta, lambda d, b: b['dorso'].append('M 1 2 L 3 4'), *(lambda d, b, v=v: um(d, 'cauraugh')['valores'].update(toque=v) for v in (None, 'sim', 1)), lambda d, b: um(d, 'nussbaum')['faixas'].update(hz=[30, 35, 40]), *(lambda d, b, v=v: canal(d).update(inicio=v) for v in (None, '', True)), lambda d, b: canal(d).update(botao='1'), *(lambda d, b, v=v: um(d, 'ramirez').update(movimentos=['Abrir', v]) for v in (None, 7)), lambda d, b: um(d, 'stowe')['valores'].update(hz=True), lambda d, b: um(d, 'stowe').update(por_fase='sim'), lambda d, b: um(d, 'stowe').update(fase_us='300'), lambda d, b: um(d, 'stowe').update(codigo=['stowe']), lambda d, b: um(d, 'stowe')['eletrodos'].update(linha=['nada', 'cotovelo'])]
        for i, f in enumerate(casos): d, b = le('programas.json'), le('braco.json'); f(d, b); grava(d, b); self.clica(j.b_prog); self.assertIn('Não consegui ler os programas', j.registro.GetValue().split('\n')[-1], i); self.assertIsNone(j.dialogo); self.assertFalse(j.defeito); j.registro.Clear()
        grava(le('programas.json'), le('braco.json')); self.clica(j.b_prog); self.assertEqual(j.registro.GetValue(), '', 'o arquivo certo passa')
        for t in ('', '[]', '7', '{"formato":1}', 'null'): escreve('programas.json', t); self.clica(j.b_prog); self.assertIn('Não consegui ler os programas', j.registro.GetValue().split('\n')[-1], t); self.assertFalse(j.defeito)
        self.comanda()
    def test_erro_dentro_da_lista(self):
        """Um erro na lista de programas, ao montar, ao desenhar ou ao escolher, fecha só a lista: a janela que para a placa continua valendo."""
        j = self.j; self.comanda(); self.faz_teste(); antes = j.valores()
        def quebra(*a, **k): raise KeyError('teste')
        def abre(o_que, onde, depois):
            certo = getattr(onde, o_que); setattr(onde, o_que, quebra) if not depois else None; j.registro.Clear()
            def age(): setattr(onde, o_que, quebra); x = j.dialogo; x and x.arvore.SelectItem(x.itens['wilson'])
            depois and wx.CallLater(200, age); rede = wx.CallLater(4000, lambda: j.dialogo and j.dialogo.EndModal(wx.ID_CANCEL))
            try: self.clica(j.b_prog)
            finally: setattr(onde, o_que, certo); preso = not rede.IsRunning(); rede.Stop()
            self.assertFalse(preso, 'a lista não se fechou'); self.assertIn("A lista de programas deu erro e fechou. Eles ficam em ", j.registro.GetValue()); self.assertIn("KeyError: 'teste'", j.registro.GetValue()); self.assertFalse(j.defeito); self.assertIsNone(j.dialogo); self.assertEqual(j.valores(), antes); self.anda(0.3)
        import gc
        for _ in range(2): gc.collect()
        abre('Desenho', escolha, False); abre('desenha', escolha, False); abre('pulsos', programas, True); abre('fases', programas, True); gc.collect(); wx.SafeYield(); gc.collect(); self.arma_e_inicia(); self.clica(j.parar); self.anda(0.3); self.parada()
    def test_sem_a_pasta_dos_programas(self):
        certo = programas.PASTA; programas.PASTA = os.path.join(self.pasta, 'nada'); self.addCleanup(lambda: setattr(programas, 'PASTA', certo)); self.clica(self.j.b_prog); self.assertIn('Não consegui ler os programas', self.j.registro.GetValue()); self.assertIsNone(self.j.dialogo)
    def test_campos_errados(self):
        j = self.j; self.comanda(); self.faz_teste(); n = self.v.e['armadas']
        for campo, v in (('frequencia', 'x'), ('frequencia', '1e9'), ('fase', '119'), ('ligado', 'nan'), ('ligado', '1e400'), ('duracao', '301'), ('fase', ''), ('inicio', 'x'), ('inicio', '21'), ('inicio', '-1'), ('inicio', '0,25'), ('subida', '0,04'), ('ligado', '1,25')):
            x = j.inicio[0] if campo == 'inicio' else j.campos[campo]; certo = x.GetValue(); x.SetValue(v); self.anda(0.2); self.marca(j.ok_carga); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_garra); self.clica(j.b_arma); self.anda(0.5); self.assertEqual(self.v.e['armadas'], n, (campo, v)); self.assertEqual(j.l.estado.fase, 1); x.SetValue(certo)

if __name__ == '__main__':
    if '--fotos' in sys.argv: i = sys.argv.index('--fotos'); FOTOS = sys.argv[i + 1]; del sys.argv[i:i + 2]; os.makedirs(FOTOS, exist_ok=True)
    unittest.main(verbosity=1)
