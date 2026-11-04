'''
Leia 6 valores. Em seguida, mostre quantos destes valores digitados foram positivos. 
Na próxima linha, deve-se mostrar a média de todos os valores positivos digitados, com um dígito após o ponto decimal.

Entrada
A entrada contém 6 números que podem ser valores inteiros ou de ponto flutuante. Pelo menos um destes números será positivo.

Saída
O primeiro valor de saída é a quantidade de valores positivos. A próxima linha deve mostrar a média dos valores positivos digitados.

'''

valores_positivos = 0
soma_valores = 0
for i in range(6):
    valores = float(input())
    if valores > 0:
        valores_positivos += 1
        soma_valores += valores
media = soma_valores / valores_positivos

print(f"{valores_positivos} valores positivos")
print(f"{media:.1f}")
