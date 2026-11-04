# Leia 3 valores reais (A, B e C) e verifique se eles formam ou não um triângulo. Em caso positivo,
# calcule o perímetro do triângulo e apresente a mensagem:

# Perimetro = XX.X

# Em caso negativo, calcule a área do trapézio que tem A e B como base e C como altura, mostrando a mensagem

# Area = XX.X

# Entrada
# A entrada contém três valores reais.

# Saída
# O resultado deve ser apresentado com uma casa decimal.

a,b,c = input().split()
a = float(a)
b = float(b)
c = float(c)

if (a + b) > c and (a + c) > b and (b + c) > a:
    p = a + b + c
    print(f"Perimetro = {p:.1f}")
else:
    t = ((a + b) * c) / 2
    print(f"Area = {t:.1f}")
