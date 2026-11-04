'''
Leia 3 valores inteiros e ordene-os em ordem crescente. No final,
 mostre os valores em ordem crescente, uma linha em branco e em seguida, os valores na sequência como foram lidos.
Entrada
A entrada contem três números inteiros.

Saída
Imprima a saída conforme foi especificado.
'''
numeros = []

a, b, c = input().split()

a = int(a)
b = int(b)
c = int(c)

linha = [a, b, c]
linha.sort()

print(linha[0])
print(linha[1])
print(linha[2])

print()

print(a)
print(b)
print(c)
