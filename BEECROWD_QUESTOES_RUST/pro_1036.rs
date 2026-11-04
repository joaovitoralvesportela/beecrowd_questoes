/*
Leia 3 valores de ponto flutuante e efetue o cálculo das raízes da equação de Bhaskara. Se não for possível calcular as raízes, mostre a mensagem correspondente “Impossivel calcular”, caso haja uma divisão por 0 ou raiz de numero negativo.
Entrada

Leia três valores de ponto flutuante (double) A, B e C.
Saída

Se não houver possibilidade de calcular as raízes, apresente a mensagem "Impossivel calcular". Caso contrário, imprima o resultado das raízes com 5 dígitos após o ponto, com uma mensagem correspondente conforme exemplo abaixo. Imprima sempre o final de linha após cada mensagem.

*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erro");
    let valor: Vec<&str> = input.trim().split_whitespace().collect();
    
    let a: f64 = valor[0].parse().unwrap();
    let b: f64 = valor[1].parse().unwrap();
    let c: f64 = valor[2].parse().unwrap();

    let delta: f64 = b.powf(2.0) - 4.0*a*c;
    
    if a != 0.0 && delta >= 0.0 {
        let x1: f64 = (-b + delta.sqrt()) / (2.0 * a);
        let x2: f64 = (-b - delta.sqrt()) / (2.0 * a);
        println!("R1 = {:.5}",x1);
        println!("R2 = {:.5}",x2);
    } else {
        println!("Impossivel calcular");
    } 
}