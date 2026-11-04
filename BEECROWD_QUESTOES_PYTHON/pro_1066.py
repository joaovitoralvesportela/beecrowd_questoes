'''
Leia 5 valores Inteiros. A seguir mostre quantos valores digitados foram pares, quantos valores digitados foram ímpares, quantos valores digitados foram positivos e quantos valores digitados foram negativos.
Entrada

O arquivo de entrada contém 5 valores inteiros quaisquer.
Saída

Imprima a mensagem conforme o exemplo fornecido, uma mensagem por linha, não esquecendo o final de linha após cada uma.

'''
valores_positivos = 0
valores_negativos = 0
valor_impar = 0
valor_par = 0

for i in range(5):
  valor = int(input())
  if valor % 2 ==0:
    valor_par +=1
  else:
    valor_impar +=1
  
  if valor > 0: 
    valores_positivos +=1 
  elif valor < 0:
    valores_negativos +=1

print(f"{valor_par} valor(es) par(es)")
print(f"{valor_impar} valor(es) impar(es)")
print(f"{valores_positivos} valor(es) positivo(s)")
print(f"{valores_negativos} valor(es) negativo(s)")