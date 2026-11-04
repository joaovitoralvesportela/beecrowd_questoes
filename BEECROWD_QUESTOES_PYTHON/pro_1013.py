# Faça um programa que leia três valores e apresente o maior dos três valores lidos seguido da mensagem 
# “eh o maior”. Utilize a fórmula:

# Obs.: a fórmula apenas calcula o maior entre os dois primeiros (a e b).
#  Um segundo passo, portanto é necessário para chegar no resultado esperado.
# Entrada

# O arquivo de entrada contém três valores inteiros.
# Saída

# Imprima o maior dos três valores seguido por um espaço e a mensagem "eh o maior".

'''valor = []
for i in range(1):
    valor = list(map(int, input().split()))
    a = valor[0]
    b = valor[1]
    c = valor[2]
    #verificar o maior
    if a > b and a > c:
        print(f"{a} eh o maior")
    elif b > a and b > c:
        print(f"{b} eh o maior")
    elif c > a and c > b:
        print(f"{c} eh o maior")'''

'''valor = []
for i in range(1):
    valor = list(map(int, input().split()))
    a = valor[0]
    b = valor[1]
    c = valor[2]
    maior = (a + b + abs(a - b)) / 2
    if maior < c:
        print(f"{c} eh maior")
    else:
        print(f"{maior} eh maior")
    # if c > a and c > b and c > maior:
    #     print(f"{c} eh maior")'''


'''
valor = []
for i in range(1):
    valor = list(map(int, input().split()))
    a = int(valor[0])
    b = int(valor[1])
    c = int(valor[2])
    maior = (a + b + abs(a - b)) / 2
    if maior > c:
        print(f"{maior:.1f} eh o maior")
    else:
        print(f"{c:.1f} eh o maior")

'''


#==========Codigo feito no youtube==================

import math

def main():
    a, b, c = input().split()
    a = int(a)
    b = int(b)
    c = int(c)

    maior_ab = (a + b + abs(a - b)) / 2
    maior = (maior_ab + c + abs(maior_ab - c)) / 2
    print(int(maior), "eh o maior") 
main()