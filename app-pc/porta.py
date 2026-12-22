"""Porta serial do Windows, sem biblioteca de fora: 115200, 8 bits, sem paridade. Ler e escrever nunca param o programa."""
import ctypes, winreg
from ctypes import wintypes as w

k = ctypes.WinDLL('kernel32', use_last_error=True)
INVALIDO = ctypes.c_void_p(-1).value

class DCB(ctypes.Structure):
    _fields_ = [('DCBlength', w.DWORD), ('BaudRate', w.DWORD), ('bits', w.DWORD), ('wReserved', w.WORD), ('XonLim', w.WORD), ('XoffLim', w.WORD), ('ByteSize', w.BYTE), ('Parity', w.BYTE), ('StopBits', w.BYTE),
                ('XonChar', ctypes.c_char), ('XoffChar', ctypes.c_char), ('ErrorChar', ctypes.c_char), ('EofChar', ctypes.c_char), ('EvtChar', ctypes.c_char), ('wReserved1', w.WORD)]
class Prazos(ctypes.Structure):
    _fields_ = [(n, w.DWORD) for n in ('ReadInterval', 'ReadMultiplier', 'ReadConstant', 'WriteMultiplier', 'WriteConstant')]

k.CreateFileW.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, ctypes.c_void_p, w.DWORD, w.DWORD, w.HANDLE]; k.CreateFileW.restype = w.HANDLE
k.GetCommState.argtypes = k.SetCommState.argtypes = [w.HANDLE, ctypes.POINTER(DCB)]
k.SetCommTimeouts.argtypes = [w.HANDLE, ctypes.POINTER(Prazos)]
k.SetupComm.argtypes = [w.HANDLE, w.DWORD, w.DWORD]
k.PurgeComm.argtypes = [w.HANDLE, w.DWORD]
k.ReadFile.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD, ctypes.POINTER(w.DWORD), ctypes.c_void_p]
k.WriteFile.argtypes = [w.HANDLE, ctypes.c_char_p, w.DWORD, ctypes.POINTER(w.DWORD), ctypes.c_void_p]
k.CloseHandle.argtypes = [w.HANDLE]

def portas():
    """As portas seriais que o Windows conhece agora."""
    r = []
    try:
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r'HARDWARE\DEVICEMAP\SERIALCOMM') as c:
            for i in range(winreg.QueryInfoKey(c)[1]): r.append(winreg.EnumValue(c, i)[1])
    except OSError: pass
    return sorted(set(r), key=lambda n: (len(n), n))

class Porta:
    def __init__(self, nome):
        self._h = k.CreateFileW('\\\\.\\' + nome, 0xC0000000, 0, None, 3, 0, None)       # sozinho na porta: um segundo programa não abre
        if self._h in (None, INVALIDO):
            self._h = None; e = ctypes.get_last_error()
            raise OSError(f'A porta {nome} está em uso por outro programa.' if e == 5 else f'A porta {nome} não existe.' if e == 2 else f'Não abriu a porta {nome} (erro {e} do Windows).')
        d = DCB(DCBlength=ctypes.sizeof(DCB))
        ok = k.GetCommState(self._h, d)
        d.BaudRate, d.ByteSize, d.Parity, d.StopBits, d.bits = 115200, 8, 0, 0, 1        # bits: só fBinary; sem controle de fluxo, DTR e RTS desligados
        p = Prazos(0xFFFFFFFF, 0, 0, 0, 200)                                             # ler devolve na hora o que houver; escrever espera até 0,2 s
        if not (ok and k.SetCommState(self._h, d) and k.SetCommTimeouts(self._h, p)):
            e = ctypes.get_last_error(); self.fecha(); raise OSError(f'A porta {nome} não aceitou 115200 (erro {e} do Windows).')
        k.SetupComm(self._h, 4096, 4096); k.PurgeComm(self._h, 0xF)
    def le(self):
        b, n = ctypes.create_string_buffer(4096), w.DWORD()
        if self._h is None or not k.ReadFile(self._h, b, 4096, n, None): raise OSError('A porta parou de responder: o cabo saiu?')
        return b.raw[:n.value]
    def escreve(self, d):
        n = w.DWORD()
        if self._h is None or not k.WriteFile(self._h, d, len(d), n, None) or n.value != len(d): raise OSError('A porta não aceitou os dados: o cabo saiu?')
    def fecha(self):
        if self._h is not None: k.CloseHandle(self._h); self._h = None
