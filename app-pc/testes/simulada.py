"""Abre a janela do PC com uma placa de mentira do outro lado (o programa real da placa, no computador). Serve para conhecer a tela sem a placa.
Uso: python simulada.py   (antes, rode firmware/t2/testar.sh uma vez)"""
import time
from viva import Viva
import janela, wx

class Cabo:
    """Faz o papel de porta.py: o tempo da placa de mentira segue o relógio."""
    def __init__(self): self.v = Viva(); self.t = time.monotonic(); self.guardado = b''
    def portas(self): return ['Placa simulada']
    def Porta(self, _): self.guardado = b''; return self
    def passa(self):
        n = int((time.monotonic() - self.t) * 1000)
        if n > 0: self.t += n / 1000; self.guardado += self.v.anda(min(n, 2000))
    def le(self): self.passa(); b, self.guardado = self.guardado, b''; return b
    def escreve(self, b): self.v.pc(b)
    def fecha(self): pass

class Bancada(wx.Frame):
    """O que a pessoa faria com as mãos na placa."""
    def __init__(self, pai, cabo):
        super().__init__(pai, title='Placa simulada', style=wx.CAPTION | wx.FRAME_FLOAT_ON_PARENT | wx.FRAME_TOOL_WINDOW); p = wx.Panel(self); s = wx.BoxSizer(wx.VERTICAL); v = cabo.v
        for nome, liga, desliga in (('Segurar PAREAR', 'parear 1', 'parear 0'), ('Parada apertada', 'parada 1', 'parada 0'), *((f'Resistor de 470 ohm no canal {c}', f'ohms {c} 470', f'ohms {c} 0') for c in (1, 2, 3))):
            b = wx.ToggleButton(p, label=nome, size=(230, 30)); b.Bind(wx.EVT_TOGGLEBUTTON, lambda e, a=liga, d=desliga: v.diz(a if e.IsChecked() else d)); s.Add(b, 0, wx.ALL, 4)
        p.SetSizer(s); s.Fit(p); self.Fit()

def abre():
    cabo = Cabo(); app, j = janela.abre(cabo, 'Placa T2: bancada pelo PC (SIMULADA)'); j.l.usa_chave(cabo.v.chave()); j.t_chave.SetLabel('chave da placa simulada')
    b = Bancada(j, cabo); r = j.GetRect(); b.SetPosition((r.x + r.width + 6, r.y)); b.Show(); j.Raise(); return app, j, cabo

if __name__ == '__main__': abre()[0].MainLoop()
