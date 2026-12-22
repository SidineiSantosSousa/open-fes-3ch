"""Aperta os botões e as teclas da janela, numa área de trabalho à parte do Windows (nada aparece na tela), com o programa real da placa do outro lado. O tempo é o da placa de mentira, então corre depressa.
Uso: python testes_janela.py [--fotos pasta] [Janela.test_nome ...]"""
import ctypes, os, sys, tempfile, time, unittest
from ctypes import wintypes as w

u = ctypes.WinDLL('user32', use_last_error=True)
u.CreateDesktopW.restype = w.HANDLE; u.CreateDesktopW.argtypes = [w.LPCWSTR, ctypes.c_void_p, ctypes.c_void_p, w.DWORD, w.DWORD, ctypes.c_void_p]; u.SetThreadDesktop.argtypes = [w.HANDLE]
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
AREA = u.CreateDesktopW(f'testesFES{os.getpid()}', None, None, 0, 0x10000000, None)
if not AREA or not u.SetThreadDesktop(AREA): raise SystemExit('O Windows não deu uma área de trabalho para os testes.')
from viva import Viva
import wx
import janela, ligacao as lg, quadro as q, textos

ctypes.windll.shcore.SetProcessDpiAwareness(1)
APP = wx.App(); FOTOS = None

class Cabo:
    def __init__(self): self.v = Viva(); self.cai = self.corta = self.nega = False; self.saiu = []; self.relogio = None; self.lista = ['COM3', 'COM7']; self.abertas = []
    def portas(self): return self.lista
    def Porta(self, nome): self.abertas.append(nome); return self
    def le(self):
        if self.cai: raise OSError('A porta COM7 parou de responder.')
        n = 20
        if self.relogio is not None: n = min(900, int((time.monotonic() - self.relogio) * 1000)); self.relogio += n / 1000
        b = self.v.anda(n) if n > 0 else b''
        return b'' if self.corta else b
    def escreve(self, b):
        if self.nega: raise OSError('A porta não aceitou os dados.')
        self.saiu += [x.tipo for x in q.Leitor().recebe(b)]
        if not self.corta: self.v.pc(b)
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
        self.assertEqual((r, j.dialogo), ((None, None), False)); self.assertTrue(ligou); self.assertLess(time.monotonic() - t, 6)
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
    def test_campos_errados(self):
        j = self.j; self.comanda(); self.faz_teste(); n = self.v.e['armadas']
        for campo, v in (('frequencia', 'x'), ('frequencia', '1e9'), ('fase', '119'), ('ligado', 'nan'), ('ligado', '1e400'), ('duracao', '301'), ('fase', '')):
            certo = j.campos[campo].GetValue(); j.campos[campo].SetValue(v); self.anda(0.2); self.marca(j.ok_carga); self.assertFalse(j.b_arma.IsEnabled()); self.marca(j.ok_garra); self.clica(j.b_arma); self.anda(0.5); self.assertEqual(self.v.e['armadas'], n, (campo, v)); self.assertEqual(j.l.estado.fase, 1); j.campos[campo].SetValue(certo)

if __name__ == '__main__':
    if '--fotos' in sys.argv: i = sys.argv.index('--fotos'); FOTOS = sys.argv[i + 1]; del sys.argv[i:i + 2]; os.makedirs(FOTOS, exist_ok=True)
    unittest.main(verbosity=1)
