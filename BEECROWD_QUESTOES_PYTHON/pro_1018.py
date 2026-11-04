# Leia um valor inteiro. A seguir, calcule o menor número de notas possíveis (cédulas) no qual o valor pode ser decomposto. 
# As notas consideradas são de 100, 50, 20, 10, 5, 2 e 1. A seguir mostre o valor lido e a relação de notas necessárias.
# Entrada

# O arquivo de entrada contém um valor inteiro N (0 < N < 1000000).
# Saída

# Imprima o valor lido e, em seguida, a quantidade mínima de notas de cada tipo necessárias, conforme o exemplo fornecido.
# Não esqueça de imprimir o fim de linha após cada linha, caso contrário seu programa apresentará a mensagem: “Presentation Error”

'''n = int(input())

n100 = n // 100 
n100_resto = n % 100 

n50 = n100_resto // 50 
n50_resto = n100_resto % 50

n20 = n50_resto // 20
n20_resto = n50_resto % 20

n10 = n20_resto // 10
n10_resto = n20_resto % 10

n5 = n10_resto // 5
n5_resto = n10_resto % 5

n2 = n5_resto // 2
n2_resto = n5_resto % 2

n1 = n2_resto // 1
n1_resto = n2_resto % 1 

print(n)
print(f"{n100} nota(s) de R$ 100,00")
print(f"{n50} nota(s) de R$ 50,00")
print(f"{n20} nota(s) de R$ 20,00")
print(f"{n10} nota(s) de R$ 10,00")
print(f"{n5} nota(s) de R$ 5,00")
print(f"{n2} nota(s) de R$ 2,00")
print(f"{n1} nota(s) de R$ 1,00")'''

#Resolvendo o problema com listas e for 

n = int(input())
print(n)

notas = [100, 50, 20 , 10, 5 , 2 , 1]
resto = n

for nota in notas:
    qtd = resto // nota # -> Calcula a qtd de notas 
    resto = resto % nota # -> Calcula o valor monetario que ainda resta
    print(f"{qtd} nota(s) de R$ {nota},00")