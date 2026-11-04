# Leia 1 valor inteiro N (2 < N < 1000). A seguir, mostre a tabuada de N:      
# 1 x N = N2 x N = 2N...10 x N = 10N

# Entrada
# A entrada contém um valor inteiro N (2 < N < 1000).

# Saída
# Imprima a tabuada de N, conforme o exemplo fornecido.

valor = int(input())
for numero in range(1 , 11):
     resultado = numero * valor
     print(f"{numero} x {valor} = {resultado}")
  
