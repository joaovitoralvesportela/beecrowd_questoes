/*
Leia dois valores inteiros, no caso para variáveis A e B. A seguir, calcule a soma entre elas e atribua à variável SOMA. A seguir escrever o valor desta variável.
Entrada

O arquivo de entrada contém 2 valores inteiros.
Saída

Imprima a mensagem "SOMA" com todas as letras maiúsculas, com um espaço em branco antes e depois da igualdade seguido pelo valor correspondente à soma de A e B. 
*/


use std::io;

fn main(){
    let mut a = String::new();
    let mut b = String::new();

    io::stdin().read_line(&mut a).expect("");
    io::stdin().read_line(&mut b).expect("");

    let a: i128 = a.trim().parse().expect("Digite um numero:");
    let b: i128 = b.trim().parse().expect("Digite um numero:");
    let soma: i128 = a + b;

    println!("SOMA = {}", soma);
}
