"""O que a pessoa lê. Os números são os de firmware/t2/nucleo/falhas.h e de protocolo/README.md; os testes conferem se falta algum."""

FASE = ['Ligando', 'Parada, pronta para ordens', 'Teste de partida', 'Armando', 'Armada, corrente em zero', 'COM PULSOS', 'Terminando', 'FALHA']

QUEM = ['Ninguém no comando', 'O celular está no comando', 'Este PC está no comando']

RECUSA = {
    1: 'A placa não tem chave gravada.',
    2: 'Segure o botão PAREAR da placa por 3 segundos, com uma haste de plástico.',
    3: 'A placa está com energia nas saídas. Aperte o botão de parada da placa e espere.',
    4: 'A memória da placa está com defeito. Não use.',
    5: 'O celular está no comando, ou a janela de PAREAR foi aberta para ele. Feche o aplicativo do celular e, com esta tela esperando, segure PAREAR por 3 segundos.',
}

LIMITE = 'chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes. Na barra, depois de baixar, solte e pegue a alça outra vez.'

RESULTADO = {
    2: 'A placa não aceita isso agora.', 3: 'Um valor está fora do que a placa aceita.', 4: 'A placa está bloqueada por falha.', 5: 'Falta o teste de partida.',
    6: 'O programa não confere com o que está na placa. Arme de novo.', 7: 'O botão de parada está apertado.', 8: 'A fonte está fora de 10,5 a 13,5 V.',
    9: 'Espere: a placa está descarregando, ou acabou de receber uma parada.', 10: 'A saída ' + LIMITE, 11: 'Este canal está fora do ensaio.',
    12: 'A memória da placa está com defeito.', 13: 'A mensagem chegou repetida e não valeu.', 14: 'A placa não entendeu a mensagem. O programa do PC e o da placa podem ser de versões diferentes.',
    15: 'A subida foi maior que 2 mA de uma vez.', 16: 'A ordem chegou tarde e não valeu.', 17: 'O canal ainda está no descanso entre duas contrações.', 18: 'Por toque, a corrente só sobe durante a contração.',
}

CAMPO = {1: 'frequência (1 a 100 Hz)', 2: 'intervalo entre as fases (80 a 200 µs)', 3: 'soma dos tempos (de 1 a 300 s)', 4: 'duração do ensaio', 5: 'nenhum canal incluído', 6: 'duração da fase (120 a 500 µs)',
         7: 'os pulsos somam mais de 10% do tempo: baixe a frequência ou a fase', 8: 'tempos: rampas até 10 s, e tudo tem de caber no ciclo', 9: 'área'}

_MOTIVO = {
    0: '', 1: 'Parada pedida pelo celular.', 2: 'O tempo do ensaio terminou.', 3: 'O botão de parada foi apertado.', 4: 'A placa ficou sem ouvir o celular e parou sozinha.',
    5: 'A placa ficou 1 minuto armada sem iniciar e desarmou.', 6: 'O teste de partida passou.', 7: 'A placa não percebeu o botão de parada ser apertado e solto no teste.',
    8: 'Parada pedida por este PC.', 9: 'A placa ficou sem ouvir este PC e parou sozinha.',
    20: 'A alimentação interna subiu demais.', 21: 'A energia dos canais caiu: há sobrecarga.', 22: 'A energia dos canais caiu: há sobrecarga.', 23: '{C} não ficou pronto.', 24: '{C} travou por proteção.',
    25: 'O programa da placa atrasou.', 26: '{C} não confirmou a corrente pedida.', 27: 'Os pulsos saíram incompletos.', 28: 'Os canais continuaram com energia depois de desligados.', 29: 'O cristal do relógio parou ou não partiu.',
    41: 'Teste, passo 1: os canais já estavam com energia.', 42: 'Teste, passo 2: a chave de energia ligou sem ordem.', 43: 'Teste, passo 3: a proteção contra travamento não agiu.', 44: 'Teste, passo 4: o botão de parada não cortou a energia.',
    45: 'Teste, passo 5: {c} não ficou pronto.', 46: 'Teste, passo 5: {c} deu avisos errados.', 47: 'Teste, passo 6: {c} não confirmou a corrente pedida.', 48: 'Teste, passo 6: {c} não avisou saída aberta. Pode haver algo ligado na saída.',
    49: 'Teste, passo 7: {c} deu avisos errados.', 50: 'Teste, passo 7: a proteção contra pulsos demais não agiu: {c}.', 51: 'Teste, passo 8: a proteção contra pulso longo não agiu: {c}.', 52: 'Teste, passo 8: a trava não segurou: {c}.',
    53: 'Teste, passo 8: {c} deu avisos errados.', 54: 'Teste, passo 9: {c} não voltou depois da trava.',
}

def motivo(n, canal=255):
    c = f'o canal {canal + 1}' if canal < 3 else 'um canal'
    return _MOTIVO.get(n, f'Motivo {n}, que este programa não conhece.').format(c=c, C=c[0].upper() + c[1:])

def o_que_fazer(n):
    if n in (28, 41, 42, 43): return 'Aperte o botão de parada da placa e tire os 12 V. Desarmar pelo PC pode não desligar os canais.'
    if n == 44: return 'Tire os 12 V. Não use a placa: o botão de parada não está funcionando.'
    if n == 7: return 'Se você apertou e soltou, tire os 12 V e não use a placa: o botão pode não estar funcionando. Se não deu tempo, refaça o teste.'
    if n == 48: return 'Aperte a parada e deixe apertada, espere 15 s, tire tudo das saídas e reconheça a falha. Depois solte a parada e refaça o teste.'
    if n == 29: return 'Aperte a parada e deixe apertada, espere 15 s, esvazie as saídas e reconheça a falha. Se a placa não aceitar, desligue e ligue. Depois solte a parada e refaça o teste. Se repetir, não use a placa.'
    if n >= 20: return 'Aperte a parada e deixe apertada, espere 15 s, esvazie as saídas e reconheça a falha. Depois solte a parada e refaça o teste. Se repetir, não use a placa.'
    return ''

MEXER_NA_CARGA = 'Para mexer na carga: aperte o botão de parada e deixe apertado, confira as três luzes ARMADO apagadas e TP3 abaixo de 0,3 V, e espere 15 s.'
NAO_CHEGOU = 'A PARADA NÃO FOI CONFIRMADA. Aperte agora o botão de parada da placa.'
