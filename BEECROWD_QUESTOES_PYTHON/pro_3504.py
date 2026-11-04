'''
Faça um programa que leia uma frase e informe se ela é palíndrome.

Uma frase ou palavra é chamada de palíndrome quando pode ser lida de traz para frente e de frente para traz, que ela eh igual.

ex: arara -> é palíndrome 

Arara  -> nao é palíndrome pq A é diferente de a

a rara -> nao é palíndrome  pq espaço é diferente de r

Entrada

Consiste um uma única linha, contendo uma frase com letras, números, símbolos e espaços, com no máximo 1000 caracteres. 

Saída

O Programa deve escrever "A frase[" seguido da frase lida, depois "] nao eh palindrome" caso não seja palíndrome ou "] eh palindrome"  caso seja palíndrome. Não se esqueça do pulo de linha no final.
'''
s = input()

if s == s[::-1]:
  print(f"A frase [{s}] eh palindrome")
else:
  print(f"A frase [{s}] nao eh palindrome")  