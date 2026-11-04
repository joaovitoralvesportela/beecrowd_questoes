/*
Leia quatro valores inteiros A, B, C e D. A seguir, calcule e mostre a diferença do produto de A e B pelo produto de C e D segundo a fórmula: DIFERENCA = (A * B - C * D).
Entrada

O arquivo de entrada contém 4 valores inteiros.
Saída

Imprima a mensagem DIFERENCA com todas as letras maiúsculas, conforme exemplo abaixo, com um espaço em branco antes e depois da igualdade.
*/

use std::io;

fn main(){
    let mut a = String::new();
    let mut b = String::new();
    let mut c = String::new();
    let mut d = String::new();
    
    io::stdin().read_line(&mut a).expect("");
    io::stdin().read_line(&mut b).expect("");
    io::stdin().read_line(&mut c).expect("");
    io::stdin().read_line(&mut d).expect("");
    
    let a: i128 = a.trim().parse().expect("");
    let b: i128 = b.trim().parse().expect("");
    let c: i128 = c.trim().parse().expect("");
    let d: i128 = d.trim().parse().expect("");
    let diferenca: i128 = a * b - c * d;
    
    println!("DIFERENCA = {}", diferenca);
}