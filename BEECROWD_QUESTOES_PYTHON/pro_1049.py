'''
Neste problema, você deverá ler 3 palavras que definem o tipo de animal possível segundo o
esquema abaixo, da esquerda para a direita.  Em seguida conclua qual dos animais seguintes foi escolhido,
através das três palavras fornecidas.

A entrada contém 3 palavras, uma em cada linha, necessárias para identificar o animal segundo a figura acima, com todas as letras minúsculas.

Imprima o nome do animal correspondente à entrada fornecida.
'''

palavra1 = input()
palavra2 = input()
palavra3 = input()

if (palavra1 == "vertebrado"):
    if palavra2 == "ave":
        if palavra3 == "carnivoro":
            print("aguia")
        else:
            print("pomba")
    elif palavra2 == "mamifero":
        if palavra3 == "onivoro":
            print("homem")
        else:
            print("vaca")
elif palavra1 == "invertebrado":
    if palavra2 == "inseto":
        if palavra3 == "hematofago":
            print("pulga")
        else:
            print("lagarta")
    elif palavra2 == "anelideo":
        if palavra3 == "hematofago":
            print("sanguessuga")
        else:
            print("minhoca")

