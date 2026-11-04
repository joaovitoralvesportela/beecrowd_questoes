'''
Pedrinho está organizando um evento em sua Universidade. O evento deverá ser no mês de Abril, iniciando e terminando dentro do mês. O problema é que Pedrinho quer calcular o tempo que o evento vai durar, uma vez que ele sabe quando inicia e quando termina o evento.

Sabendo que o evento pode durar de poucos segundos a vários dias, você deverá ajudar Pedrinho a calcular a duração deste evento.
Entrada

Como entrada, na primeira linha vai haver a descrição “Dia”, seguido de um espaço e o dia do mês no qual o evento vai começar. Na linha seguinte, será informado o momento no qual o evento vai iniciar, no formato hh : mm : ss. Na terceira e quarta linha de entrada haverá outra informação no mesmo formato das duas primeiras linhas, indicando o término do evento.
Saída

Na saída, deve ser apresentada a duração do evento, no seguinte formato:

W dia(s)
X hora(s)
Y minuto(s)
Z segundo(s)

Obs: Considere que o evento do caso de teste para o problema tem duração mínima de 1 minuto.

'''






'''
linha1 = input("Dia ").split()
dia1 = int(linha1[0])

hora1, minuto1 , segundo1 = input().split()
hora1 = int(hora1)
minuto1 = int(minuto1)
segundo1 = int(segundo1)

linha2 = input("Dia ").split()
dia2 = int(linha2[0])

hora2, minuto2 , segundo2 = input().split()
hora2 = int(hora2)
minuto2 = int(minuto2)
segundo2 = int(segundo2)


total_segundos1 = dia1 * 86400 + hora1 * 3600 + minuto1 * 60 + segundo1 # Total de segundos do inicio

total_segundos2 = dia2 * 86400 + hora2 * 3600 + minuto2 * 60 + segundo2 # Total de segundos do fim


duracao = total_segundos2 - total_segundos1


dias = duracao // 86400
resto = duracao % 86400

horas = resto // 3600
resto = resto % 3600

minutos = resto // 60

segundos = resto % 60


print(f"{dias} dia(s)\n{horas} hora(s)\n{minutos} minuto(s)\n{segundos} segundo(s)")


'''

d1 = int(input().split()[1])
h1, m1, s1 = map(int, input().split(":"))

t1 = s1 + m1*60 + h1*60*60 + d1*24*60*60

d2 = int(input().split()[1])
h2, m2, s2 = map(int, input().split(":"))

t2 = s2 + m2*60 + h2*60*60 + d2*24*60*60

dif = t2 - t1 
d = dif // (24*60*60)
dif = dif % (24*60*60)

h = dif // (60*60)
dif = dif % (60*60)

m = dif // (60)
dif = dif % (60)

s = dif 

print(f"{d} dia(s)")
print(f"{h} hora(s)")
print(f"{m} minuto(s)")
print(f"{s} segundo(s)")



