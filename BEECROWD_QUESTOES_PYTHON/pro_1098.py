'''
Você deve fazer um programa que apresente a sequencia conforme o exemplo abaixo.
Entrada

Não há nenhuma entrada neste problema.
Saída

Imprima a sequencia conforme exemplo abaixo

'''
for k in range(11):
    i = k * 0.2
    for c in range(1, 4):
        j = i + c
        i_int = round(i)
        j_int = round(j)
        i_str = f"{i_int}" if abs(i - i_int) < 1e-9 else f"{i:.1f}"
        j_str = f"{j_int}" if abs(j - j_int) < 1e-9 else f"{j:.1f}"
        print(f"I={i_str} J={j_str}")