'''
Escreva um programa que leia um valor inteiro N. Este N é a quantidade de linhas de saída 
que serão apresentadas na execução do programa.
Entrada

O arquivo de entrada contém um número inteiro positivo N.
Saída

Imprima a saída conforme o exemplo fornecido.

'''
n = int(input())
c = 1

for i in range(n):
    print(f"{c} {c + 1} {c + 2} PUM")
    c += 4