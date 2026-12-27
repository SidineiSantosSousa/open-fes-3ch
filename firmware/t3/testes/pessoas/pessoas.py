"""As pessoas de mentira da T3. Refaz os números simulados de ../../README.md, em "Como a placa aprende" e "O que as pessoas de mentira mostraram".
São sinais inventados no computador, passando pelo musculo.c real compilado para o PC. Não são medições, e nenhuma pessoa de verdade é igual a eles.

Uso: python pessoas.py [tabela|tenso|tranco] [pessoas por cenário] [quantos ao mesmo tempo]
  tabela   quem aprendeu, esforços percebidos, demora e disparos sem força. 60 pessoas em cada um de 96 cenários: 2 a 3 minutos
  tenso    músculo tenso no repouso. 36 pessoas em cada um de 72 cenários: 1 minuto
  tranco   tranco no fio sem força nenhuma, 40 de cada tipo (também em ../../../../protocolo/README.md), e quem é aceito
           com e sem a regra de que a força tem de durar. 32 pessoas em cada um de 96 cenários: 1 minuto
Sem nada, faz os três com essas quantidades, que são as do guia. Por padrão são 3 ao mesmo tempo, em prioridade baixa. Com menos pessoas, valem as primeiras.

Precisa de gcc e do numpy 2 ou mais novo. O Python que vem com o KiCad 10 já tem o numpy.
A mesma semente dá a mesma pessoa, se a ordem dos sorteios não mudar. Os números do guia saem com o numpy 2.4.6; outra versão pode sortear diferente.

resposta.txt e ruido.txt vêm do circuito da leitura simulado no ngspice, do músculo ao pino do STM32, com opto de 200% a 25 °C.
Quem refaz os dois arquivos é "rodar.py --filtro PASTA", da simulação do circuito (hardware/simulacao/leitor-t3), que não está no repositório público. Os números dela estão em ../../../../hardware/placa-t3/circuito.md, na seção "Números".
  resposta.txt   frequência em Hz, parte real e parte imaginária do ganho
  ruido.txt      frequência em Hz e ruído no pino, em V por raiz de Hz"""
import ctypes, functools, os, shutil, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from types import SimpleNamespace
try:
    import numpy as np
    from numpy import trapezoid                        # só existe do numpy 2 em diante
except ImportError: sys.exit("Falta o numpy, versão 2 ou mais nova. O Python que vem com o KiCad 10 já tem.")

AQUI = Path(__file__).resolve().parent
PRONTO = "../../build/pessoas"
HZ = 1200                                              # leituras por segundo, como na placa

# ---- o leitor, do músculo ao conversor ----
F, REAL, IMAG = np.loadtxt(AQUI / "resposta.txt", unpack=True); GANHO = REAL + 1j * IMAG; GANHO_100 = np.interp(100, F, abs(GANHO))
F_RUIDO, RUIDO = np.loadtxt(AQUI / "ruido.txt", unpack=True)

def tamanho(n): return int(2 ** np.ceil(np.log2(n + 2000)))      # da conta em frequência: potência de 2, com folga no fim

@functools.cache
def resposta(m):
    """O ganho em cada frequência, contado como 1 em 100 Hz, já com a média das 8 conversões de cada leitura."""
    f = np.fft.rfftfreq(m, 1 / HZ); lf = np.log(np.maximum(f, .5))
    ganho = np.exp(np.interp(lf, np.log(F), np.log(abs(GANHO)))) / GANHO_100; fase = np.interp(lf, np.log(F), np.unwrap(np.angle(GANHO)))
    return ganho * np.abs(np.sinc(f / HZ) / np.sinc(f / HZ / 8)) * np.exp(1j * fase) * (f > 0)

def filtra(x):
    m = tamanho(len(x)); return np.fft.irfft(np.fft.rfft(x, m) * resposta(m), m)[:len(x)]

def ruido(rng, n, densidade):
    """densidade: uV por raiz de Hz em cada frequência"""
    m = tamanho(n); f = np.fft.rfftfreq(m, 1 / HZ)
    x = (rng.standard_normal(len(f)) + 1j * rng.standard_normal(len(f))) * densidade(f) * np.sqrt(HZ * m / 4); x[0] = 0
    return np.fft.irfft(x, m)[:n]

# ---- o que chega nele, em uV ----
def cheio(rng, n, baixa, alta):
    """Muitas unidades motoras juntas: ruído com a forma de Stulen e De Luca. Valor eficaz 1."""
    forma = lambda f: alta ** 2 * f / np.sqrt(f ** 2 + baixa ** 2) / (f ** 2 + alta ** 2)
    f = np.fft.rfftfreq(65536, 1 / HZ); eficaz = np.sqrt(trapezoid(forma(f) ** 2, f))
    return ruido(rng, n, lambda f: forma(f) / eficaz)

def ralo(rng, n, unidades):
    """Poucas unidades motoras, cada uma disparando de 6 a 13 vezes por segundo. Valor eficaz 1."""
    x = np.zeros(n + 400); t = np.arange(-40, 41) / HZ * 1e3
    for _ in range(unidades):
        taxa = rng.uniform(6, 13); irregular = rng.uniform(.12, .3); altura = np.exp(rng.normal(0, .5)); largura = rng.uniform(1.3, 3.5)
        u = (t - rng.uniform(-3, 3)) / largura; g = np.exp(-u ** 2 / 2); onda = altura * ((1 - u ** 2) * g if rng.random() < .5 else u * g * 1.6)
        s = rng.uniform(0, 1 / taxa)
        while s * HZ < n + 200:
            c = int(s * HZ) + 200
            if c + 41 < len(x): x[c - 40:c + 41] += onda
            s += max(.03, rng.normal(1 / taxa, irregular / taxa))
    x = x[200:200 + n]; return x / np.sqrt(np.mean(x ** 2))

def varia(rng, n, hz, quanto):
    """O sinal nunca é parado: vai e vem devagar, em volta de 1."""
    m = int(n / HZ * hz * 2) + 4; p = np.exp(quanto * rng.standard_normal(m))
    return np.interp(np.arange(n) / HZ, np.arange(m) / (hz * 2), p)

def coracao(rng, n, uv):
    if not uv: return np.zeros(n)
    t = np.arange(-60, 61); pico = lambda c, largura, h: h * np.exp(-((t - c) / largura) ** 2 / 2); onda = pico(-22, 9, -.12) + pico(0, 10, 1) + pico(24, 9, -.25)
    x = np.zeros(n + 400); s = rng.uniform(0, .8); por_minuto = rng.uniform(60, 100)
    while s * HZ < n + 100:
        c = int(s * HZ) + 100; x[c - 60:c + 61] += onda; s += 60 / por_minuto * rng.normal(1, .04)
    return uv * x[100:100 + n]

def balanco(rng, n, por_segundo):
    """Fio ou eletrodo mexido: degraus de 30 a 1.000 uV que voltam devagar."""
    x = np.zeros(n)
    for _ in range(rng.poisson(por_segundo * n / HZ)):
        c = rng.integers(0, n); k = min(n - c, 1500); volta = rng.uniform(10, 150)
        x[c:c + k] += rng.choice([-1, 1]) * np.exp(rng.uniform(np.log(30), np.log(1000))) * np.exp(-np.arange(k) / volta)
    return x

def rede(rng, n, desvio):
    """100 uV de 60 Hz, um pouco fora da frequência, com os harmônicos de 2 a 13."""
    t = np.arange(n) / HZ; fase = 2 * np.pi * (60 + desvio) * t + np.cumsum(.02 * np.sin(2 * np.pi * .05 * t + rng.uniform(0, 6))) * 2 * np.pi / HZ + rng.uniform(0, 6)
    vai = 1 + .1 * np.sin(2 * np.pi * rng.uniform(.1, .5) * t + rng.uniform(0, 6)); x = np.sin(fase)
    for h, parte in enumerate((.02, .1, .02, .1, .01, .07, .01, .04, .01, .04, .01, .03), 2): x = x + parte * rng.uniform(.3, 1) * np.sin(h * fase + rng.uniform(0, 6))
    return 100 * np.sqrt(2) * vai * x

# ---- o musculo.c, compilado com e sem a regra da duração ----
def compila():
    if not shutil.which("gcc"): sys.exit("Falta o gcc, que compila o musculo.c para o PC. Serve o mesmo que ../../testar.sh usa.")
    (AQUI / PRONTO).mkdir(parents=True, exist_ok=True)
    for nome, *opcao in ("musculo",), ("sem_duracao", "-DSEM_DURACAO"):
        r = subprocess.run(["gcc", "-std=c11", "-O2", "-Wall", "-shared", "-fPIC", *opcao, "-I../../nucleo", "-I../../../t2/nucleo", "pessoas.c", "-o", f"{PRONTO}/{nome}.dll", "-lm"], cwd=AQUI)
        if r.returncode: sys.exit("O gcc não compilou pessoas.c.")

@functools.cache
def placa(nome): return ctypes.CDLL(str((AQUI / PRONTO / f"{nome}.dll").resolve()))

def ensina(leituras, nome="musculo"):
    """O ponto de disparo, ou zero se a placa não aceitou; e quando ela pediu cada esforço, em segundos, ou zero se não pediu."""
    pedidos = (ctypes.c_int * 8)(); ponto = placa(nome).aprende(leituras.ctypes, len(leituras), pedidos)
    return ponto, [ms / 1000 for ms in pedidos]

# ---- uma pessoa ----
def pessoa(rng, cen):
    q = SimpleNamespace(**cen, ganho=np.exp(rng.uniform(np.log(185), np.log(1290))), desvio=rng.uniform(-.1, .1), baixa=rng.uniform(30, 70), alta=rng.uniform(60, 140), unidades=rng.integers(1, 5))
    rng.integers(1 << 30)                              # não é usado, mas sem ele os sorteios seguintes mudam
    return q

def gravador(rng, q, n, tom=1):
    """Sorteia tudo o que não depende da força. Devolve a conta que leva a força, de 0 a 1 em cada leitura, até o que o conversor lê."""
    sinal = lambda tipo: ralo(rng, n, q.unidades) if tipo == "ralo" else cheio(rng, n, q.baixa, q.alta)
    vai = varia(rng, n, 1, .3); musculo = sinal(q.tipo)
    repouso = q.repouso * tom * varia(rng, n, .5, .25) * sinal("cheio" if q.tipo == "cheio" else rng.choice(["ralo", "cheio"]))
    bate = coracao(rng, n, q.coracao); mexe = balanco(rng, n, q.balanco); tomada = rede(rng, n, q.desvio)
    chia = ruido(rng, n, lambda f: np.interp(f, F_RUIDO, RUIDO) / GANHO_100 * 1e6)
    adc = rng.standard_normal(n) * 1.5 * np.sqrt(8); degrau = (rng.random(n) - .5) * np.sqrt(8)       # em passos, na soma das 8 conversões
    p, k = (2, 746) if q.ganho < 560 else (1.55, 612)                       # opto fraco ou forte: o expoente da curva, e a luz parada, que dá ganho / k volts
    def grava(forca):
        x = filtra(q.esforco * forca * vai * musculo + repouso + bate + mexe) + tomada + chia
        x = (np.maximum(1 + x / 2680, 0) ** p - 1) / p * 2680                # o opto apaga em -2.680 uV
        v = np.clip(3.3 - q.ganho / k - x * q.ganho * 1e-6, .12, 3.3)
        return np.minimum(np.round(v / (3.3 / 4096) * 8 + adc + degrau), 32760).astype(np.uint16)
    return grava

def contrai(n, comeca, sobe, para, cai, forca):
    """A força em cada leitura: sobe em rampa e, depois de "para", cai aos poucos. Em "cai" segundos sobram 5%."""
    t = np.arange(n) / HZ; return forca * np.clip((t - comeca) / sobe, 0, 1) * np.where(t < para, 1, np.exp(-3 * np.maximum(t - para, 0) / cai))

def demora(rng, q): return np.clip((1.4 if q.lento else .7) * np.exp(rng.normal(0, .35)), .2, 3.5)      # para começar, em segundos
def solta(rng, q): return np.clip((4.5 if q.lento else .6) * np.exp(rng.normal(0, .35)), .3, 9)

def aprende(rng, q):
    """A pessoa só faz força depois do pedido, e o pedido espera o músculo soltar. Por isso grava de novo, com um esforço a mais de cada vez."""
    n = 62 * HZ; grava = gravador(np.random.default_rng(rng.integers(1 << 31)), q, n); forca = np.zeros(n)
    # um esforço em cada 12 não sai. São sorteados oito, e a placa só pede três: com menos, os sorteios seguintes mudam
    esforcos = [(0 if rng.random() < .08 else np.exp(rng.normal(0, .25)), demora(rng, q), rng.uniform(.1, .5), rng.uniform(.1, .8), solta(rng, q)) for _ in range(8)]
    for i, (quanto, espera, sobe, passa, cai) in enumerate(esforcos):
        leituras = grava(forca); ponto, pedidos = ensina(leituras)
        if not pedidos[i]: return leituras, ponto
        forca = np.maximum(forca, contrai(n, pedidos[i] + espera, sobe, pedidos[i] + 5 + passa, cai, quanto))

def usa(rng, q, ponto):
    """Quatro janelas, as duas primeiras com força. De cada uma, quando a força começou e quando a placa disparou, em segundos, ou zero."""
    n = 13 * HZ; hoje = np.exp(rng.normal(0, .2)); tom = np.exp(rng.normal(0, .2)); janelas = []
    for tem in 1, 1, 0, 0:
        comeca = rng.uniform(1.5, 5) if tem else 0
        forca = contrai(n, comeca, rng.uniform(.1, .5), comeca + rng.uniform(1.5, 4), solta(rng, q), hoje * np.exp(rng.normal(0, .25))) if tem else np.zeros(n)
        janelas.append((comeca, placa("musculo").escuta(gravador(rng, q, n, tom)(forca).ctypes, n, ponto) / 1000))
    return janelas

# ---- os cenários. Tamanhos em uV; balanço em trancos por segundo ----
FORCAS = 4, 6, 8, 12, 20, 50
CENARIOS = [dict(lento=lento, esforco=esforco, tipo=tipo, repouso=repouso, coracao=coracao, balanco=balanco)
            for lento in (1, 0) for esforco in FORCAS for tipo in ("cheio", "ralo") for repouso, coracao, balanco in ((0, 0, 0), (2, 0, 0), (2, 10, .1), (4, 0, 0))]
# "vezes" é o sinal com força, contado em vezes o repouso. O que se soma é a potência
TENSOS = [dict(lento=lento, esforco=round(repouso * (vezes ** 2 - 1) ** .5, 2), tipo=tipo, repouso=repouso, coracao=0, balanco=0, vezes=vezes)
          for repouso in (10, 25, 40) for vezes in (1.3, 1.6, 2, 2.5, 3.5, 5) for tipo in ("cheio", "ralo") for lento in (0, 1)]
TRANCOS, DURACOES = (5, 12, 40, 200), (60, 100, 120, 150, 200, 300, 400)      # uV e ms

def gente(cen, semente, quantas):
    """De cada pessoa, as janelas dela; ou nada, se a placa não a aceitou."""
    rng = np.random.default_rng(semente); fila = []; R = []
    for _ in range(quantas):
        fila = fila or [pessoa(rng, cen) for _ in range(3)]          # de três em três: de outro jeito sairiam outras pessoas
        q = fila.pop(0); _, ponto = aprende(rng, q); R.append(usa(rng, q, ponto) if ponto else None)
    return R

def duas_regras(i, quantas):
    """De cada pessoa, se a placa a aceita sem a regra da duração e se a aceita com ela."""
    R = []
    for k in range(quantas):
        rng = np.random.default_rng([1000 * (2 + k // 8) + i, k % 8]); leituras, ponto = aprende(rng, pessoa(rng, CENARIOS[i])); R.append((ensina(leituras, "sem_duracao")[0] > 0, ponto > 0))
    return R

def um_tranco(i, j):
    """Quantos de 40 aprendizados com este tranco a placa aceitou. Ele começa uns 2 s depois do pedido, espalhado nos 50 ms de cada medida da placa."""
    return sum(placa("musculo").tranco(TRANCOS[i], 2000 + 50 * v // 40, DURACOES[j], 2463534242 + 7919 * v + 31 * i + 577 * j) for v in range(40))

# ---- os números do guia ----
def mil(n): return f"{n:,}".replace(",", ".")
def virgula(x): return f"{x:.1f}".replace(".", ",")
def cento(parte, todos): return (200 * parte + todos) // (2 * todos)      # 42,5 vira 43

def devagar():                                         # prioridade abaixo do normal
    if os.name == "nt": ctypes.windll.kernel32.SetPriorityClass(ctypes.c_void_p(-1), 0x4000)
    else: os.nice(10)

def roda(juntos, conta, *listas):
    R = []
    with ProcessPoolExecutor(juntos, initializer=devagar) as p:
        for r in p.map(conta, *listas): R.append(r); print(f"\r{len(R)} de {len(listas[0])}", end=" ", file=sys.stderr, flush=True)
    print(file=sys.stderr); return R

def aceitas(P, vale):
    """Quantas pessoas a placa aceitou, e quantas eram, nos cenários que valem."""
    l = [janelas is not None for c, janelas in P if vale(c)]; return sum(l), len(l)

def tabela(quantas, juntos):
    R = roda(juntos, gente, CENARIOS, [5000 + i % 48 for i in range(96)], [quantas] * 96)
    P = [(c, x) for c, l in zip(CENARIOS, R) for x in l]; J = [(c, *j) for c, x in P if x for j in x]
    print(f"São {mil(len(P))} aprendizados e {mil(len(J))} janelas de 10 s, metade com pessoas que demoram a começar e a soltar.\n\nAprendeu, de cada 100 pessoas de mentira:\n")
    print("| Esforço | Repouso calmo | Repouso com 2 µV | Repouso com 4 µV |\n|---:|---:|---:|---:|")
    for f in FORCAS: print(f"| {f} µV |", " | ".join(str(cento(*aceitas(P, lambda c: (c["esforco"], c["repouso"], c["coracao"]) == (f, repouso, 0)))) for repouso in (0, 2, 4)), "|")
    print(f"\nMesmo com força de sobra (12 µV ou mais, repouso calmo), umas {100 - cento(*aceitas(P, lambda c: c['esforco'] >= 12 and not c['repouso']))} em cada 100 não passam.\n")
    com = [(comeca, disparou) for _, comeca, disparou in J if comeca]; atrasos = [disparou - comeca for comeca, disparou in com if disparou >= comeca]
    calmo, agitado = ([disparou for c, comeca, disparou in J if not comeca and bool(c["coracao"]) == tem] for tem in (False, True))
    print(f"| Em quem aprendeu | Resultado |\n|---|---|\n| Esforços percebidos | {mil(len(atrasos))} de {mil(len(com))} ({cento(len(atrasos), len(com))}%) |")
    print(f"| Demora entre a força e o disparo | {virgula(np.median(atrasos))} s na metade dos casos; até {virgula(np.quantile(atrasos, .9))} s em nove de cada dez |")
    print(f"| Disparo sem força, em 10 s | {np.count_nonzero(calmo)} em {mil(len(calmo))} janelas; com coração forte e fio balançando, {np.count_nonzero(agitado)} em {mil(len(agitado))} |\n")

def tenso(quantas, juntos):
    R = roda(juntos, gente, TENSOS, range(5000, 5072), [quantas] * 72); P = [(c, x) for c, l in zip(TENSOS, R) for x in l]
    poucas, todas = aceitas(P, lambda c: c["vezes"] <= 1.6)
    print(f"Em outros {mil(len(P))} aprendizados, com repouso de 10 a 40 µV, {poucas} de {mil(todas)} com esforço de até 1,6 vez o repouso foram aceitos;",
          "; ".join(f"com {vezes} vezes, {cento(*aceitas(P, lambda c: c['vezes'] == vezes))}%" for vezes in (2, 3.5, 5)).replace(".", ",") + ".\n")

def tranco(quantas, juntos):
    A = roda(juntos, um_tranco, [k // 7 for k in range(28)], [k % 7 for k in range(28)]); curtos = [a for k, a in enumerate(A) if DURACOES[k % 7] <= 200]
    print("Sem força nenhuma, aceitos de cada 40 aprendizados, por tamanho e duração do tranco:\n")
    print("| Tranco |", " | ".join(f"{d / 1000:g} s".replace(".", ",") for d in DURACOES), "|\n|---:|" + "---:|" * 7)
    for i, uv in enumerate(TRANCOS): print(f"| {uv} µV |", " | ".join(map(str, A[7 * i:7 * i + 7])), "|")
    print(f"\nSem força nenhuma, trancos de até 0,2 s foram aceitos em {sum(curtos)} de {40 * len(curtos)} aprendizados simulados.")
    P = [x for l in roda(juntos, duas_regras, range(96), [quantas] * 96) for x in l]
    print(f"De {mil(len(P))} pessoas de mentira, testadas com essa regra e sem ela, {sum(sem and not com for sem, com in P)} deixaram de ser aceitas por causa dela.\n")

MODOS = dict(tabela=(tabela, 60), tenso=(tenso, 36), tranco=(tranco, 32))

if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] not in MODOS or len(a) > 3 or not all(x.isdecimal() and int(x) for x in a[1:]): sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True); compila()
    for modo in a[:1] or MODOS:
        conta, quantas = MODOS[modo]; conta(int(a[1]) if len(a) > 1 else quantas, int(a[2]) if len(a) > 2 else 3)
