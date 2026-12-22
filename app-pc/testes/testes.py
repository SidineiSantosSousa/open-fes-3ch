"""Testes do programa do PC contra o programa real da placa, sem porta serial e sem janela.
Uso: python testes.py   (o Python que vem com o KiCad serve)"""
import random, re, struct, unittest
from viva import RAIZ, Viva
import ligacao as lg, porta, quadro as q, sequencia, textos

h = bytes.fromhex

class Banca:
    """Uma placa, um PC e, se preciso, um celular."""
    def __init__(self, semente=1):
        r = random.Random(semente)
        self.v = Viva(); self.avisos, self.corta, self.mandou, self.seq = [], False, [], None
        self.ida = self.volta = 0; self._indo, self._vindo = [], []       # atraso do cabo em cada sentido, em ms
        self.l = lg.Ligacao(self.envia, lambda: self.v.ms / 1000, r.randbytes, lambda t, grave=False: self.avisos.append(t))
    def envia(self, b):
        self.mandou.append((self.v.ms, b))
        if not self.corta: self._indo.append((self.v.ms + self.ida, b)); self.entrega()
    def entrega(self):
        while self._indo and self._indo[0][0] <= self.v.ms: self.v.pc(self._indo.pop(0)[1])
    def anda(self, s, ate=None):
        fim = self.v.ms + round(s * 1000)
        while self.v.ms < fim:
            self._vindo.append((self.v.ms + 20 + self.volta, self.v.anda(20))); self.entrega(); b = b''
            while self._vindo and self._vindo[0][0] <= self.v.ms: b += self._vindo.pop(0)[1]
            self.l.recebe(b"" if self.corta else b)
            self.l.tique()
            if self.seq: self.seq.tique()
            if ate and ate(): return True
        return ate is None
    def tipos(self, desde=0): return [q.abre(q.base64.b64decode(b.strip()[1:] + b'==', b'-_')).tipo for t, b in self.mandou if t >= desde]
    def comanda(self):
        self.l.usa_chave(self.v.chave()); assert self.l.comanda()
        assert self.anda(3, lambda: self.l.recusa), 'sem PAREAR devia recusar'
        self.v.diz('parear 1'); self.anda(3.2); self.v.diz('parear 0'); assert self.anda(3, lambda: self.l.modo == lg.COMANDO), self.l.recusa
        assert self.anda(1, lambda: self.l.estado)
    def testa(self):
        self.v.diz('ohms 1 0', 'ohms 2 0', 'ohms 3 0'); assert self.anda(12, lambda: self.l.estado.espera_s == 0) and self.l.testa()
        assert self.anda(20, lambda: self.l.estado.fase == 2 and self.l.estado.passo == 4); self.anda(0.7)
        self.v.diz('parada 1'); self.anda(0.5); self.v.diz('parada 0'); assert self.anda(60, lambda: self.l.estado.fase == 1), self.v.e; assert self.l.estado.testada, self.l.estado
    def pronta(self): self.comanda(); self.testa(); self.v.diz('ohms 1 470', 'ohms 2 470', 'ohms 3 470'); return self
    def pulsa(self, ma=10):
        assert self.l.arma(lg.Programa()) and self.anda(3, lambda: self.l.pode(4)) and self.l.inicia() and self.anda(2, lambda: self.l.estado.fase == 5)
        for k in range(200, ma * 100 + 1, 200): assert self.l.corrente(1, k) and self.anda(1, lambda: not self.l._pendentes)
        self.anda(2.5); assert self.l.estado.canais[0].pedida == ma * 100 and int(self.v.e['pulsos'].split(',')[0]) > 0

class Testes(unittest.TestCase):
    def banca(self, *a): b = Banca(*a); self.addCleanup(b.v.fecha); return b
    def limpa(self, b): self.assertEqual((b.v.e['infracoes'], b.l.leitor.ruins), ('0', 0), b.v.e['primeira'])
    def parada(self, b): self.assertEqual((b.v.e['ilhas'], b.v.e['fase'] in '17'), ('0', True), b.v.e)

    def test_cifra(self):
        self.assertEqual(q.aes(h('000102030405060708090a0b0c0d0e0f'), h('00112233445566778899aabbccddeeff')).hex(), '69c4e0d86a7b0430d8cdb78070b4c55a')      # FIPS-197, C.1
        k, m = h('2b7e151628aed2a6abf7158809cf4f3c'), h('6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710')
        for n, r in ((0, 'bb1d6929e95937287fa37d129b756746'), (16, '070a16b46b4d4144f79bdd9dd04a287c'), (40, 'dfa66747de9ae63030ca32611497c827'), (64, '51f0bebf7e3b9d92fc49741779363cfe')): self.assertEqual(q.cmac(k, m[:n]).hex(), r)      # RFC 4493
        self.assertEqual(q.crc16(b'123456789'), 0x29B1)

    def test_quadro_estragado(self):
        r = random.Random(3); k = r.randbytes(16); x = q.monta(k, b'D', q.ESTADO, 7, r.randbytes(39))
        for i in range(8 * len(x)):
            y = bytearray(x); y[i // 8] ^= 1 << i % 8; a = q.abre(bytes(y)); self.assertTrue(a is None or not a.vale(k))
        l = q.Leitor(); self.assertEqual(len(list(l.recebe(b'lixo~~~\n+EVENT\n' + q.linha(x)[:30]))), 0); self.assertEqual([a.conta for a in l.recebe(q.linha(x)[30:])], [7])
        for _ in range(3000): list(l.recebe(r.randbytes(r.randrange(200))))
        self.assertLess(len(l._b), 501)

    def test_textos(self):
        nums = {int(n) for n in re.findall(r'\bM_\w+ = (\d+)', (RAIZ / 'firmware/t2/nucleo/falhas.h').read_text('utf-8'))}
        self.assertGreater(len(nums), 30); self.assertEqual(nums, set(textos._MOTIVO))
        c = (RAIZ / 'firmware/t2/nucleo/protocolo.h').read_text('utf-8') + (RAIZ / 'firmware/t2/nucleo/estado.h').read_text('utf-8')
        self.assertEqual({int(n) for n in re.findall(r'\bRC_\w+ = (\d+)', c)}, set(textos.RECUSA))
        for nome in ('OLA', 'CONFIRMA', 'VIVO', 'TESTAR', 'PROGRAMA', 'ARMAR', 'INICIAR', 'CORRENTE', 'PARAR', 'RECONHECER', 'CALIBRAR', 'OLHAR', 'DESAFIO', 'RECUSA', 'RESPOSTA', 'ESTADO', 'AVISO'):
            self.assertEqual(int(re.search(rf'\bT_{nome} = (\w+)', c)[1], 0), getattr(q, nome))

    def test_quem_mexe_na_saida_para_antes(self):
        for n in textos._MOTIVO:
            t = textos.o_que_fazer(n)
            if 'saídas' in t: i = [t.lower().find(x) for x in ('aperte a parada', '15 s', 'saídas', 'reconheça a falha', 'refaça o teste')]; self.assertEqual((i, i[0] >= 0), (sorted(i), True), t)
    def test_chave(self):
        for ruim in ('', 'FES1:', 'FES1:' + 'A' * 31, 'FES2:' + 'A' * 32, 'FES1:' + '+' * 32, 'FES1:' + 'A' * 31 + '='): self.assertRaises(ValueError, q.le_chave, ruim)
        self.assertEqual(q.le_chave(' FES1:' + 'A' * 32 + '\r\n'), (bytes(8), bytes(16)))

    def test_porta(self):
        with self.assertRaisesRegex(OSError, 'não existe'): porta.Porta('COM250')
        self.assertIsInstance(porta.portas(), list)

    def test_olhar_sem_chave(self):
        b = self.banca(); self.assertTrue(b.l.sem_noticia); b.anda(3); self.assertEqual((b.l.estado.fase, b.l.quem, b.l.modo), (1, 0, lg.OLHANDO)); self.assertAlmostEqual(b.l.estado.entrada_mv, 12000, delta=100)
        self.assertEqual(set(b.tipos()), {q.OLHAR}); self.assertFalse(b.l.comanda() or b.l.testa() or b.l.arma(lg.Programa()) or b.l.inicia() or b.l.corrente(1, 100))
        b.corta = True; b.anda(1.2); self.assertTrue(b.l.sem_noticia and b.l.estado is None); self.limpa(b)
        b.corta = False; b.anda(0.5); b.l.para(); b.anda(0.2); self.assertIsNone(b.l.parada)

    def test_ensaio(self):
        b = self.banca().pronta(); b.pulsa(); m = [0]; b.anda(0.3, lambda: m.append(int(b.v.e['entregue'].split(',')[0]))); self.assertAlmostEqual(max(m), 100, delta=5)
        self.assertIn('freq=20 intervalo=80 ciclo=200 sessao=300 canal1=1,1,200,0,0,200,0 canal2=0', b.v.programa())
        self.assertFalse(b.l.corrente(1, 1300) and b.anda(0.2) and b.l.estado.canais[0].pedida == 1300, 'subiu 3 mA de uma vez'); self.assertTrue(b.l.corrente(1, 500)); b.anda(0.6); self.assertEqual(b.l.estado.canais[0].pedida, 500)
        b.l.para(); b.anda(0.1); self.parada(b); self.assertIsNone(b.l.parada); b.anda(0.4); self.assertEqual((b.v.e['motivo'], b.l.modo), ('8', lg.COMANDO)); n = b.v.e['armadas']; b.anda(5); self.assertEqual(b.v.e['armadas'], n)
        self.assertTrue(b.l.arma(lg.Programa())); b.anda(1); self.assertEqual(b.l.estado.fase, 4); b.l.solta(); b.anda(0.2); self.parada(b); self.assertEqual(b.l.modo, lg.OLHANDO); self.limpa(b)

    def test_parar_sempre(self):
        b = self.banca().pronta(); b.pulsa(4)
        b.corta = True; b.l.para(); t = b.v.ms; b.anda(1.3); self.assertTrue(b.l.parada_atrasada); self.assertEqual(set(b.tipos(t)), {q.PARAR}, 'com parada pedida, nada mais sai'); b.anda(1); self.parada(b); self.assertEqual(b.v.e['motivo'], '9')
        self.assertEqual(b.l.modo, lg.OLHANDO); self.assertIsNotNone(b.l.parada); b.corta = False; b.anda(0.3); self.assertIsNone(b.l.parada, 'o cabo voltou e a parada foi confirmada'); b.anda(3); self.parada(b); self.assertEqual(b.l.modo, lg.OLHANDO, 'nada volta sozinho')
        self.limpa(b)

    def test_pc_travado(self):
        b = self.banca().pronta(); b.pulsa(4); t = b.v.ms; b.v.anda(1700); self.parada(b); self.assertEqual(b.v.e['motivo'], '9')
        b.anda(3); self.assertEqual(b.l.modo, lg.OLHANDO); self.parada(b)

    def test_programa_reaberto(self):
        b = self.banca().pronta(); b.pulsa(4); outro = lg.Ligacao(b.envia, b.l.agora, random.Random(5).randbytes); b.l = outro; b.l.para(); b.anda(0.1); self.parada(b); self.assertIsNone(b.l.parada)
        b.anda(2); outro.usa_chave(b.v.chave()); outro.comanda(); b.anda(2); self.assertEqual(outro.modo, lg.CHAMANDO); self.assertIn('PAREAR', outro.recusa); b.anda(90); self.assertEqual(outro.modo, lg.OLHANDO); self.limpa(b)

    def test_ordem_sem_resposta_para(self):
        b = self.banca().pronta(); b.pulsa(4); manda = b.l._envia
        b.l._envia = lambda x: None if q.abre(q.base64.b64decode(x.strip()[1:] + b'==', b'-_')).tipo == q.CORRENTE else manda(x)
        b.l.corrente(1, 500); b.anda(1.3); self.parada(b); self.assertTrue(any('não respondeu' in a for a in b.avisos))

    def test_chave_de_outra_placa(self):
        b = self.banca(); b.l.usa_chave('FES1:' + 'B' * 32); b.anda(1); self.assertTrue(b.l.outra_placa); b.l.comanda(); b.anda(3); self.assertEqual(b.l.modo, lg.CHAMANDO); self.assertEqual(b.l.recusa, '')

    def test_programas_recusados(self):
        b = self.banca().pronta(); n = b.v.e['armadas']
        for p, campo in ((lg.Programa(frequencia=101), 'frequência'), (lg.Programa(frequencia=100, fase=500), '10%') , (lg.Programa(intervalo=79), 'intervalo'), (lg.Programa(fase=119), 'fase'), (lg.Programa(subida=11), 'rampas'), (lg.Programa(ligado=0.1), 'tempos'), (lg.Programa(ligado=300, repouso=10), 'tempos')):
            b.avisos.clear(); self.assertTrue(b.l.arma(p)); b.anda(0.5)
            if campo == '10%' and b.l.estado.fase != 1: b.l.para(); b.anda(0.5); n = b.v.e['armadas']; continue       # 100 Hz com 500 us é exatamente 10%: vale
            self.assertTrue(b.avisos and campo in b.avisos[0], (p, b.avisos)); self.assertEqual(b.v.e['armadas'], n)
        for p in (lg.Programa(duracao=301), lg.Programa(duracao=0), lg.Programa(canais=()), lg.Programa(frequencia=300), lg.Programa(ligado=9999), lg.Programa(subida=-1)): self.assertTrue(p.problema()); self.assertFalse(b.l.arma(p))
        self.limpa(b)

    def test_falha(self):
        b = self.banca().pronta(); b.pulsa(4); b.v.diz('defeito apaga_saude 1 1'); b.anda(0.5); self.assertEqual(b.l.estado.fase, 7); self.assertTrue(any('canal 1 travou' in a.lower() for a in b.avisos), b.avisos)
        self.assertFalse(b.l.testa() or b.l.arma(lg.Programa())); self.assertTrue(b.l.reconhece()); b.anda(0.5); self.assertEqual((b.l.estado.fase, b.l.estado.testada), (1, False)); self.parada(b)

    # ---- cabo ruim, mensagens falsas e PC que trava ----
    def diz(self, b, tipo, dados, conta=None, chave=None):
        """Uma mensagem como se viesse da placa."""
        b.l.recebe(q.linha(q.monta(b.l._sessao if chave is None else chave, b'D', tipo, b.l._da_placa + 1 if conta is None else conta, dados)))
    def resposta(self, tipo, r, conta, extra=0): return struct.pack('<2B2I', tipo, r, conta, extra)
    def parado(self, b, fase=1): return bytes([fase]) + bytes(38)

    def test_parar_logo_depois_de_armar(self):
        b = self.banca().pronta(); p = lg.Programa()
        for atraso in (0, 40, 150, 300, 600):
            for quando in range(0, 1500, 140):
                b.ida = b.volta = 0; b.anda(2.5)
                if b.l.modo != lg.COMANDO: b.l.comanda(); self.assertTrue(b.anda(5, lambda: b.l.modo == lg.COMANDO), 'a permissão deste PC vale até desligar')
                self.assertTrue(b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s), b.l.modo); b.ida = b.volta = atraso
                self.assertTrue(b.l.arma(p)); b.anda(quando / 1000); t = b.v.ms; n = len(b.mandou); b.l.para(); b.anda(2.6)
                depois = {x.tipo for _, y in b.mandou[n:] for x in q.Leitor().recebe(y)}; self.assertTrue(depois <= {q.PARAR, q.VIVO, q.OLHAR}, (atraso, quando, depois)); self.parada(b)
                a = b.v.e['armadas']; b.anda(1); self.assertEqual(b.v.e['armadas'], a); self.parada(b)
        self.limpa(b)
    def test_so_a_resposta_certa_confirma(self):
        b = self.banca().pronta(); b.pulsa(4); b.corta = True; b.l.para(); certo = max(b.l._paradas); R = lambda r, c: self.resposta(q.PARAR, r, c)
        for tipo, dados, conta, chave in ((q.RESPOSTA, R(0, certo + 50), None, None), (q.RESPOSTA, R(0, 1), None, None), (q.RESPOSTA, R(2, certo), None, None), (q.RESPOSTA, R(0, certo), None, b'x' * 16), (q.RESPOSTA, R(0, certo), 1, None), (q.RESPOSTA, self.resposta(q.VIVO, 0, certo), None, None),
                                          (q.ESTADO, self.parado(b), None, None), (q.AVISO, self.parado(b) + bytes(9), 0, b''), (q.RESPOSTA, R(0, certo + 50), 0, b'')):
            if chave == b'': b.l.recebe(q.linha(q.monta(None, b'D', tipo, 0, dados)))
            else: self.diz(b, tipo, dados, conta, chave)
            self.assertIsNotNone(b.l.parada, (tipo, dados.hex(), conta)); self.assertFalse(b.l.pode(0, 1, 2, 3, 4, 5, 6, 7) or b.l.corrente(1, 0) or b.l.arma(lg.Programa()) or b.l.inicia() or b.l.testa())
        self.diz(b, q.RESPOSTA, R(0, certo)); self.assertIsNone(b.l.parada)
        b.l.para(); b.l.recebe(q.linha(q.monta(None, b'D', q.RESPOSTA, 0, R(0, max(b.l._paradas))))); self.assertIsNone(b.l.parada, 'sem assinatura também vale: a sessão pode ter acabado')
    def test_so_a_placa_da_sessao_muda_os_valores(self):
        b = self.banca().pronta(); b.pulsa(4); e = b.l.estado; k = b.l._da_placa
        self.diz(b, q.ESTADO, self.parado(b), None, b'x' * 16); self.diz(b, q.ESTADO, self.parado(b), k); b.l.recebe(q.linha(q.monta(None, b'D', q.AVISO, 0, self.parado(b) + bytes(9)))); self.assertIs(b.l.estado, e); self.assertEqual(b.l.quem, 2)
        self.diz(b, q.ESTADO, self.parado(b)); self.assertEqual(b.l.estado.fase, 1)
    def test_desafio_falso(self):
        for caso in ('certo', 'assinatura', 'sorteado', 'placa', 'parada'):
            saiu = []; t = [0.0]; l = lg.Ligacao(saiu.append, lambda: t[0], random.Random(4).randbytes); l.usa_chave('FES1:' + 'B' * 32); ident, chave = q.le_chave('FES1:' + 'B' * 32); l.comanda(); l.tique(); s = l._sorteado; saiu.clear()
            if caso == 'parada': l.para(); saiu.clear()
            l.recebe(q.linha(q.monta(b'y' * 16 if caso == 'assinatura' else chave, b'D', q.DESAFIO, 0, (bytes(8) if caso == 'placa' else ident) + b'n' * 8 + (bytes(8) if caso == 'sorteado' else s)))); self.assertEqual(len(saiu), caso == 'certo', caso)
    def test_programa_trocado_nao_arma(self):
        b = self.banca().pronta(); b.corta = True; b.l.arma(lg.Programa()); n = len(b.mandou); conta = next(iter(b.l._pendentes)); certo = q.crc16(lg.Programa().bytes())
        self.diz(b, q.RESPOSTA, self.resposta(q.PROGRAMA, 0, conta, certo ^ 1)); self.assertEqual(len(b.mandou), n); self.assertFalse(b.l.esperando)
        b.l._pendentes.clear(); b.l.arma(lg.Programa()); conta = next(iter(b.l._pendentes)); n = len(b.mandou); self.diz(b, q.RESPOSTA, self.resposta(q.PROGRAMA, 0, conta, certo)); self.assertEqual(len(b.mandou), n + 1)
    def test_corrente_na_tela(self):
        b = self.banca().pronta(); b.l.arma(lg.Programa()); b.anda(3, lambda: b.l.pode(4)); b.l.inicia(); b.anda(2, lambda: b.l.estado.fase == 5); b.anda(0.1)
        for k in (200, 400, 600, 550, 700, 0): self.assertTrue(b.l.corrente(1, k)); k > 200 and self.assertFalse(b.l.corrente(1, 5000), 'sobe com ordem a caminho'); self.assertTrue(b.anda(0.06, lambda: b.l.estado.canais[0].pedida == k), k)
        self.assertTrue(b.l.corrente(1, 200)); self.assertTrue(b.l.corrente(1, 0), 'descer vale com outra ordem a caminho'); b.anda(0.5); self.assertEqual(b.l.estado.canais[0].pedida, 0)
    def test_energia(self): self.assertEqual([lg.le_estado(self.parado(None, f)).energizada for f in range(10)], [False, False, True, True, True, True, True, False, True, True])
    def test_duas_ordens_sem_resposta(self):
        b = self.banca().pronta(); b.pulsa(4); b.corta = True; b.l.corrente(1, 300); b.l.corrente(1, 0); b.anda(1.5); self.assertIsNotNone(b.l.parada); self.assertGreater(b.tipos().count(q.PARAR), 3); b.anda(1); self.parada(b)
    def test_largar_sempre_para(self):
        b = self.banca().pronta()
        for s in (0, 0.02, 0.1, 0.2):
            self.assertTrue(b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s)); b.l.arma(lg.Programa()); b.anda(s); b.l.solta(); b.anda(0.08); self.parada(b); b.anda(0.5); self.parada(b); self.assertIsNone(b.l.parada); b.anda(1.6); b.l.comanda(); b.anda(5, lambda: b.l.modo == lg.COMANDO)
        b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s); b.pulsa(4); b.corta = True; b.anda(1.1); self.assertIsNone(b.l.estado); b.corta = False; b.l.solta(); b.anda(0.06); self.parada(b)
    def test_pc_que_dormiu(self):
        for s in (1.2, 60):
            b = self.banca().pronta(); b.pulsa(4); n = len(b.mandou); velho = b.v.anda(round(s * 1000)); self.assertGreater(len(velho), 300); b.l.recebe(velho); b.l.tique(); self.assertIsNone(b.l.estado, 'mostrou quadro velho'); self.assertEqual(b.l.modo, lg.OLHANDO)
            b.anda(0.06); self.parada(b); self.assertEqual(q.PARAR in {x.tipo for _, y in b.mandou[n:] for x in q.Leitor().recebe(y)}, s < 1.8); b.anda(5); self.parada(b); self.assertEqual((b.l.modo, b.l.estado.fase), (lg.OLHANDO, 1))
    def test_pc_que_travou_um_pouco(self):
        for ms in (0, 500, 940):                                                # menos que DORMIU_S: continua, mas o quadro que esperou na fila não vale por mais 1 s
            b = self.banca().pronta(); b.pulsa(4); k = b.l._da_placa; b.anda(0.4, lambda: b.l._da_placa != k); b.l.recebe(b.v.anda(ms)) if ms else None; b.corta = True; self.assertEqual(b.l.modo, lg.COMANDO); b.anda(1.02 - ms / 1000); self.assertIsNone(b.l.estado, ms)
    def test_estados_perdidos(self):
        """As respostas chegam, os ESTADOs se perdem no cabo: em 1 s os valores saem da tela."""
        b = self.banca().pronta(); b.pulsa(4); certo = b.l._quadro; b.l._quadro = lambda x: x.tipo == q.ESTADO or certo(x); t = b.v.ms
        while b.l.estado and b.v.ms - t < 1500: b.l.corrente(1, 400); b.anda(0.1)
        self.assertLessEqual(b.v.ms - t, 1100); self.assertEqual(b.l.modo, lg.COMANDO); self.assertFalse(b.l.pode(5))
    def test_pc_que_travou_pedindo(self):
        b = self.banca(); b.l.usa_chave(b.v.chave()); b.l.comanda(); b.anda(1); n = len(b.avisos); b.v.anda(1200); b.l.recebe(b''); self.assertEqual(b.l.modo, lg.OLHANDO); self.assertIn('desistiu de pedir', str(b.avisos[n:]))
    def test_depois_de_confirmar_espera_o_estado(self):
        for comando in (True, False):
            b = self.banca().pronta(); b.pulsa(4); b.l.para(); self.assertTrue(b.anda(0.1, lambda: b.l.parada is None)); self.assertTrue(b.l.velho); self.assertFalse(b.l.pode(*range(8)) or b.l.corrente(1, 0)); comando or b.l.solta(); self.assertTrue(b.anda(0.4, lambda: b.l.parada is None and not b.l.velho)); self.assertFalse(b.l.estado.energizada)
    def test_aviso_quando_a_porta_cai(self):
        b = self.banca().pronta(); b.pulsa(4); b.corta = True; b.l.corrente(1, 200); conta = next(iter(b.l._pendentes)); viu = []; b.l.avisou = lambda c, x: (viu.append((c, x)), setattr(b.l, 'estado', None))
        self.diz(b, q.RESPOSTA, self.resposta(q.CORRENTE, 0, conta, 2)); self.assertEqual(viu, [(0, 2)])
    def test_parar_desiste_de_comandar(self):
        b = self.banca(); b.l.usa_chave(b.v.chave()); b.l.comanda(); b.anda(1); b.l.para(); n = len(b.mandou); b.v.diz('parear 1'); b.anda(8); self.assertEqual(b.l.modo, lg.OLHANDO); self.assertTrue({x.tipo for _, y in b.mandou[n:] for x in q.Leitor().recebe(y)} <= {q.PARAR, q.OLHAR})
    def test_ruido_antes_de_parar(self):
        for n in (50, 110, 130, 300, 5000):
            b = self.banca().pronta(); b.pulsa(4); [b.v.pc(b'#' * min(500, n - i)) for i in range(0, n, 500)]; b.l.para(); b.corta = True; b.anda(0.02 + n / 11520); self.parada(b)
    def test_porta_falha_no_envio(self):
        b = self.banca().pronta(); b.pulsa(4); certo = b.l._envia; b.l._envia = lambda x: b.l._fecha(); self.assertFalse(b.l.corrente(1, 0)); self.assertFalse(b.l.esperando); b.l._envia = certo

    # ---- sequência ----
    def seq_viva(self, passos):
        b = self.banca().pronta(); self.assertTrue(b.l.arma(lg.Programa())); b.seq = sequencia.Sequencia(b.l, passos); return b
    def test_sequencia_ordem_recusada(self):
        b = self.seq_viva([('corrente', 1, 200), ('corrente', 1, 900), ('espera', 100)]); b.anda(5, lambda: b.seq.fim); self.assertIn('recusou', b.seq.fim or ''); b.anda(0.2); self.parada(b)
    def test_sequencia_corrente_nao_ficou(self):
        b = self.seq_viva([('espera', 0.1), ('corrente', 1, 200), ('espera', 100)]); b.l.corrente = lambda c, k: True; b.anda(6, lambda: b.seq.fim); self.assertIn('não ficou', b.seq.fim or ''); b.anda(0.2); self.parada(b)
    def test_sequencia_nunca_arma(self):
        b = self.banca().pronta(); n = b.v.e['armadas']; b.seq = sequencia.Sequencia(b.l, [('espera', 1)]); self.assertTrue(b.anda(6, lambda: b.seq.fim)); self.assertIn('não armou', b.seq.fim); self.assertEqual(b.v.e['armadas'], n)
        b.anda(4); b.l.inicia = lambda: False; b.l.arma(lg.Programa()); b.seq = sequencia.Sequencia(b.l, [('espera', 1)]); self.assertTrue(b.anda(8, lambda: b.seq.fim), 'armada sem começar'); b.anda(0.2); self.parada(b)
    def test_sequencia_toque_na_parada_ao_armar(self):
        """Um toque curto na parada enquanto arma pode não aparecer em nenhum ESTADO: a sequência tem de acabar assim mesmo, sem esperar outro Armar."""
        b = self.banca().pronta(); escondidos = 0
        for quando in range(0, 520, 40):
            b.seq = None; self.assertTrue(b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s and not b.l.estado.parada_apertada)); b.l.arma(lg.Programa()); b.seq = sequencia.Sequencia(b.l, [('corrente', 1, 200), ('espera', 50)])
            viu = []; novo = b.l._novo; b.l._novo = lambda e: (viu.append(e.parada_apertada), novo(e)); b.anda(quando / 1000); b.v.diz('parada 1'); b.anda(0.1); b.v.diz('parada 0'); b.anda(0.3); b.l._novo = novo
            self.assertIsNotNone(b.seq.fim, quando); escondidos += not any(viu); n = len(b.mandou); b.anda(0.3); self.assertNotIn(q.INICIAR, {x.tipo for _, y in b.mandou[n:] for x in q.Leitor().recebe(y)}); self.parada(b)
        self.assertGreater(escondidos, 0, 'nenhum toque ficou escondido: o teste não prova nada')
    def test_sequencia_aviso_apagado_pela_ordem(self):
        """A carga se solta pouco antes de um passo que baixa: a ordem apaga o aviso na placa, e a sequência tem de saber dele mesmo assim."""
        b = self.banca().pronta(); passos = [('corrente', 1, k) for k in (200, 400, 600, 800)] + [('espera', 3), ('corrente', 1, 200), ('espera', 60)]; apagou = 0
        for falta in range(200, 1000, 50):
            b.seq = None; b.v.diz('ohms 1 470'); self.assertTrue(b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s)); b.l.arma(lg.Programa()); b.seq = sequencia.Sequencia(b.l, passos)
            avisou = b.l.avisou; b.l.avisou = lambda c, x: (globals().__setitem__('N', 1), avisou(c, x)); globals()['N'] = 0
            self.assertTrue(b.anda(9, lambda: b.seq._ate is not None and b.seq._ate - b.l.agora() <= falta / 1000), (falta, b.seq.texto(), b.l.estado)); b.v.diz('ohms 1 0'); b.anda(falta / 1000 + 0.6); apagou += globals()['N']
            if b.seq.fim is None: self.assertGreaterEqual(b.l.estado.canais[0].pedida, 200); self.assertFalse(b.l.estado.canais[0].saturado); b.l.para()
            else: self.assertRegex(b.seq.fim, 'solta|limite')
            b.anda(0.2); self.parada(b)
        self.assertGreater(apagou, 0, 'nenhum caso caiu na janela: o teste não prova nada')
    def test_le_sequencia(self):
        p, s = sequencia.le('\ufeff# teste\nfrequencia 30\ncanais 1 3\nligado 2,5\nduracao 60\ncorrente 1 2\nespera 1.5\ncorrente 1 4 # mais\ncorrente 1 0\ncorrente 1 2\n')
        self.assertEqual((p.frequencia, p.canais, p.ligado, p.duracao, p.fase), (30, (1, 3), 2.5, 60, 200)); self.assertEqual(s, [('corrente', 1, 200), ('espera', 1.5), ('corrente', 1, 400), ('corrente', 1, 0), ('corrente', 1, 200)])
        for ruim, diz in (('', 'Falta'), ('canais 1', 'Falta'), ('armar', 'não conheço "armar"'), ('testar\nespera 1', 'não conheço'), ('reconhecer', 'não conheço'), ('calibrar 10', 'não conheço'), ('repete 5', 'não conheço'), ('corrente 1 2.5', '2 mA'), ('corrente 2 1', 'canal 2'),
                          ('corrente 1 2\ncorrente 1 0\ncorrente 1 4', '2 mA'), ('espera', 'não entendi'), ('espera -1', 'não entendi'), ('espera nan', 'não entendi'), ('espera inf', 'não entendi'), ('corrente 1 0_2', 'não entendi'), ('corrente 1 +1', 'não entendi'), ('espera 1e1', 'não entendi'), (''.join(f'corrente 1 {k}\n' for k in range(2, 53, 2)), '50 mA'), ('corrente 1 x', 'não entendi'), ('espera 1\nfrequencia 20', 'antes'), ('espera 1\nesperar 20', 'não conheço "esperar"'), ('espera 1\ncorente 1 2', 'não conheço "corente"'), ('espera 1\ncorrente1 2', 'não conheço "corrente1"'), ('freqencia vinte', 'não conheço'), ('frequencia 20.5\nespera 1', 'inteiro'),
                          ('duracao 301\nespera 1', '300'), ('duracao 10\nespera 11', 'somam'), ('canais 4\nespera 1', '1, 2 ou 3'), ('canais\nespera 1', '1, 2 ou 3'), ('corrente 1.5 1', '1, 2 ou 3')):
            with self.assertRaises(ValueError, msg=ruim) as e: sequencia.le(ruim)
            self.assertIn(diz, str(e.exception), ruim)
    def roda(self, texto='corrente 1 2\nespera 2\ncorrente 1 4\nespera 2\ncorrente 1 0', semente=1):
        b = self.banca(semente).pronta(); p, s = sequencia.le(texto); self.assertTrue(b.l.arma(p)); b.seq = sequencia.Sequencia(b.l, s); self.assertTrue(b.anda(5, lambda: b.l.estado.canais[0].pedida == 200), b.seq.texto()); return b
    def test_sequencia_inteira(self):
        b = self.roda(); n = b.v.e['armadas']; self.assertTrue(b.anda(10, lambda: b.seq.fim)); self.assertEqual(b.seq.fim, 'fim da sequência'); b.anda(0.3); self.parada(b); b.anda(10); self.parada(b); self.assertEqual((b.v.e['armadas'], b.v.e['motivo']), (n, '8')); self.limpa(b)
    def test_sequencia_acaba(self):
        def cabo(b): b.corta = True
        for nome, faz, prazo, diz in (('parada', lambda b: b.v.diz('parada 1'), 0.6, 'botão|parou'), ('pessoa', lambda b: b.l.para(), 0.1, 'parada pedida'), ('trava', lambda b: b.v.diz('defeito apaga_saude 1 1'), 0.6, 'parou'), ('cabo', cabo, 2.2, 'comando|pedida')):
            with self.subTest(nome):
                b = self.roda(); n = b.v.e['armadas']; faz(b); b.anda(prazo); self.assertRegex(b.seq.fim or '', diz); b.v.diz('parada 0'); b.corta = False; b.anda(8); self.parada(b); self.assertEqual(b.v.e['armadas'], n, 'recomeçou')
    def test_sequencia_carga_solta(self):
        for bit, diz in ((2, 'solta'), (1, 'limite')):                          # cada aviso acaba a sequência por si
            b = self.roda(); d = bytearray(self.parado(b, 5)); d[22 + 4] = bit; d[22:24] = struct.pack('<H', 200); self.diz(b, q.ESTADO, bytes(d)); b.seq.tique(); self.assertIn(diz, b.seq.fim or '')
        b = self.roda('corrente 1 2\nespera 1\ncorrente 1 4\ncorrente 1 6\ncorrente 1 8\nespera 200'); b.anda(4); self.assertIsNone(b.seq.fim); b.v.diz('ohms 1 0'); self.assertTrue(b.anda(15, lambda: b.seq.fim)); self.assertRegex(b.seq.fim, 'solta|limite'); b.anda(0.3); self.parada(b)
    def test_sequencia_recusada(self):
        b = self.banca().pronta(); p, s = sequencia.le('espera 1'); b.v.diz('parada 1'); b.anda(0.5); b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.anda(1); self.assertTrue(b.seq.fim); b.v.diz('parada 0'); b.anda(5); self.parada(b)
        b.seq = None; b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.l.para(); b.anda(5); self.parada(b); self.assertEqual(b.seq.fim, 'parada pedida')

if __name__ == '__main__': unittest.main(verbosity=1)
