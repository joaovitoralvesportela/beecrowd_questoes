"""
Leia a hora inicial, minuto inicial, hora final e minuto final de um jogo. A seguir calcule a duração do jogo.
Obs: O jogo tem duração mínima de um (1) minuto e duração máxima de 24 horas.

Entrada
Quatro números inteiros representando a hora de início e fim do jogo.

Saida
Mostre a seguinte mensagem: “O JOGO DUROU xxx HORA(S) E YYY MINUTO(S)” .

"""


hora_inicial ,minuto_inicial ,hora_final ,minuto_final = map(int, input().split()) 

inicio_em_minutos = (hora_inicial * 60) + minuto_inicial
fim_em_minutos = (hora_final * 60) + minuto_final

if(fim_em_minutos > inicio_em_minutos):
    duracao = fim_em_minutos - inicio_em_minutos
else:
    duracao = (1440 - inicio_em_minutos) + fim_em_minutos

horas = duracao // 60
minutos = duracao % 60

print(f"O JOGO DUROU {horas} HORA(S) E {minutos} MINUTO(S)")