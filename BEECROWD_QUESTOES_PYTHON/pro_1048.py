# A empresa ABC resolveu conceder um aumento de salários a
# seus funcionários de acordo com a tabela abaixo:

# Leia o salário do funcionário e calcule e mostre o novo salário, bem como o valor de reajuste ganho
# e o índice reajustado, em percentual.

# Entrada
# A entrada contém apenas um valor de ponto flutuante, com duas casas decimais.

# Saída
# Imprima 3 linhas na saída: o novo salário, o valor ganho de reajuste (ambos devem ser apresentados com 2 casas decimais)
# e o percentual de reajuste ganho, conforme exemplo abaixo.


valor = float(input())

if valor <= 400.00:
    percentual = 15
elif valor <= 800.00:
    percentual = 12
elif valor <= 1200.00:
    percentual = 10
elif valor <= 2000.00:
    percentual = 7
else:
    percentual = 4

reajuste = valor * (percentual / 100)
novo_valor = reajuste + valor

print(f"Novo salario: {novo_valor:.2f}")
print(f"Reajuste ganho: {reajuste:.2f}")
print(f"Em percentual: {percentual} %")