"""Testes do programa do PC contra o programa real da placa, sem porta serial e sem janela.
Uso: python testes.py   (o Python que vem com o KiCad serve)"""
import random, re, struct, unittest
from viva import RAIZ, Viva
import ligacao as lg, porta, programas, quadro as q, sequencia, textos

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

    def test_programas_de_estudo(self):
        """A placa aceita todos os programas, em todas as etapas e leituras da fase. O que o estudo não diz é completado aqui, só para o teste."""
        b = self.banca().pronta(); l = b.l; n = 0; falta = dict(frequencia=30, fase=200, repouso=10, subida=1, descida=1, duracao=300)
        for p in programas.Biblioteca().programas:
            for etapa in range(max(1, len(p.get('etapas', [])))):
                for fase in programas.fases(p) or [None]:
                    v, canais, toque = programas.ensaio(p, etapa, fase); visto = programas.valores(p, etapa); quem = (p['codigo'], etapa, fase); self.assertEqual(set(v), set(programas.CAMPOS), quem)
                    if v['ligado'] is None and 'ligado' in visto: v['ligado'] = visto['ligado'] - sum(falta[k] if v[k] is None else v[k] for k in ('subida', 'descida'))
                    x = lg.Programa(canais=tuple(canais), toque=toque, inicio=tuple(canais.get(c, 0) for c in (1, 2, 3)), **{k: falta.get(k, 5) if y is None else y for k, y in v.items()}); self.assertIsNone(x.problema(), quem)
                    if 'ligado' in visto and None not in (v['subida'], v['descida']): self.assertAlmostEqual(x.subida + x.ligado + x.descida, visto['ligado'], msg=quem)
                    self.assertTrue(b.anda(20, lambda: l.pode(1)) and l.arma(x), quem); self.assertTrue(b.anda(3, lambda: l.pode(4)), (quem, b.avisos[-2:])); l.para(); self.assertTrue(b.anda(3, lambda: l.parada is None and l.estado.fase == 1), quem); n += 1
                    for frase in (programas.pulsos(p, etapa),): self.assertNotIn('None', frase); self.assertRegex(frase, r'^\S.*\.$')
        self.assertGreater(n, 30); self.limpa(b)

    def test_quadro_estragado(self):
        r = random.Random(3); k = r.randbytes(16); x = q.monta(k, b'D', q.ESTADO, 7, r.randbytes(lg.ESTADO_N))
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
        for nome in ('OLA', 'CONFIRMA', 'VIVO', 'TESTAR', 'PROGRAMA', 'ARMAR', 'INICIAR', 'CORRENTE', 'PARAR', 'RECONHECER', 'CALIBRAR', 'OLHAR', 'DISPARAR', 'DESAFIO', 'RECUSA', 'RESPOSTA', 'ESTADO', 'AVISO'):
            self.assertEqual(int(re.search(rf'\bT_{nome} = (\w+)', c)[1], 0), getattr(q, nome))
        nums = {int(n) for n in re.findall(r'\bR_\w+ = (\d+)', c)}; self.assertGreater(len(nums), 15); self.assertEqual(nums - {0, 1}, set(textos.RESULTADO))

    def test_quem_mexe_na_saida_para_antes(self):
        mexe = [t for t in map(textos.o_que_fazer, range(256)) if 'saída' in t or 'cabo' in t]; self.assertGreater(len(mexe), 20)
        for t in mexe: i = [t.lower().find(x) for x in ('aperte a parada e deixe apertada', '15 s', 'saídas', 'reconheça a falha', 'depois solte a parada', 'refaça o teste')]; self.assertEqual((i, i[0] >= 0), (sorted(i), True), t)
        for n in range(20, 256): self.assertRegex(textos.o_que_fazer(n).lower(), 'aperte a parada e deixe apertada|tire os 12 v', n)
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
        self.assertIn('freq=20 intervalo=80 toque=0 ciclo=200 sessao=300 canal1=1,1,200,0,0,200,0 canal2=0', b.v.programa())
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
        for p, campo in ((lg.Programa(frequencia=101), 'frequência'), (lg.Programa(frequencia=100, fase=500), '10%') , (lg.Programa(intervalo=79), 'intervalo'), (lg.Programa(fase=119), 'fase'), (lg.Programa(subida=11), 'rampas'), (lg.Programa(ligado=0.1), 'tempos'), (lg.Programa(ligado=300, repouso=10), 'tempos'), (lg.Programa(repouso=5, inicio=(5.1, 0, 0)), 'tempos')):
            b.avisos.clear(); self.assertTrue(b.l.arma(p)); b.anda(0.5)
            if campo == '10%' and b.l.estado.fase != 1: b.l.para(); b.anda(0.5); n = b.v.e['armadas']; continue       # 100 Hz com 500 us é exatamente 10%: vale
            self.assertTrue(b.avisos and campo in b.avisos[0], (p, b.avisos)); self.assertEqual(b.v.e['armadas'], n)
        for p in (lg.Programa(duracao=301), lg.Programa(duracao=0), lg.Programa(canais=()), lg.Programa(frequencia=300), lg.Programa(ligado=9999), lg.Programa(subida=-1), lg.Programa(inicio=(-1, 0, 0)), lg.Programa(ligado=0.25), lg.Programa(subida=0.04), lg.Programa(repouso=1.33), lg.Programa(inicio=(0, 0.55, 0)), lg.Programa(toque=True, ligado=0, descida=2), lg.Programa(toque=True, ligado=0, subida=1), lg.Programa(toque=True, ligado=0.4)): self.assertTrue(p.problema()); self.assertFalse(b.l.arma(p))
        for p in (lg.Programa(ligado=0.3, subida=0.1, descida=0.7, repouso=1.1), lg.Programa(ligado=0, descida=2), lg.Programa(ligado=0.1), lg.Programa(toque=True, ligado=0.5), lg.Programa(toque=True, ligado=0.2, subida=0.3)): self.assertIsNone(p.problema())
        self.assertIn('ao menos 0,5 s em Ligado firme', lg.Programa(toque=True, ligado=0.4).problema()); self.assertIn('ao menos 1,1 s', lg.Programa(toque=True, ligado=1, frequencia=1).problema()); self.limpa(b)
    def test_por_toque_curto_demais(self):
        """Por toque, o PC recusa exatamente o que a placa recusa: contração sem tempo de a corrente sair do zero, ou sem um pulso certo com a força inteira."""
        b = self.banca().pronta(); l = b.l; disse = []; l._resposta = lambda d: (d[0] == q.PROGRAMA and disse.append(d[1]), l._pendentes.clear())
        for f in (1, 2, 5, 9, 10, 35, 100):
            for s in (0, 0.2, 0.5, 2):
                justo = lg.Programa(toque=True, frequencia=f, subida=s).firme_minimo; self.assertGreater(justo, 1)
                for x in (justo - 1, justo):
                    p = lg.Programa(toque=True, frequencia=f, subida=s, ligado=x / 10, repouso=1); disse.clear(); l._ordem(q.PROGRAMA, p.bytes()); self.assertTrue(b.anda(0.3, lambda: disse)); self.assertEqual((disse, p.problema() is None), ([0 if x == justo else 3], x == justo), (f, s, x))
        self.limpa(b)
    def test_palavras_explicadas(self):
        """O termo que a pessoa pode não conhecer, se aparece numa ficha, está explicado em "palavras"."""
        b = programas.Biblioteca(); fichas, palavras = str(b.programas).lower() + ' hz µs', b.palavras.lower()
        for t in ('extensores', 'flexores', 'preensão', 'destreza', 'nota geral', 'isquêmico', 'ponto motor', 'falso', 'hz', 'µs', 'subida'): self.assertTrue(t in palavras or t not in fichas, t)
        for d in ('10 20 30', 'M 1', 'M 1 2 C 1 2 3 4 5', 'M 1 2 Q 1 2 3', 'M 1 2 L 3 4', 'M 1 2 C 1 2 3 4 5 x', '', 'M 1 2 C'): self.assertRaises(ValueError, programas.traco, d)
        self.assertEqual(programas.traco('M 1 -2.5 C 1 2 3 4 5 6 7 8 9 10 11 12 Q 1 2 3 4 Z'), [('M', [1, -2.5]), ('C', [*range(1, 13)]), ('Q', [1, 2, 3, 4]), ('Z', [])])

    def test_falha(self):
        b = self.banca().pronta(); b.pulsa(4); b.v.diz('defeito apaga_saude 1 1'); b.anda(0.5); self.assertEqual(b.l.estado.fase, 7); self.assertTrue(any('canal 1 travou' in a.lower() for a in b.avisos), b.avisos)
        self.assertFalse(b.l.testa() or b.l.arma(lg.Programa())); self.assertTrue(b.l.reconhece()); b.anda(0.5); self.assertEqual((b.l.estado.fase, b.l.estado.testada), (1, False)); self.parada(b)

    # ---- por toque ----
    def por_toque(self, **x):
        b = self.banca().pronta(); self.assertTrue(b.l.arma(lg.Programa(**{**dict(ligado=4, repouso=4, subida=1, descida=1, canais=(1, 2), toque=True), **x}))); self.assertTrue(b.anda(3, lambda: b.l.pode(4)))
        self.assertFalse(b.l.toca(1), 'armada ainda não contrai'); self.assertTrue(b.l.inicia()); self.assertTrue(b.anda(2, lambda: b.l.estado.fase == 5)); return b
    def pulsos(self, b): return [int(x) for x in b.v.e['pulsos'].split(',')]
    def test_por_toque(self):
        b = self.por_toque(inicio=(0, 1.5, 0)); self.assertIn('toque=1 ciclo=100 sessao=300 canal1=1,1,200,0,10,40,10 canal2=1,1,200,15,10,40,10', b.v.programa())
        self.assertTrue(b.l.estado.por_toque); self.assertFalse(b.l.corrente(1, 200), 'sem contração não sobe'); n = self.pulsos(b); b.anda(8); self.assertEqual(self.pulsos(b), n, 'sem toque não há pulso')
        self.assertFalse(b.l.toca(3), 'canal fora do ensaio'); self.assertTrue(b.l.toca(1)); self.assertTrue(b.anda(0.3, lambda: not b.l.esperando)); self.assertFalse(b.l.toca(1), 'segundo clique antes do ESTADO'); self.assertTrue(b.anda(0.4, lambda: b.l.estado.canais[0].ligado)); self.assertTrue(b.l.corrente(1, 200)); b.anda(0.5); self.assertEqual(b.l.estado.canais[0].pedida, 200)
        self.assertIn(b.l.estado.canais[0].falta_s, (9, 10)); b.anda(6); self.assertFalse(b.l.estado.canais[0].ligado); self.assertFalse(b.l.corrente(1, 400)); self.assertFalse(b.l.toca(1)); self.assertTrue(b.l.corrente(1, 100), 'baixar vale sempre')
        m = self.pulsos(b); self.assertGreater(m[0], n[0] + 50); self.assertEqual(m[1:], n[1:]); self.assertTrue(b.anda(5, lambda: b.l.pronto(1))); b.anda(20); self.assertEqual(self.pulsos(b), m, 'não repete sozinho')
        self.assertTrue(b.l.toca(1)); b.anda(2); self.assertTrue(b.l.toca()); self.assertTrue(b.anda(1.5, lambda: not b.l.estado.canais[0].ligado)); self.assertIn(b.l.estado.canais[0].falta_s, (4, 5)); self.assertEqual(b.avisos[-1].count('descanso'), 0)
        b.l.para(); b.anda(0.1); self.parada(b); b.anda(0.4); self.assertFalse(b.l.toca(1) or b.l.toca()); self.limpa(b)
    def test_soltar_desiste_da_barra(self):
        """O ponto da barra acaba em "Soltar": o clique seguinte contrai, no máximo, com a corrente que já saiu."""
        b = self.por_toque(ligado=6, repouso=2); l = b.l; maior = lambda: max(int(x) for x in b.v.e['alvo'].split(','))
        for c in (1, 2):
            self.assertTrue(b.anda(8, lambda: l.pronto(c)) and l.toca(c)); self.assertTrue(b.anda(1, lambda: l.estado.canais[c - 1].puxa)); self.assertTrue(l.pega(c) and l.leva(c, 4000)); l.larga(c); self.assertTrue(b.anda(5, lambda: l.estado.canais[c - 1].pedida >= 550)); self.assertTrue(l.toca())
            self.assertIsNone(l.destino[c - 1]); self.assertTrue(b.anda(6, lambda: l.pronto(c))); v = maior(); self.assertTrue(450 <= v // 10 <= 750, v); self.assertTrue(l.toca(c)); b.anda(5); self.assertEqual(maior(), v, 'subiu sem ninguém pedir'); self.assertEqual(l.ponto(c), v // 10)
            self.assertTrue(b.anda(8, lambda: l.pronto(c))); self.assertTrue(l.toca(c)); self.assertTrue(b.anda(1, lambda: l.estado.canais[c - 1].puxa)); self.assertTrue(l.pega(c) and l.leva(c, 3000)); b.anda(0.3); self.assertTrue(l.toca()); self.assertFalse(l.leva(c, 3500), 'a barra ainda na mão também larga'); b.anda(9); self.assertLess(maior(), 12000); self.assertTrue(l.passo(c, None)); b.anda(0.4)
        self.limpa(b)
    def test_contrair_leva_a_descida(self):
        """A mão baixou a barra duas vezes e logo clicou no canal: a segunda descida esperava a vez, e sai antes do clique, que espera a resposta. A contração já começa com ela."""
        for c in (1, 2):
            b = self.ativa(ligado=4, repouso=1, toque=True); self.assertTrue(b.l.toca(c)); self.arrasta(b, c, 1500); self.assertTrue(b.anda(6, lambda: self.alvo(b, c) == 1500)); self.assertTrue(b.anda(9, lambda: b.l.pronto(c) and b.l.pronto(3 - c)))
            self.assertTrue(b.l.pega(c) and b.l.leva(c, 1200) and b.l.leva(c, 300)); b.l.larga(c); n = len(b.mandou); sai = lambda: [t for t in (q.abre(q.base64.b64decode(x.strip()[1:] + b'==', b'-_')).tipo for _, x in b.mandou[n:]) if t != q.VIVO]; self.assertTrue(b.l.toca(3 - c), 'mesmo que o clique seja no outro canal'); self.assertEqual(sai(), [q.CORRENTE]); b.anda(0.1); self.assertEqual(sai(), [q.CORRENTE, q.DISPARAR])
            b.anda(0.5); self.assertEqual((self.alvo(b, c), b.l.destino[c - 1]), (300, None)); self.assertTrue(b.anda(9, lambda: b.l.pronto(c))); self.assertTrue(b.l.pega(c) and b.l.leva(c, 200) and b.l.leva(c, 100) and b.l.leva(c, 0)); self.assertTrue(b.l.toca(c)); b.anda(1); self.assertEqual(self.alvo(b, c), 0); self.limpa(b)
    def test_contrair_espera_a_descida(self):
        """O clique em contrair logo depois de baixar. Com a descida perdida no cabo, a contração não vem com a corrente antiga: tudo para. "Soltar" e parar acabam a espera."""
        def cheia(): b = self.ativa(ligado=4, repouso=1, toque=True); self.assertTrue(b.l.toca(1)); self.arrasta(b, 1, 1500); self.assertTrue(b.anda(6, lambda: self.alvo(b) == 1500)); self.assertTrue(b.anda(9, lambda: b.l.pronto(1))); return b
        for atraso in (0, 60, 200):
            b = cheia(); b.ida = b.volta = atraso; self.arrasta(b, 1, 300); n = self.pulsos(b)[0]; self.assertTrue(b.l.toca(1)); vistos = set()
            for _ in range(75): b.anda(0.02); self.pulsos(b)[0] > n and vistos.add(self.alvo(b))
            self.assertEqual(vistos, {300}, atraso); self.limpa(b)
        b = cheia(); n = self.pulsos(b); b.corta = True; self.arrasta(b, 1, 300); self.assertTrue(b.l.toca(1)); b.corta = False; b.anda(0.9); self.assertEqual((self.pulsos(b), b.l.parada), (n, None)); b.anda(0.4); self.assertIn('A placa não respondeu a uma ordem. Mandei parar.', b.avisos); b.anda(1); self.assertEqual(self.pulsos(b), n); self.parada(b); self.limpa(b)
        for acaba in (lambda l: l.toca(), lambda l: l.para()):
            b = cheia(); b.ida = b.volta = 60; n = self.pulsos(b); self.arrasta(b, 1, 300); self.assertTrue(b.l.toca(1)); b.anda(0.04); self.assertTrue(b.l.esperando); acaba(b.l); self.assertEqual(b.l._toque, ()); b.anda(2); self.assertEqual((self.pulsos(b), b.l._toque), (n, ())); self.limpa(b)
    def test_contrair_logo_depois_de_um_botao(self):
        """"−" ou "Zerar", em qualquer canal, e logo contrair: o clique vale, espera a resposta e já começa com a corrente nova."""
        for cabo in (0, 20, 60, 200):
            b = self.ativa(ligado=4, repouso=1, toque=True, duracao=290); l = b.l; self.assertTrue(l.toca(1)); self.arrasta(b, 1, 1000); self.assertTrue(b.anda(6, lambda: self.alvo(b) == 1000)); b.ida = b.volta = cabo
            for canal, quanto, fica in ((1, -50, 950), (2, None, 950), (1, -50, 900), (1, None, 0)):
                quem = cabo, canal, quanto; self.assertTrue(b.anda(9, lambda: l.pronto(1))); b.anda(0.5); self.assertTrue(l.passo(canal, quanto)); self.assertTrue(l.pronto(1) and l.toca(1), quem); self.assertFalse(l.pronto(1) or l.toca(1), 'um clique só'); self.assertTrue(b.anda(1.2, lambda: self.bits(b) & 4), quem); self.assertEqual(self.alvo(b), fica, quem)
            self.limpa(b)
    def test_contrair_que_espera_e_cancelado(self):
        """O clique espera a descida, e a janela sai da frente, ou a placa fica 1 s sem dar notícia: a contração não vem, nem depois."""
        def espera(engasgo=0, antes=0.0): b = self.ativa(ligado=4, repouso=0, toque=True); l = b.l; self.assertTrue(l.toca(1)); self.arrasta(b, 1, 800); self.assertTrue(b.anda(6, lambda: self.alvo(b) == 800)); self.assertTrue(b.anda(9, lambda: l.pronto(1))); b.anda(0.1); b.volta = engasgo; b.anda(antes); return b, l, self.pulsos(b)[0]
        b, l, n = espera(); b.ida = b.volta = 60; self.arrasta(b, 1, 300); self.assertTrue(l.toca(1) and l.toque_espera); self.assertTrue(l.sai()); self.assertFalse(l.toque_espera or l.sai()); b.anda(2); self.assertEqual((self.pulsos(b)[0], self.alvo(b)), (n, 300), 'a descida vale'); self.limpa(b)
        caladas = 0
        for engasgo in (700, 800, 900):
            for antes in (0.2, 0.4, 0.6):
                b, l, n = espera(engasgo, antes); quem = engasgo, antes
                if not l._ouve: continue
                self.arrasta(b, 1, 300)
                if not l.toca(1): continue
                b.anda(2.8); disse = b.avisos.count(lg.DEMOROU); caladas += disse; self.assertLessEqual(disse, 1); parou = any('Mandei parar' in a for a in b.avisos); self.assertNotEqual(self.pulsos(b)[0] > n, disse > 0 or parou, (quem, b.avisos[-3:]))
        self.assertGreater(caladas, 2)
        # a resposta chega, mas a tela já está sem ESTADO há 1 s
        b, l, n = espera(); b.anda(0.3); self.arrasta(b, 1, 300); self.assertTrue(l.toca(1)); l._visto -= lg.CALADA_S; b.anda(0.02); self.assertEqual((b.avisos.count(lg.DEMOROU), l.toque_espera), (1, False)); b.anda(2); self.assertEqual(self.pulsos(b)[0], n)
    def test_vai_contrair(self):
        """Canal que começa mais tarde: já conta como contraindo desde o clique, e soltar cancela antes de começar."""
        b = self.por_toque(inicio=(0, 3, 0)); l = b.l; quem = lambda: [l.contraindo(c) for c in (1, 2, 3)]; self.assertEqual(quem(), [False] * 3); n = self.pulsos(b)
        self.assertTrue(l.toca(2)); self.assertTrue(b.anda(0.5, lambda: l.contraindo(2))); self.assertFalse(l.estado.canais[1].ligado); b.anda(1.5); self.assertEqual(quem(), [False, True, False]); self.assertTrue(l.toca()); b.anda(0.4); self.assertEqual(quem(), [False] * 3); b.anda(6); self.assertEqual(self.pulsos(b), n)
        self.assertTrue(b.anda(6, lambda: l.pronto(1, 2))); self.assertTrue(l.toca(1, 2)); b.anda(0.4); self.assertEqual(quem(), [True, True, False]); visto = set(); fim = b.anda(12, lambda: visto.add(tuple(quem())) or not any(quem())); self.assertTrue(fim); self.assertEqual(visto, {(True, True, False), (False, True, False), (False, False, False)}); self.limpa(b)
        # até o primeiro pulso, por mais que demore e por mais curta que seja a contração
        b = self.por_toque(ligado=0.5, subida=0.5, descida=0.5, repouso=4, inicio=(0, 3.5, 0)); l = b.l; self.assertTrue(l.toca(2)); self.assertTrue(b.anda(0.5, lambda: l.contraindo(2))); t = b.v.ms
        while not l.estado.canais[1].ligado: b.anda(0.02); self.assertTrue(l.contraindo(2), b.v.ms - t); self.assertLess(b.v.ms - t, 4500)
        self.assertGreater(b.v.ms - t, 2800); self.assertTrue(b.anda(2.2, lambda: not l.contraindo(2))); self.limpa(b)
    def test_toque_no_ciclo_nao_vale(self):
        b = self.banca().pronta(); b.pulsa(4); self.assertFalse(b.l.estado.por_toque or b.l.toca(1) or b.l.toca()); b.l._ordem(q.DISPARAR, b'\1'); b.anda(0.2); self.assertIn(textos.RESULTADO[2], b.avisos); self.assertEqual(b.l.estado.fase, 5); self.limpa(b)
    def test_toque_recusado_e_dito(self):
        b = self.por_toque(); b.l.toca(1); b.anda(0.3)
        for ordem, dados, r in ((q.DISPARAR, b'\1', 17), (q.DISPARAR, b'\4', 11), (q.CORRENTE, b'\1\x64\0', 18)): b.l._ordem(ordem, dados); b.anda(0.2); self.assertIn(textos.RESULTADO[r], b.avisos)
        self.limpa(b)
    def test_sequencia_por_toque(self):
        t = 'modo toque\ncanais 1 2\nligado 2\nrepouso 1\nsubida 0.5\ndescida 0.5\ninicio 2 0.5\ntoque 1\ncorrente 1 2\ncorrente 1 4\nespera 1\ntoque 2\nespera 0.6\ncorrente 2 2\ntoque 1\nespera 1\nsolta\nespera 1\ntoque 1 2\nespera 3\n'
        p, s = sequencia.le(t); self.assertEqual((p.toque, p.inicio, s[0], s[4], s[9], s[11]), (True, (0, 0.5, 0), ('toque', 1), ('toque', 2), ('solta',), ('toque', 1, 2)))
        b = self.banca().pronta(); self.assertTrue(b.l.arma(p)); b.seq = sequencia.Sequencia(b.l, s); toques = []; toca = b.l.toca; b.l.toca = lambda *c: toca(*c) and (toques.append((round(b.v.ms / 1000, 1), c)) or True)
        self.assertTrue(b.anda(40, lambda: b.seq.fim)); self.assertEqual(b.seq.fim, 'fim da sequência'); self.assertEqual([c for _, c in toques], [(1,), (2,), (1,), (), (1, 2)]); self.assertGreaterEqual(toques[2][0] - toques[0][0], 1.2, "o descanso de 1 s vale também depois de soltar"); b.anda(0.3); self.parada(b); self.limpa(b)
        for t in ('ligado 1\ntoque 1\ncorrente 1 2\nespera 3', 'ligado 1\ndescida 4\ntoque 1\ncorrente 1 2\nespera 2'):        # no descanso e no meio da rampa de descida
            p, s = sequencia.le('modo toque\n' + t + '\ncorrente 1 4\nespera 9'); b = self.banca().pronta(); b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.anda(12, lambda: b.seq.fim); self.assertIn('o canal 1 não estava contraindo', b.seq.fim or '', t); self.assertEqual(b.l.estado.canais[0].ligado, 'descida' in t, 'desiste já na rampa, sem esperar o fim dela'); b.anda(0.3); self.parada(b)
        sobe = lambda c, ate=20: ''.join(f'corrente {c} {k}\n' for k in range(2, ate + 1, 2)); curta = r'^a contração acabou e o canal %d ficou em %s mA, abaixo dos %s mA pedidos\. Cada 5 mA levam 1 s$'
        for t, quer in (('ligado 3\ntoque 1\n' + sobe(1) + 'espera 6\ntoque 1\nespera 5', curta % (1, r'1\d(,\d+)?', 20)), ('ligado 3\ntoque 2\n' + sobe(2) + 'espera 6\ntoque 2\nespera 5', curta % (2, r'1\d(,\d+)?', 20)), ('ligado 3\ntoque 1\n' + sobe(1) + 'solta\nespera 9', curta % (1, r'[\d,]+', 20)), ('canais 1 2\nligado 4\ntoque 1\ncorrente 1 1,5\ntoque 2\nespera 1', curta % (1, r'[\d,]+', '1,5')),
                        ('ligado 6\ntoque 1\n' + sobe(1) + 'espera 9\ntoque 1\nespera 5\ncorrente 1 12\nespera 9', '^fim da sequência$')):
            p, s = sequencia.le('modo toque\nrepouso 2\ncanais 1 2\n' + t); b = self.banca().pronta(); b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.anda(60, lambda: b.seq.fim); self.assertRegex(b.seq.fim or '', quer, t); b.anda(0.3); self.parada(b)

    # ---- cabo ruim, mensagens falsas e PC que trava ----
    def diz(self, b, tipo, dados, conta=None, chave=None):
        """Uma mensagem como se viesse da placa."""
        b.l.recebe(q.linha(q.monta(b.l._sessao if chave is None else chave, b'D', tipo, b.l._da_placa + 1 if conta is None else conta, dados)))
    def resposta(self, tipo, r, conta, extra=0): return struct.pack('<2B2I', tipo, r, conta, extra)
    def parado(self, b, fase=1): return bytes([fase]) + bytes(lg.ESTADO_N - 1)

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
    # ---- a barra de corrente ----
    def ativa(self, **x):
        b = self.banca().pronta(); self.ensaia(b, **x); return b
    def ensaia(self, b, **x):
        self.assertTrue(b.anda(12, lambda: b.l.pode(1) and not b.l.estado.espera_s)); self.assertTrue(b.l.arma(lg.Programa(**{**dict(ligado=4, repouso=4, canais=(1, 2)), **x}))); self.assertTrue(b.anda(3, lambda: b.l.pode(4))); self.assertTrue(b.l.inicia()); self.assertTrue(b.anda(2, lambda: b.l.pode(5)))
    def arrasta(self, b, canal, ate): self.assertTrue(b.l.pega(canal)); self.assertTrue(b.l.leva(canal, ate)); b.l.larga(canal)
    def alvo(self, b, canal=1): return int(b.v.e['alvo'].split(',')[canal - 1]) // 10
    def bits(self, b, canal=1): return int(b.v.e['avisos'].split(',')[canal - 1])
    def test_barra_sobe_aos_poucos(self):
        b = self.ativa(ligado=20, repouso=0); self.assertFalse(b.l.leva(1, 2000), 'sem pegar, nada'); self.assertFalse(b.l.pega(3), 'canal fora do ensaio'); b.mandou.clear(); self.arrasta(b, 1, 2000); t = b.v.ms; self.assertEqual((b.l.ponto(1), b.l.estado.canais[0].pedida), (2000, 0)); antes = 0; subiu = []
        while self.alvo(b) < 2000:
            b.anda(0.02); a = self.alvo(b); self.assertLessEqual(a - antes, 50 if antes else 100); a > antes and subiu.append(b.v.ms); antes = a; self.assertLessEqual(len(b.l._pendentes), 1); self.assertLess(b.v.ms - t, 5000)
        self.assertGreaterEqual(b.v.ms - t, 3800, '5 mA por segundo'); self.assertGreaterEqual(min(y - x for x, y in zip(subiu, subiu[1:])), 80); b.anda(0.3); self.assertEqual((b.l.destino[0], b.l.estado.canais[0].pedida, b.l.estado.canais[0].agora), (None, 2000, 2000)); self.assertEqual(b.tipos().count(q.CORRENTE), 39); b.anda(3); self.assertEqual(self.alvo(b), 2000)
        # para baixo na hora, no máximo uma ordem a cada 100 ms, e a última sempre
        b.l.pega(1); b.mandou.clear(); t = b.v.ms
        for k in range(1950, 450, -50): self.assertTrue(b.l.leva(1, k)); b.anda(0.02)
        b.l.larga(1); self.assertTrue(b.anda(0.2, lambda: self.alvo(b) == 500)); self.assertLessEqual(b.tipos().count(q.CORRENTE), 8); b.anda(1); self.assertEqual((self.alvo(b), b.l.destino[0]), (500, None))
        for pede, fica in ((40, 0), (60, 100), (330, 350), (320, 300), (9000, 5000), (-5, 0)): self.assertTrue(b.l.pega(1)); self.assertTrue(b.l.leva(1, pede)); self.assertEqual(b.l.ponto(1), fica, pede)
        b.anda(0.3); self.assertEqual(self.alvo(b), 0); self.assertEqual([a for a in b.avisos if 'sobe' in a or 'maior' in a], []); self.limpa(b)
    def test_barra_so_sobe_no_tempo_ligado(self):
        b = self.ativa(subida=0.5, descida=0.5); self.arrasta(b, 1, 4000); antes, fora, t = self.alvo(b), 0, b.v.ms
        while self.alvo(b) < 4000: b.anda(0.02); fora = 0 if self.bits(b) & 4 else fora + 20; a = self.alvo(b); self.assertFalse(a > antes and fora > 300, fora); antes = a; self.assertLess(b.v.ms - t, 25000)
        self.assertGreater(b.v.ms - t, 9000, 'coube em uma contração só'); self.limpa(b)
    def test_barra_baixa_quando_a_carga_acaba_de_soltar(self):
        """A placa já zerou o canal e a tela ainda não sabe: arrastar para 2 mA não pode virar uma subida de zero a 2 mA."""
        b = self.ativa(ligado=60, repouso=0, duracao=290); cegas = 0
        for k in range(8):
            b.v.diz('ohms 1 470'); b.anda(0.3); self.arrasta(b, 1, 1200); self.assertTrue(b.anda(9, lambda: self.alvo(b) == 1200)); b.anda(0.6 + 0.04 * k); b.v.diz('ohms 1 0'); self.assertTrue(b.anda(2, lambda: self.bits(b) & 2)); n = len(b.avisos)
            if not b.l.estado.canais[0].solto: cegas += 1; self.arrasta(b, 1, 150 + 10 * (k % 6)); b.anda(0.02); self.assertEqual(self.alvo(b), 0, k)
            b.anda(1); self.assertEqual((self.alvo(b), self.bits(b) & 2, b.l.estado.canais[0].solto, b.l.destino[0], b.avisos[n:]), (0, 2, True, None, []), k)
        self.assertGreater(cegas, 3); self.limpa(b)
        # a notícia se perdeu no cabo, e a placa já respondeu a uma ordem do outro canal: a corrente cita o ESTADO que está na tela, e não essa resposta
        for pede in (150, 200):
            b = self.ativa(ligado=60, repouso=0); self.arrasta(b, 1, 1200); self.assertTrue(b.anda(9, lambda: self.alvo(b) == 1200)); b.anda(0.6); ouve = b.l._quadro; b.l._quadro = lambda x: x.tipo == q.ESTADO or ouve(x); b.v.diz('ohms 1 0'); self.assertTrue(b.anda(0.6, lambda: self.bits(b) & 2)); b.anda(0.26)      # com o ESTADO que conta que soltou já perdido
            self.assertTrue(b.l.corrente(2, 100)); self.assertTrue(b.anda(0.1, lambda: not b.l._pendentes)); self.assertGreater(b.l._da_placa, b.l._do_estado); self.assertFalse(b.l.estado.canais[0].solto); self.arrasta(b, 1, pede); b.anda(0.06); b.l._quadro = ouve; b.anda(1); self.assertEqual((self.alvo(b), self.bits(b) & 2, b.l.estado.canais[0].solto, b.l.destino[0]), (0, 2, True, None), pede); self.limpa(b)
        # um ensaio que baixa o canal nesse instante acaba dizendo o que houve
        b = self.ativa(ligado=60, repouso=0); self.arrasta(b, 1, 1200); self.assertTrue(b.anda(9, lambda: self.alvo(b) == 1200)); b.anda(0.6); soube = []; b.l.avisou = lambda c, bits: soube.append((c, bits)); b.l.negada = lambda *x: soube.append(x)
        b.v.diz('ohms 1 0'); self.assertTrue(b.anda(2, lambda: self.bits(b) & 2)); self.assertFalse(b.l.estado.canais[0].solto); self.assertTrue(b.l.corrente(1, 200)); b.anda(0.06); self.assertEqual((soube, self.alvo(b)), ([(0, 2)], 0))
    def test_descida_que_esperava_a_vez(self):
        """Duas descidas seguidas, e a segunda ainda espera a vez quando a contração acaba. A 2 pulsos por segundo o último pulso foi mais fraco, e a placa guarda menos que o ponto. Ele não vira subida na contração seguinte."""
        viu = 0
        for k in range(12):
            b = self.ativa(toque=True, frequencia=2, subida=0, ligado=2, descida=0, repouso=1); l = b.l; b.anda(0.04 * (k % 6)); self.assertTrue(l.toca(1)); self.assertTrue(b.anda(0.4, lambda: self.bits(b) & 4)); t0 = b.v.ms; self.assertTrue(b.anda(0.4, lambda: l.estado.canais[0].puxa)); self.arrasta(b, 1, 3000)
            b.anda((1930 + 20 * (k // 6) - (b.v.ms - t0)) / 1000); v = l.estado.canais[0].pedida; self.assertTrue(l.pega(1) and l.leva(1, v - 50)); b.anda(0.02); self.assertTrue(l.leva(1, v - 100)); l.larga(1); b.anda(0.8); ficou = self.alvo(b)
            if ficou >= v - 100: continue
            viu += 1; self.assertIsNone(l.destino[0], k); self.assertTrue(b.anda(9, lambda: l.pronto(1)) and l.toca(1)); b.anda(1.8); self.assertLessEqual(self.alvo(b), ficou, k); self.limpa(b)
        self.assertGreater(viu, 8)
    def test_barra_dois_canais(self):
        b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 1500); self.arrasta(b, 2, 1000); b.anda(1); self.assertLessEqual(abs(self.alvo(b) - self.alvo(b, 2)), 100); self.assertTrue(b.anda(6, lambda: (self.alvo(b), self.alvo(b, 2)) == (1500, 1000)))
        # os botões do outro canal não perdem o clique por causa das ordens da barra
        self.arrasta(b, 1, 4000)
        for k in range(12): b.anda(0.02 * (k % 6 + 1)); self.assertTrue(b.l.pode(5)); v = b.l.estado.canais[1].pedida; self.assertTrue(b.l.passo(2, 50)); self.assertTrue(b.anda(0.1, lambda: b.l.estado.canais[1].pedida == v + 50))
        # resposta lenta: uma ordem por vez, um passo de cada canal
        for c in (1, 2): b.l.passo(c, None)
        b.anda(0.5); b.ida = b.volta = 60; self.arrasta(b, 1, 4000); self.arrasta(b, 2, 4000)
        for _ in range(200): b.anda(0.02); self.assertLessEqual(len(b.l._pendentes), 1); self.assertLessEqual(abs(self.alvo(b) - self.alvo(b, 2)), 100)
        self.assertGreater(self.alvo(b), 500); self.limpa(b)
    def test_barra_ordem_recusada(self):
        def nega(b, r): b.l._resposta(struct.pack('<2B2I', q.CORRENTE, r, next(iter(b.l._pendentes)), r in (10, 15)))
        def sobe(**x): b = self.ativa(ligado=20, repouso=0); b.volta = 60; self.arrasta(b, 1, 3000); b.anda(0.5); self.assertTrue(b.anda(0.3, lambda: b.l._pendentes)); return b
        for r in textos.RESULTADO: b = sobe(); n = len(b.avisos); nega(b, r); self.assertEqual(b.l.destino[0], 3000 if r == 18 else None, r); self.assertEqual(len(b.avisos) - n, r not in (2, 4, 18), r); r in (10, 15) and self.assertIn('canal 1 chegou ao limite de tensão', b.avisos[-1]); self.limpa(b)
        # no limite, sem largar: a mão que continua subindo não pede mais nada, mesmo antes de o ESTADO contar. Pegar de novo vale
        b = sobe(); self.assertTrue(b.l.pega(1) and b.l.leva(1, 3000)); nega(b, 10); tem = b.l.estado.canais[0].pedida; self.assertTrue(b.l.leva(1, 3500)); self.assertEqual((b.l.ponto(1), b.l.estado.canais[0].saturado), (tem, False)); b.l.larga(1); self.assertTrue(b.l.pega(1) and b.l.leva(1, 3500)); self.assertEqual(b.l.ponto(1), 3500); self.limpa(b)
        # a mão já está mais embaixo, e essa descida esperava a vez: ela sai na hora, qualquer que seja a recusa
        for r in (3, 10, 15, 18): b = sobe(); self.assertTrue(b.l.pega(1) and b.l.leva(1, 200) and b.l.leva(1, 100)); self.assertEqual(b.l.menor(1), 200); nega(b, r); self.assertEqual(b.l.menor(1), 100, r); b.anda(0.5); self.assertEqual((self.alvo(b), b.l.destino[0]), (100, None), r); self.limpa(b)
        # a placa já tem menos do que esta descida pedia: a tela não volta para o valor de antes
        for r in (10, 15, 18):
            b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 2000); self.assertTrue(b.anda(8, lambda: self.alvo(b) == 2000 and b.l.destino[0] is None)); b.volta = 60; self.assertTrue(b.l.pega(1) and b.l.leva(1, 900)); self.assertEqual(b.l.estado.canais[0].pedida, 2000); nega(b, r); self.assertEqual(b.l.estado.canais[0].pedida, 900, r); self.limpa(b)
        # por um botão a recusa aparece, menos quando a carga soltou: o ESTADO conta
        for extra, conta in ((0, 1), (2, 0)): b = self.ativa(ligado=20, repouso=0); self.assertTrue(b.l.corrente(1, 200)); n = len(b.avisos); b.l._resposta(struct.pack('<2B2I', q.CORRENTE, 2, next(iter(b.l._pendentes)), extra)); self.assertEqual(len(b.avisos) - n, conta, extra)
    def test_barra_descida_no_limite(self):
        """A mão baixa a barra perto da hora em que a placa chega ao limite de tensão, com um passo da subida ainda no cabo: a corrente vai para onde a mão foi."""
        for atraso in (0, 40, 80):
            b = self.ativa(ligado=60, repouso=0, duracao=290); b.v.diz('ohms 1 2400'); b.ida = b.volta = atraso; sabia = 0; limites = lambda: len([a for a in b.avisos if 'canal 1 chegou ao limite de tensão' in a])
            for k in range(9):
                self.assertTrue(b.l.pega(1) and b.l.leva(1, 4000)); self.assertTrue(b.anda(15, lambda: self.bits(b) & 1)); b.anda(0.04 * k); sabia += b.l.estado.canais[0].saturado; self.assertTrue(b.l.leva(1, 900) and b.l.leva(1, 500), (atraso, k)); b.l.larga(1); b.anda(0.7); self.assertEqual((self.alvo(b), b.l.destino[0], b.l.estado.canais[0].saturado), (500, None, False), (atraso, k))
                # o mesmo, sem largar: a mão que volta para cima não sobe mais nada
                self.assertTrue(b.l.pega(1) and b.l.leva(1, 4000)); self.assertTrue(b.anda(15, lambda: self.bits(b) & 1)); b.anda(0.04 * k); self.assertTrue(b.l.leva(1, 500)); b.anda(0.7); self.assertTrue(b.l.leva(1, 1200)); b.anda(1.6); self.assertEqual(self.alvo(b), 500, (atraso, k)); b.l.larga(1); self.assertEqual(limites(), 2 * k + 2, 'um limite, uma linha')
            self.assertTrue(0 < sabia < 9, sabia); self.limpa(b)
        # com a barra parada na mão: a tela mostra o que ficou, e dali em diante ela só baixa, até ser pega de novo
        b = self.ativa(ligado=60, repouso=0); b.v.diz('ohms 1 2400'); self.assertTrue(b.l.pega(1) and b.l.leva(1, 4000)); self.assertTrue(b.anda(15, lambda: b.l.estado.canais[0].saturado)); b.anda(0.4); v = self.alvo(b); self.assertEqual(b.l.ponto(1), v)
        for pede, fica in ((4500, v), (800, 800), (3000, 800), (600, 600)): self.assertTrue(b.l.leva(1, pede), pede); b.anda(0.8); self.assertEqual((self.alvo(b), b.l.ponto(1)), (fica, fica), pede)
        b.l.larga(1); self.arrasta(b, 1, 1000); b.anda(1.5); self.assertEqual(self.alvo(b), 1000)
        n = limites(); self.assertEqual(n, 1)
        def no_limite(ponto): b.l.larga(1); self.assertTrue(b.l.pega(1) and b.l.leva(1, ponto)); self.assertTrue(b.anda(15, lambda: b.l.estado.canais[0].saturado)); b.anda(0.4)
        for ponto in (1550, 1600, 4000):                                        # também com a corrente já no ponto quando o limite chega
            no_limite(ponto)
            for pede, fica in ((1000, 1000), (1400, 1000)): self.assertTrue(b.l.leva(1, pede)); b.anda(1.5); self.assertEqual(self.alvo(b), fica, (ponto, pede))
            no_limite(ponto); b.l.larga(1); self.assertTrue(b.l.pega(1)); b.anda(0.5)      # pegar de novo, ainda no limite, vale para os dois lados
            for pede in (1000, 1400): self.assertTrue(b.l.leva(1, pede)); b.anda(1.5); self.assertEqual(self.alvo(b), pede, ponto)
        self.assertEqual(limites(), n + 6); self.limpa(b)
    def test_barra_no_limite_a_mao_que_volta(self):
        """No limite de tensão a mão baixa e volta um pouco para cima sem soltar, antes de a tela saber: a corrente fica embaixo, e o registro ganha uma linha. Pegando de novo, sobe."""
        for cabo in ((0, 0), (10, 10), (20, 20), (60, 60)):
            b = self.ativa(ligado=60, repouso=0, duracao=290); b.v.diz('ohms 1 2400'); b.ida, b.volta = cabo; l = b.l; cegas = 0
            def olha(): self.assertTrue(l.pode_escolher(1) or l.destino[0] is None or l.destino[0] <= l.menor(1), (cabo, k, 'a tela já sabe do limite, e sobrou um ponto de subida'))
            for k in range(9):
                quem = cabo, k; n = len(b.avisos); self.assertTrue(l.pega(1) and l.leva(1, 4000)); self.assertTrue(b.anda(15, lambda: self.bits(b) & 1)); b.anda(0.04 * (k % 3)); cegas += not l.estado.canais[0].saturado
                self.assertTrue(l.leva(1, 500)); b.anda(0.02 * (k // 3)); self.assertTrue(l.leva(1, 1200)); b.anda(1.5, olha); self.assertEqual((self.alvo(b), l.ponto(1), l.destino[0], l.presa(1)), (500, 500, None, True), quem); self.assertEqual([('canal 1 chegou ao limite de tensão' in a) for a in b.avisos[n:]], [True], quem)
                l.larga(1); self.assertFalse(l.presa(1)); self.arrasta(b, 1, 900); self.assertTrue(b.anda(1.5, lambda: self.alvo(b) == 900), quem)
            self.assertGreater(cegas, 3, cabo); self.limpa(b)
        # o ensaio acaba com a barra ainda na mão: daí em diante soltar e pegar de novo não faz subir
        b = self.ativa(ligado=20, repouso=0, descida=3, duracao=12); b.v.diz('ohms 1 2400'); l = b.l; self.assertTrue(l.pega(1) and l.leva(1, 4000)); self.assertTrue(b.anda(9, lambda: self.bits(b) & 1)); self.assertTrue(l.leva(1, 500)); b.anda(0.6); self.assertTrue(l.presa(1))
        self.assertTrue(b.anda(9, lambda: l.estado.fase == 6)); self.assertEqual((l.pode_arrastar(1), l.presa(1)), (True, False)); l.larga(1); self.limpa(b)
    def test_barra_desce_e_volta_um_pouco(self):
        """Durante a contração a mão baixa bastante e, antes de a placa responder, volta um pouco: a corrente termina onde a mão parou."""
        for cabo in (20, 60):
            b = self.ativa(ligado=60, repouso=0, duracao=290); b.ida = b.volta = cabo; l = b.l
            for k in range(6):
                self.arrasta(b, 1, 2000); self.assertTrue(b.anda(9, lambda: self.alvo(b) == 2000 and l.destino[0] is None)); self.assertTrue(l.pega(1) and l.leva(1, 1000)); b.anda(0.02 * (k % 3)); self.assertTrue(l.leva(1, 1400)); self.assertEqual(l.ponto(1), 1400)
                if k % 2: l.larga(1)
                b.anda(2); self.assertEqual((self.alvo(b), l.ponto(1)), (1400, 1400), (cabo, k)); l.larga(1)
            self.limpa(b)
    def test_botao_perto_do_limite(self):
        """"−" ou "+" logo depois de a placa chegar ao limite, antes de a tela saber: o registro fala do limite, uma vez, e nunca de uma subida que a pessoa não pediu."""
        cegas = 0
        for f in (5, 10, 20):
            for quanto in (-50, 50):
                b = self.ativa(ligado=60, repouso=0, duracao=290, frequencia=f); l = b.l; b.v.diz('ohms 1 2400'); self.arrasta(b, 1, 4500); self.assertTrue(b.anda(20, lambda: self.bits(b) & 1)); l.desiste(1); b.anda(0.02); n = len(b.avisos); cega = not l.estado.canais[0].saturado; foi = l.passo(1, quanto); cegas += cega and foi; b.anda(0.6)
                self.assertEqual([('canal 1 chegou ao limite de tensão' in a) for a in b.avisos[n:]], [True] * cega, (f, quanto, b.avisos[n:])); self.limpa(b)
        self.assertGreater(cegas, 3)
        # cabo lento e vários cliques: o ESTADO que conta o limite passa na frente da recusa do "+"
        recusas = 0
        for f, volta in ((5, 60), (10, 60), (20, 60), (10, 0)):
            b = self.ativa(ligado=60, repouso=0, duracao=290, frequencia=f); l = b.l; b.v.diz('ohms 1 2400'); b.volta = volta; de = l._resposta
            for k in range(6):
                self.arrasta(b, 1, 1000); self.assertTrue(b.anda(9, lambda: l.destino[0] is None and self.alvo(b) == 1000 and not l.estado.canais[0].saturado)); n = len(b.avisos); viu = []; l._resposta = lambda d, solta=False: (viu.append(d[1]), de(d, solta)); fim = b.v.ms + 30000
                while not l.estado.canais[0].saturado and b.v.ms < fim: l.passo(1, 50); b.anda(0.1 + 0.02 * k)
                b.anda(0.6); recusas += sum(r in (10, 15) for r in viu); self.assertEqual([('canal 1 chegou ao limite de tensão' in a) for a in b.avisos[n:]], [True], (f, volta, k, b.avisos[n:]))
            self.limpa(b)
        self.assertGreater(recusas, 6)
        # "Soltar" no meio da subida, e logo "−": a placa já tinha guardado menos, e ninguém errou
        for espera in (0.3, 0.6, 0.9, 1.2): b = self.ativa(toque=True, subida=2, ligado=3, descida=0, repouso=1); l = b.l; self.assertTrue(l.toca(1)); self.assertTrue(b.anda(3, lambda: l.estado.canais[0].puxa)); self.arrasta(b, 1, 1500); b.anda(espera); n = len(b.avisos); self.assertTrue(l.toca()); b.anda(0.04); self.assertTrue(l.passo(1, -50)); b.anda(0.6); self.assertEqual(b.avisos[n:], [], espera); self.limpa(b)
    def test_ponto_de_baixar_nao_sobe(self):
        """A contração foi solta no meio da subida, e a placa guardou menos do que a tela ainda mostra. Quem baixa a barra nesse instante não quer subir: nem na contração seguinte, nem com a mão ainda nela."""
        for na_mao in (False, True):
            viu = 0
            for cabo in (0, 40):
                b = self.ativa(toque=True, subida=3, ligado=5, descida=0.5, repouso=1, duracao=290); l = b.l; b.ida = b.volta = cabo
                for k in range(10):
                    self.assertTrue(b.anda(9, lambda: l.pronto(1))); l.passo(1, None); b.anda(0.4); self.assertTrue(l.toca(1)); self.assertTrue(b.anda(1, lambda: l.estado.canais[0].puxa)); self.arrasta(b, 1, 3000); b.anda(1.5 + 0.04 * k); pediu = l.estado.canais[0].pedida; self.assertTrue(l.toca()); b.anda(0.04)
                    if l.estado.canais[0].pedida != pediu or pediu < 400: continue
                    ponto = pediu - 200; self.assertTrue(l.pega(1) and l.leva(1, ponto)); na_mao or l.larga(1); b.anda(1); ficou = self.alvo(b)
                    if ficou >= ponto: l.larga(1); continue
                    viu += 1; self.assertEqual((l.ponto(1), l.destino[0]), (ficou, None), (cabo, k, ponto))
                    if na_mao: self.assertTrue(l.leva(1, ponto + 100)); self.assertLessEqual(l.ponto(1), ficou); l.larga(1); b.anda(0.4); ficou = self.alvo(b)
                    self.assertTrue(b.anda(9, lambda: l.pronto(1)) and l.toca(1)); b.anda(4); self.assertLessEqual(self.alvo(b), ficou, (cabo, k, ponto))
                self.limpa(b)
            self.assertGreater(viu, 4, na_mao)
    def test_botoes_desfazem_a_barra(self):
        b = self.ativa(ligado=20, repouso=0)
        for quanto, resto in ((-50, 1), (None, 0)):
            self.arrasta(b, 1, 3000); self.assertTrue(b.anda(3, lambda: self.alvo(b) >= 800)); v = b.l.menor(1); self.assertTrue(b.l.passo(1, quanto)); self.assertFalse(b.l.leva(1, 3000)); b.anda(3); self.assertEqual(self.alvo(b), (v - 50) * resto)
        self.arrasta(b, 1, 1000); b.anda(0.3); self.assertTrue(b.l.passo(1, 50) and b.l.passo(1, 50)); self.assertEqual(b.l.ponto(1), 1100); b.anda(4); self.assertEqual(self.alvo(b), 1100); self.arrasta(b, 1, 5000); self.assertTrue(b.l.passo(1, 50)); self.assertEqual(b.l.ponto(1), 5000)
        self.assertTrue(b.l.corrente(1, 300), 'uma ordem direta também'); b.anda(2); self.assertEqual(self.alvo(b), 300)
        # o mouse foi tomado: nada mais sobe, e a descida que faltava sai
        self.arrasta(b, 1, 3000); b.anda(1); b.l.desiste(1); b.anda(0.1); v = self.alvo(b); b.anda(2); self.assertEqual(self.alvo(b), v); b.l.pega(1); b.l.leva(1, 400); b.l.leva(1, 200); b.l.desiste(1); b.anda(0.1); self.assertEqual((self.alvo(b), b.l.destino[0]), (200, None))
        # com ordens a caminho, vale a menor: um passo da subida que já saiu não fica, e o dedo que voltou um pouco para cima não sobe a corrente depois de largar
        for de, leva, fica in ((1000, (2000, 1000), 1000), (0, (2000, 0), 0), (2000, (500, 600), 500), (2000, (500, 1900), 500)):
            b = self.ativa(ligado=20, repouso=0); de and self.arrasta(b, 1, de); self.assertTrue(b.anda(8, lambda: self.alvo(b) == de and b.l.destino[0] is None and not b.l._pendentes)); b.anda(0.3); b.ida = b.volta = 40; antes = b.v.ms; self.assertTrue(b.l.pega(1))
            for v in leva: self.assertTrue(b.l.leva(1, v)); b.anda(0.02)
            self.assertEqual(len(b.l._a_caminho(1)), 1, leva); b.l.desiste(1); maior = 0
            for _ in range(50): b.anda(0.02); maior = max(maior, self.alvo(b)) if b.v.ms - antes > 200 else 0
            self.assertEqual((self.alvo(b), maior, b.l.destino[0]), (fica, fica, None), leva); self.limpa(b)
    def test_barra_descida_que_faltava(self):
        """A última descida ainda esperava a vez: "−" conta a partir dela, "Soltar" a manda antes, e de zero "+" pede 1 mA."""
        # os ESTADO param de chegar: a descida sai antes de a tela ficar sem notícia
        for c in (1, 2):
            b = self.ativa(ligado=20, repouso=0); self.arrasta(b, c, 1500); self.assertTrue(b.anda(6, lambda: self.alvo(b, c) == 1500)); b.anda(0.5); ouve = b.l._quadro; b.l._quadro = lambda x: x.tipo == q.ESTADO or ouve(x); self.assertTrue(b.anda(1.2, lambda: b.l.agora() - b.l._visto > lg.CALADA_S - 0.05))
            self.assertTrue(b.l.pega(c) and b.l.leva(c, 900) and b.l.leva(c, 300)); self.assertTrue(b.anda(0.09, lambda: b.l.estado is None)); b.anda(0.1); self.assertEqual(self.alvo(b, c), 300)
        b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 2000); self.assertTrue(b.anda(6, lambda: self.alvo(b) == 2000 and b.l.destino[0] is None)); leva = lambda *v: [self.assertTrue(b.l.leva(1, x)) for x in v]
        self.assertTrue(b.l.pega(1)); leva(1500, 500); self.assertTrue(b.l.passo(1, -50)); b.anda(0.5); self.assertEqual((self.alvo(b), b.l.destino[0]), (450, None))
        self.arrasta(b, 1, 0); self.assertTrue(b.l.passo(1, 50)); self.assertEqual(b.l.ponto(1), 100); b.anda(1.5); self.assertEqual(self.alvo(b), 100); self.limpa(b)
        # desceu, voltou um pouco com a ordem ainda a caminho, e o Windows tomou o mouse: fica a descida, e nada sobe
        b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 2000); self.assertTrue(b.anda(6, lambda: self.alvo(b) == 2000 and b.l.destino[0] is None)); b.ida = b.volta = 200; b.anda(1); self.assertTrue(b.l.pega(1)); leva(800, 1000)
        b.l.desiste(1); b.anda(1.5); self.assertEqual((self.alvo(b), b.l.destino[0]), (800, None)); self.limpa(b)
        b = self.ativa(ligado=6, repouso=2, toque=True); self.assertTrue(b.l.toca(1)); self.arrasta(b, 1, 1000); self.assertTrue(b.anda(5, lambda: self.alvo(b) == 1000 and b.l.destino[0] is None)); self.assertTrue(b.l.pega(1)); leva(800, 300)
        self.assertTrue(b.l.toca()); b.anda(1); self.assertEqual((self.alvo(b), b.l.destino[0], b.l.contraindo(1)), (300, None, False)); self.limpa(b)
    def test_barra_sem_estado(self):
        """As respostas chegam e os ESTADO não: a tela não sabe se o canal puxa, e nada mais sobe. Uma falha curta só faz esperar."""
        for falha, volta in ((0.7, True), (3, False)):
            b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 4000); b.anda(1); ouve = b.l._quadro; b.l._quadro = lambda x: x.tipo == q.ESTADO or ouve(x); b.anda(0.65); v = self.alvo(b); self.assertGreater(v, 500); b.anda(falha - 0.65); self.assertLessEqual(self.alvo(b), v); b.l._quadro = ouve; b.anda(3)
            self.assertEqual(self.alvo(b) > v + 500, volta, falha); self.assertEqual(b.l.destino[0], 4000 if volta else None)
        for k in range(4):                                                      # por quanto tempo: com o último ESTADO há mais de 0,6 s, nenhum degrau
            b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 5000); b.anda(1 + 0.02 * k); ouve = b.l._quadro; b.l._quadro = lambda x: x.tipo == q.ESTADO or ouve(x); visto = b.l._visto; antes = self.alvo(b); subiu = 0
            for _ in range(75):
                b.anda(0.02); a = self.alvo(b)
                if a > antes: antes, subiu = a, b.v.ms / 1000 - visto
            self.assertTrue(0.4 < subiu < 0.65, subiu)
    def test_barra_nao_sobra_para_depois(self):
        """Parar, largar o comando, cabo mudo, PC que dormiu, botão da placa e fim do ensaio: nada sobe quando tudo volta."""
        def para(b): b.l.para()
        def larga(b): b.l.solta()
        def mudo(b): b.corta = True; b.anda(1.1); self.assertIsNone(b.l.estado); b.corta = False
        def dormiu(b): b.l.recebe(b.v.anda(1200))
        def dormiu_muito(b): b.l.recebe(b.v.anda(2500))
        def botao(b): b.v.diz('parada 1'); b.anda(0.5); b.v.diz('parada 0')
        for f in (para, larga, mudo, dormiu, dormiu_muito, botao):
            with self.subTest(f.__name__):
                b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 4000); b.l.pega(2); b.l.leva(2, 4000); b.anda(1); f(b); self.assertEqual(b.l.destino, [None] * 3); self.assertFalse(b.l.leva(2, 4000)); a = self.alvo(b); b.anda(3); self.assertLessEqual(self.alvo(b), a)
                if f in (mudo, dormiu) and b.l.estado.em_sessao: b.l.para()
                b.anda(2); self.parada(b)
                if b.l.modo != lg.COMANDO: b.l.comanda(); self.assertTrue(b.anda(5, lambda: b.l.modo == lg.COMANDO and b.l.estado))
                self.ensaia(b, ligado=20, repouso=0); b.anda(4); self.assertEqual((self.alvo(b), self.alvo(b, 2)), (0, 0)); self.assertFalse(b.l.leva(2, 4000))
        b = self.ativa(); self.assertTrue(b.anda(6, lambda: not b.l.estado.canais[0].ligado)); b.anda(0.3); self.arrasta(b, 1, 4000); b.anda(0.3); self.assertEqual((b.l.ponto(1), b.l._pendentes), (4000, {})); b.corta = True; self.assertTrue(b.anda(1.1, lambda: b.l.estado is None)); b.corta = False; self.assertIsNone(b.l.destino[0], 'calou no repouso, sem ordem a caminho'); self.assertTrue(b.anda(0.4, lambda: b.l.estado)); self.assertTrue(b.l.estado.em_sessao); b.anda(8); self.assertEqual(self.alvo(b), 0); self.limpa(b)
        b = self.ativa(ligado=20, repouso=0, descida=3, duracao=4); self.assertTrue(b.l.pega(1) and b.l.leva(1, 5000)); self.assertTrue(b.anda(6, lambda: b.l.estado.fase == 6)); self.assertIsNone(b.l.destino[0]); self.assertFalse(b.l.pode_escolher(1)); v = b.l.estado.canais[0].pedida; self.assertTrue(b.l.pega(1) and b.l.leva(1, 5000)); self.assertEqual(b.l.ponto(1), v, 'na rampa final, só para baixo'); self.assertTrue(b.l.leva(1, 200)); self.assertTrue(b.anda(0.1, lambda: self.alvo(b) == 200))
        self.limpa(b)
    def test_barra_com_carga_solta(self):
        b = self.ativa(ligado=20, repouso=0); b.v.diz('ohms 1 0')
        for k in range(5):
            b.anda(0.03 * k); self.arrasta(b, 1, 3000); self.assertTrue(b.anda(0.5, lambda: not self.bits(b) & 2)); self.assertTrue(b.anda(4, lambda: self.bits(b) & 2)); b.anda(0.4); self.assertIsNone(b.l.destino[0], k); b.anda(2); self.assertEqual(self.alvo(b), 0); self.assertTrue(b.l.estado.canais[0].solto)
        b.v.diz('ohms 1 470', 'ohms 2 2400'); self.arrasta(b, 2, 4000); self.assertTrue(b.anda(15, lambda: b.l.estado.canais[1].saturado)); self.assertIsNone(b.l.destino[1]); v = self.alvo(b, 2); self.assertTrue(1200 <= v <= 1550, v); b.anda(2); self.assertEqual(self.alvo(b, 2), v)
        self.assertTrue(b.l.pega(2) and b.l.leva(2, 4000)); self.assertEqual(b.l.ponto(2), v, 'no limite, só para baixo'); self.assertTrue(b.l.leva(2, 1000)); self.assertTrue(b.anda(0.6, lambda: b.l.pode_escolher(2))); self.assertEqual([('canal 2 chegou ao limite de tensão' in a) for a in b.avisos if 'limite' in a or 'maior' in a or 'aceita isso' in a], [True]); self.limpa(b)
    def test_barra_por_toque(self):
        b = self.ativa(ligado=4, repouso=2, subida=1, descida=1, toque=True); self.assertFalse(b.l.passo(1, 50)); self.arrasta(b, 1, 500); b.anda(3); self.assertEqual((self.alvo(b), b.l.ponto(1)), (0, 500), 'espera o clique')
        self.assertTrue(b.l.toca(1)); self.assertTrue(b.anda(2.5, lambda: self.alvo(b) == 500)); self.assertTrue(b.anda(12, lambda: b.l.pronto(1))); self.arrasta(b, 1, 4500); self.assertTrue(b.l.toca(1)); b.anda(6.5); v = self.alvo(b); self.assertTrue(1500 < v < 3500, v); b.anda(1.5); self.assertEqual((self.alvo(b), b.l.ponto(1)), (v, 4500))
        self.assertTrue(b.anda(5, lambda: b.l.pronto(1)) and b.l.toca(1)); self.assertTrue(b.anda(3, lambda: self.alvo(b) > v + 300)); self.assertTrue(b.anda(12, lambda: b.l.pronto(1))); v = self.alvo(b); self.arrasta(b, 1, 4900); b.anda(119); self.assertEqual(b.l.ponto(1), 4900); b.anda(1.5); self.assertIsNone(b.l.destino[0], 'escolha velha'); self.assertTrue(b.l.toca(1)); b.anda(3); self.assertEqual(self.alvo(b), v)
        self.assertEqual([a for a in b.avisos if 'contração' in a], []); self.limpa(b)
    def test_barra_ordem_perdida(self):
        b = self.ativa(ligado=20, repouso=0); self.arrasta(b, 1, 3000); b.anda(0.5); n = b.l.pedidas; self.assertTrue(b.anda(0.3, lambda: b.l._pendentes)); certo = b.v.pc; b.l._pendentes.clear(); b.corta = True; self.assertTrue(b.anda(0.3, lambda: b.l._pendentes)); b.corta = False; b.anda(1.2); self.assertEqual(b.l.pedidas, n + 1, 'ordem sem resposta: para tudo'); self.assertIsNone(b.l.destino[0]); b.anda(1); self.parada(b)
    def test_barra_ao_acaso(self):
        """Mãos ao acaso na barra e nos botões. Na placa, a corrente só pode subir até o que a pessoa escolheu e ainda vale, um passo por vez."""
        contas = {}
        for semente in range(6):
            r = random.Random(semente); b = self.ativa(toque=semente % 2 == 1, ligado=3, repouso=1, subida=0.5, descida=0.5, duracao=290); b.ida, b.volta = r.choice(((0, 0), (20, 40), (60, 60), (200, 200))); l = b.l; vale = [0, 0]; ate = [0, 0]; antes = [0, 0]; aceso = [0, 0]; mao = None
            def corta(i): ate[i] = b.v.ms + b.ida + 60; vale[i] = l.menor(i + 1) if l._ouve else 0
            for n in range(700):
                i = r.randrange(2); c = i + 1; x = r.random(); ouve = l._ouve; o = None
                if mao is None and x < .10 and l.pega(c): mao = i; o = 'pega'
                elif mao is not None and x < .45:
                    k = r.randrange(0, 5200)
                    if l.leva(mao + 1, k): p = l.ponto(mao + 1); p < vale[mao] and corta(mao); vale[mao] = max(p, l.menor(mao + 1)); o = 'leva'
                    else: mao = None
                elif mao is not None and x < .60: l.larga(mao + 1); mao = None; o = 'larga'
                elif mao is not None and x < .63: l.desiste(mao + 1); corta(mao); mao = None; o = 'desiste'
                elif x < .66 and l.passo(c, 50): vale[i] = max(vale[i], l.ponto(c), l.menor(c) + 50, 100); o = 'mais'
                elif x < .69 and l.passo(c, -50): corta(i); o = 'menos'
                elif x < .71 and l.passo(c, None): corta(i); o = 'zera'
                elif x < .80 and l.estado and l.estado.por_toque and l.toca(c): o = 'toca'
                elif x < .81 and l.estado and l.estado.por_toque and l.toca(): o = 'solta'
                elif x < .817: b.v.diz(f'ohms {c} 0'); o = 'abre'
                elif x < .84: b.v.diz(f'ohms {c} {r.choice((300, 470, 2000, 4000))}'); o = 'fecha'
                if o: contas[o] = contas.get(o, 0) + 1
                for _ in range(r.randrange(1, 8)):
                    b.anda(0.02)
                    for j in (0, 1):
                        a = self.alvo(b, j + 1); aceso[j] = b.v.ms if self.bits(b, j + 1) & 4 else aceso[j]
                        if a > antes[j]:
                            contas['subiu'] = contas.get('subiu', 0) + 1; self.assertLessEqual(a - antes[j], 100, (semente, n)); self.assertTrue(a <= vale[j] or b.v.ms <= ate[j], (semente, n, j, a, antes[j], vale[j])); self.assertTrue(b.v.ms - aceso[j] <= 20 or semente % 2 == 0, (semente, n, 'por toque, só contraindo'))
                        antes[j] = a
                if not (l.estado and l.estado.em_sessao): break
            self.assertEqual([a for a in b.avisos if 'não respondeu' in a], []); self.limpa(b)
        self.assertGreater(min(contas.get(o, 0) for o in ('pega', 'leva', 'larga', 'desiste', 'mais', 'menos', 'zera', 'toca', 'abre', 'fecha')), 8, contas); self.assertGreater(contas['subiu'], 300, contas)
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
        b = self.seq_viva([('corrente', 1, 200), ('corrente', 1, 900), ('espera', 100)]); b.anda(5, lambda: b.seq.fim); self.assertIn('recusou', b.seq.fim or ''); self.assertIn(textos.RESULTADO[15], b.avisos); b.anda(0.2); self.parada(b)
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
                          ('duracao 301\nespera 1', '300'), ('duracao 10\nespera 11', 'somam 11,0 s'), ('duracao 10\nespera 10', 'a duração tem de ser de 11 s ou mais, e está em 10 s'), ('duracao 10\ncorrente 1 1,2\nespera 10', 'somam 10,3 s'), ('duracao 300\nespera 300', 'O máximo é 300 s'), ('corrente 1 0,5', 'abaixo de 1 mA'),
                          *(('canais 1 2\nduracao 10\n' + ''.join(f'corrente {c} {k}\n' for k in range(2, 21, 2)) + f'espera 7\ncorrente {c} 0', 'somam 11,0 s') for c in (1, 2)), ('modo toque\nligado 4\nrepouso 6\nduracao 60\n' + 'toque 1\nespera 1\n' * 10, 'somam 91,0 s'), ('modo toque\ncanais 1 2\nligado 6\nrepouso 4\ninicio 2 3\nduracao 9\ntoque 2\ncorrente 2 2\nespera 5', 'somam 8,4 s'), ('canais 4\nespera 1', '1, 2 ou 3'), ('canais\nespera 1', '1, 2 ou 3'), ('corrente 1.5 1', '1, 2 ou 3'), ('toque 1', 'modo toque'), ('solta', 'modo toque'), ('modo rapido\nespera 1', 'toque ou ciclo'), ('espera 1\nmodo toque', 'antes'), ('modo toque\ntoque 2', 'canais'), ('modo toque\ntoque', 'canais'), ('modo toque\nsolta 1', 'sozinho'), ('modo toque\ncorrente 1 2', 'toque 1'), ('inicio 4 1\nespera 1', '1, 2 ou 3'), ('inicio 1\nespera 1', 'não entendi')):
            with self.assertRaises(ValueError, msg=ruim) as e: sequencia.le(ruim)
            self.assertIn(diz, str(e.exception), ruim)
    def test_sequencia_cabe_na_duracao(self):
        """A menor duração que a leitura aceita basta para a sequência chegar ao fim, e não passa do que ela gasta por mais que a folga."""
        r = random.Random(8); casos = ['espera 10', 'corrente 1 2\nespera 0.1\n' * 1, ''.join(f'corrente 1 {k}\n' for k in range(2, 21, 2)) + 'espera 1', 'modo toque\nligado 1\nrepouso 3\n' + 'toque 1\nespera 0.2\n' * 5, 'modo toque\ncanais 1 2\nligado 3\nrepouso 5\ninicio 2 3\ntoque 2\ncorrente 2 2\nespera 1\ntoque 2\nespera 4\nsolta\ntoque 1 2\nespera 1',
            'modo toque\nligado 2\ndescida 1\nrepouso 0.5\ntoque 1\ncorrente 1 2\nespera 0.5\nsolta\n' + 'toque 1\nespera 0.5\nsolta\n' * 8 + 'toque 1\nespera 0.5', 'modo toque\nligado 3\ndescida 8\nrepouso 1\ntoque 1\ncorrente 1 2\nespera 1\nsolta\ntoque 1\nespera 1', 'modo toque\ncanais 1 2\nligado 2\ndescida 3\nrepouso 1\ntoque 1\ncorrente 1 2\nespera 0.5\ntoque 2\nespera 0.5\ntoque 1\nespera 0.5',      # a rampa de descida vem inteira depois de cada solta
            # solta no meio da rampa de subida, ou antes de começar: a de descida é mais curta, ou não vem
            *('modo toque\nsubida 10\nligado 5\ndescida 10\nrepouso 3\n' + 'toque 1\nespera 1\nsolta\n' * n for n in (3, 22)), 'modo toque\ncanais 1 2\nligado 2\ndescida 8\nrepouso 6\ninicio 2 5\ntoque 2\nespera 1\nsolta\ntoque 2\nespera 1']
        for _ in range(7):
            t = f'modo toque\ncanais 1 2\nligado 4\nsubida {r.choice((0.5, 0.5, 3))}\ndescida {r.choice((0, 0.5, 1, 4))}\nrepouso {r.choice((1, 2, 3))}\ninicio 2 {r.choice((0, 0.5, 1))}\n'; ja = {1: 0, 2: 0}
            for _ in range(r.randrange(2, 5)):
                quem = r.choice(((1,), (2,), (1, 2))); t += 'toque ' + ' '.join(map(str, quem)) + '\n'
                for c in quem: ja[c] = r.choice((ja[c] + 2, ja[c] + 1, ja[c] and 1)); t += f'corrente {c} {ja[c]}\n'
                t += f'espera {r.choice((0.3, 1, 1.5))}\n' + r.choice(('', '', 'solta\n'))
            casos.append(t)
        def cabe(t):
            def le(d):
                try: return sequencia.le(f'duracao {d}\n{t}')
                except ValueError as e: self.assertIn('somam', str(e)); return None
            d = next(d for d in range(1, 301) if le(d)); p, s = le(d); b = self.banca().pronta(); self.assertTrue(b.l.arma(p)); b.seq = sequencia.Sequencia(b.l, s); self.assertTrue(b.anda(d + 5, lambda: b.l.estado and b.l.estado.fase == 5)); i = b.v.ms; b.anda(d + 5, lambda: b.seq.fim); self.assertEqual(b.seq.fim, 'fim da sequência', (d, t)); gasto = (b.v.ms - i) / 1000; b.anda(0.3); self.parada(b); return d, gasto, sequencia.folga(s)
        for t in casos: d, gasto, folga = cabe(t); self.assertGreater(gasto, d - 1.6 - 2 * folga, (d, t))
        # solta logo depois de vários passos, com a descida bem mais longa do que a subida: cada décimo que a placa leva para responder vale 1 s a mais de descida, e a conta é pelo pior caso
        cabe('modo toque\nsubida 1\nligado 5\ndescida 10\nrepouso 3\ntoque 1\ncorrente 1 2\nespera 2\nsolta\ntoque 1\n' + 'corrente 1 2\n' * 20 + 'solta\ntoque 1\nespera 1')
    def test_sequencia_sem_tempo(self):
        """Se o tempo do ensaio acaba antes, por um cabo lento, a frase diz isso, e não que a placa parou por outra coisa."""
        p, s = sequencia.le('duracao 20\ncorrente 1 2\nespera 15'); b = self.banca().pronta(); self.assertTrue(b.l.arma(lg.replace(p, duracao=5))); b.seq = sequencia.Sequencia(b.l, s); b.anda(12, lambda: b.seq.fim); self.assertEqual(b.seq.fim, 'a duração do ensaio acabou no passo 2 de 2'); b.anda(0.3); self.parada(b)
    def roda(self, texto='corrente 1 2\nespera 2\ncorrente 1 4\nespera 2\ncorrente 1 0', semente=1):
        b = self.banca(semente).pronta(); p, s = sequencia.le(texto); self.assertTrue(b.l.arma(p)); b.seq = sequencia.Sequencia(b.l, s); self.assertTrue(b.anda(5, lambda: b.l.estado.canais[0].pedida == 200), b.seq.texto()); return b
    def test_sequencia_inteira(self):
        b = self.roda(); n = b.v.e['armadas']; self.assertTrue(b.anda(10, lambda: b.seq.fim)); self.assertEqual(b.seq.fim, 'fim da sequência'); b.anda(0.3); self.parada(b); b.anda(10); self.parada(b); self.assertEqual((b.v.e['armadas'], b.v.e['motivo']), (n, '8')); self.limpa(b)
    def test_sequencia_espera_a_corrente_chegar(self):
        sobe = lambda c: ''.join(f'corrente {c} {k}\n' for k in range(2, 21, 2))
        for texto, c, alvo, quer in ((sobe(1) + 'espera 2', 1, 2000, 2), (sobe(1) + 'espera 1\ncorrente 1 4\ncorrente 1 6\nespera 3', 1, 600, 3), (sobe(1) + 'corrente 1 18\nespera 2', 1, 1800, 2), ('canais 1 2\n' + sobe(1) + 'corrente 2 2\nespera 2', 1, 2000, 2), ('canais 1 2\ncorrente 1 2\n' + sobe(2) + 'espera 2', 2, 2000, 2)):      # sobe 20 mA em 4 s; baixar vale na hora, mas não apressa quem ainda sobe; quem demora mais manda
            p, passos = sequencia.le('ligado 60\n' + texto); b = self.banca().pronta(); self.assertTrue(b.l.arma(p)); b.seq = sequencia.Sequencia(b.l, passos); certo, frases = [], []
            b.anda(30, lambda: (frases.append(b.seq.texto()), certo.append(b.l.estado.canais[c - 1].agora == alvo), b.seq.fim)[-1]); self.assertEqual(b.seq.fim, 'fim da sequência'); n = 0
            while certo[-1 - n]: n += 1
            self.assertAlmostEqual(n * 0.02, quer, delta=0.5, msg=texto); self.assertTrue(any('ainda está subindo' in f for f in frases) and any('faltam 1 s' in f for f in frases)); b.anda(0.3); self.parada(b)
    def test_sequencia_acaba(self):
        def cabo(b): b.corta = True
        for nome, faz, prazo, diz in (('parada', lambda b: b.v.diz('parada 1'), 0.6, 'botão|parou'), ('pessoa', lambda b: b.l.para(), 0.1, 'parada pedida'), ('trava', lambda b: b.v.diz('defeito apaga_saude 1 1'), 0.6, 'parou'), ('cabo', cabo, 2.2, 'comando|pedida')):
            with self.subTest(nome):
                b = self.roda(); n = b.v.e['armadas']; faz(b); b.anda(prazo); self.assertRegex(b.seq.fim or '', diz); b.v.diz('parada 0'); b.corta = False; b.anda(8); self.parada(b); self.assertEqual(b.v.e['armadas'], n, 'recomeçou')
    def test_sequencia_carga_solta(self):
        for bit, diz in ((2, 'solta'), (1, 'limite')):                          # cada aviso acaba a sequência por si
            b = self.roda(); d = bytearray(self.parado(b, 5)); d[22 + 4] = bit; d[22:24] = struct.pack('<H', 200); self.diz(b, q.ESTADO, bytes(d)); b.seq.tique(); self.assertIn(diz, b.seq.fim or '')
        b = self.roda('corrente 1 2\nespera 1\ncorrente 1 4\ncorrente 1 6\ncorrente 1 8\nespera 200'); b.anda(4); self.assertIsNone(b.seq.fim); b.v.diz('ohms 1 0'); self.assertTrue(b.anda(15, lambda: b.seq.fim)); self.assertRegex(b.seq.fim, 'solta|limite'); b.anda(0.3); self.parada(b)
    def test_sequencia_no_limite(self):
        """A resposta de uma ordem conta o limite de tensão antes do ESTADO: a sequência acaba dizendo isso, sem conselho sobre a barra. Uma descida recusada também diz por quê."""
        def responde(r, extra): b = self.roda('corrente 1 2\ncorrente 1 4\nespera 1\ncorrente 1 3\nespera 9'); b.volta = 60; self.assertTrue(b.anda(4, lambda: b.seq.n == 3 and b.l._pendentes)); n = len(b.avisos); b.l._resposta(struct.pack('<2B2I', q.CORRENTE, r, next(iter(b.l._pendentes)), extra)); return b.seq.fim, b.avisos[n:]
        for r in (0, 10, 15): self.assertEqual(responde(r, 1), ('um canal chegou ao limite de tensão', []), r)
        for r in (15, 18): self.assertEqual(responde(r, 0), ('a placa recusou uma ordem', [textos.RESULTADO[r]]))
    def test_sequencia_recusada(self):
        b = self.banca().pronta(); p, s = sequencia.le('espera 1'); b.v.diz('parada 1'); b.anda(0.5); b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.anda(1); self.assertTrue(b.seq.fim); b.v.diz('parada 0'); b.anda(5); self.parada(b)
        b.seq = None; b.l.arma(p); b.seq = sequencia.Sequencia(b.l, s); b.l.para(); b.anda(5); self.parada(b); self.assertEqual(b.seq.fim, 'parada pedida')

if __name__ == '__main__': unittest.main(verbosity=1)
