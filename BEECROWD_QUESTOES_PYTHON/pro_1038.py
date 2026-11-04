# Com base na tabela abaixo, escreva um programa que leia o código de um item e a quantidade deste item. 
# A seguir, calcule e mostre o valor da conta a pagar.

# Entrada

# O arquivo de entrada contém dois valores inteiros correspondentes ao código e
# à quantidade de um item conforme tabela acima.

# Saída
# O arquivo de saída deve conter a mensagem "Total: R$ " seguido pelo valor a ser pago, com 2 casas após o ponto decimal.


for i in range(1):
    num = input().split(" ")
    cod = int(num[0])
    qtd = int(num[1])
if(cod == 1):
    cachorroquente = (qtd * 4.00)
    print(f"Total: R$ {cachorroquente:.2f}")
elif(cod == 2):
    xsalada = (qtd * 4.50)
    print(f"Total: R$ {xsalada:.2f}")
elif(cod == 3):
    xbacon = (qtd * 5.00)
    print(f"Total: R$ {xbacon:.2f}")
elif(cod == 4):
    torrada = (qtd * 2.00)
    print(f"Total: R$ {torrada:.2f}")
elif(cod == 5):
    refrigerante = (qtd * 1.50)
    print(f"Total: R$ {refrigerante:.2f}")

#Problema Resolvido!