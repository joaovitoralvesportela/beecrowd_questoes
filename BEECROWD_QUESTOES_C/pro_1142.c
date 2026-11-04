/*
Escreva um programa que leia um valor inteiro N. Este N é a quantidade de linhas de saída que serão apresentadas na execução do programa.
Entrada

O arquivo de entrada contém um número inteiro positivo N.
Saída

Imprima a saída conforme o exemplo fornecido.

*/

#include <stdio.h>

int main(){
    int n, c = 1;
    if(scanf("%d", &n) == 1) {
        for(int i = 0;i < n;i++){
            printf("%d %d %d PUM\n", c, c + 1, c + 2);
            c += 4;
        }
    }
    return 0;
}