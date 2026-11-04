/*
Leia um valor inteiro. A seguir, calcule o menor número de notas possíveis (cédulas) no qual o 
valor pode ser decomposto. As notas consideradas são de 100, 50, 20, 10, 5, 2 e 1. 
A seguir mostre o valor lido e a relação de notas necessárias.
Entrada

O arquivo de entrada contém um valor inteiro N (0 < N < 1000000).
Saída

Imprima o valor lido e, em seguida, a quantidade mínima de notas de cada tipo necessárias, conforme o exemplo fornecido. Não esqueça de imprimir o fim de linha após cada linha, caso contrário seu programa apresentará a mensagem: “Presentation Error”.

*/

use std::io;

fn main(){
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Erro");
    
    let nvalor: i64 = n.trim().parse().expect("");
    
    let n100: i64 = nvalor / 100;
    let n100_resto: i64 = nvalor % 100;

    let n50: i64 = n100_resto / 50;
    let n50_resto: i64 = n100_resto % 50;

    let n20: i64 = n50_resto / 20;
    let n20_resto: i64 = n50_resto % 20;

    let n10: i64 = n20_resto / 10;
    let n10_resto: i64 = n20_resto % 10;

    let n5: i64 = n10_resto / 5;
    let n5_resto: i64 = n10_resto % 5;

    let n2: i64 = n5_resto / 2;
    let n2_resto: i64 = n5_resto % 2;

    let n1: i64 = n2_resto / 1;
    let n1_resto: i64 = n2_resto % 1;

    print!("{}",n);
    println!("{} nota(s) de R$ 100,00", n100);
    println!("{} nota(s) de R$ 50,00", n50);
    println!("{} nota(s) de R$ 20,00", n20);
    println!("{} nota(s) de R$ 10,00", n10);
    println!("{} nota(s) de R$ 5,00", n5);
    println!("{} nota(s) de R$ 2,00", n2);
    println!("{} nota(s) de R$ 1,00", n1);
}