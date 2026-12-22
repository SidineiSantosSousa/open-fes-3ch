"""O programa real da placa, compilado para o computador (firmware/t2/testes/placa_viva.c), do outro lado de um cabo de mentira."""
import pathlib, subprocess, sys
RAIZ = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RAIZ / 'app-pc'))
EXE = RAIZ / 'firmware/t2/build/pc/placa_viva.exe'

class Viva:
    def __init__(self):
        if not EXE.exists(): raise SystemExit(f'Falta {EXE}: rode firmware/t2/testar.sh antes.')
        self.p = subprocess.Popen([str(EXE)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding='utf-8', creationflags=subprocess.CREATE_NO_WINDOW)
        self.ms, self.e, self.radio = 0, {}, b''
    def diz(self, *l): self.p.stdin.write(''.join(x + '\n' for x in l)); self.p.stdin.flush()
    def le(self, comeco):
        while True:
            l = self.p.stdout.readline()
            if not l: raise RuntimeError('a placa de mentira fechou')
            if l.startswith('erro'): raise RuntimeError(l)
            yield l.rstrip('\n')
            if l.startswith(comeco): return
    def anda(self, ms):
        """Passa o tempo e devolve o que a placa mandou pelo cabo."""
        self.diz(f'anda {ms}'); saiu = b''
        for l in self.le('estado'):
            w = l.split(' ', 2)
            if w[0] == 'pc': saiu += bytes.fromhex(w[2])
            elif w[0] == 'radio': self.radio += bytes.fromhex(w[2])
            else: self.e = dict(x.split('=', 1) for x in l.split(' ')[1:] if '=' in x); self.e['primeira'] = l.partition('primeira=')[2]
        self.ms = int(self.e['ms']); return saiu
    def pc(self, b): self.diz('pc ' + b.hex())
    def chave(self): self.diz('chave'); return [l for l in self.le('chave')][-1][6:]
    def programa(self): self.diz('programa'); return [l for l in self.le('programa')][-1]
    def fecha(self): self.p.stdin.close(); self.p.wait(5); self.p.stdout.close()
