/*
Leia um valor inteiro N. Este valor será a quantidade de valores inteiros X que serão lidos em seguida.
Mostre quantos destes valores X estão dentro do intervalo [10,20] e quantos estão fora do intervalo, mostrando essas informações.

Entrada
A primeira linha da entrada contém um valor inteiro N (N < 10000), que indica o número de casos de teste.
Cada caso de teste a seguir é um valor inteiro X (-107 < X <107).
 
Saída
Para cada caso, imprima quantos números estão dentro (in) e quantos valores estão fora (out) do intervalo.

*/

#include <stdio.h>

int main(){
    int n, x, dentro = 0, fora = 0;

    scanf("%d", &n);

  for (int i = 0; i < n; i++) {
        scanf("%d", &x);
        if (x >= 10 && x <= 20) {
            dentro++;
        } else {
            fora++;
        }
    }
    printf("%d in\n", dentro);
    printf("%d out\n", fora);
    return 0;
}