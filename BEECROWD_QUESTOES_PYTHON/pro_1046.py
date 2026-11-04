"""
Leia a hora inicial e a hora final de um jogo. A seguir calcule a duração do jogo,
sabendo que o mesmo pode começar em um dia e terminar em outro,
tendo uma duração mínima de 1 hora e máxima de 24 horas.

Entrada
A entrada contém dois valores inteiros representando a hora de início e a hora de fim do jogo.

Saida
Apresente a duração do jogo

"""

hora_inicial, hora_final = map(int, input().split())

if hora_final > hora_inicial:
    duracao = hora_final - hora_inicial
else:
    hora_final <= hora_inicial
    duracao = (24 - hora_inicial) + hora_final
print(f"O JOGO DUROU {duracao} HORA(S)")