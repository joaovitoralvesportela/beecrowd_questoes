/*
Leia 2 valores inteiros e armazene-os nas variáveis A e B.
Efetue a soma de A e B atribuindo o seu resultado na variável X. 
Imprima X conforme exemplo apresentado abaixo. Não apresente mensagem alguma além daquilo que está sendo especificado e não esqueça de imprimir o fim de linha após o resultado, caso contrário, você receberá "Presentation Error".

Entrada
A entrada contém 2 valores inteiros.

Saída
Imprima a mensagem "X = " (letra X maiúscula) seguido pelo valor da variável X e pelo final de linha. Cuide para que tenha um espaço antes e depois do sinal de igualdade, conforme o exemplo abaixo.
*/


use std::io;

fn main() {
    
    let mut a = String::new();
    let mut b = String::new();
    
    io::stdin().read_line(&mut a).expect("");
    io::stdin().read_line(&mut b).expect("");
    
    let a: i128 = a.trim().parse().expect("Por favor, digite um número válido!");
    let b: i128 = b.trim().parse().expect("Por favor, digite um número válido!");
    let x: i128 = a + b;
    
    println!("X = {}", x);
}