'''
Você deve fazer um programa que apresente a sequencia conforme o exemplo abaixo.
Entrada

Não há nenhuma entrada neste problema.
Saída

Imprima a sequencia conforme exemplo abaixo

'''

for i in range(1, 10, 2):
  inicio_j = i + 6
  for j in range(inicio_j, inicio_j - 3, -1):
    print(f"I={i} J={j}")