/*
Faça um programa que leia três valores e apresente o maior dos três valores lidos seguido da mensagem “eh o maior”. Utilize a fórmula:

Obs.: a fórmula apenas calcula o maior entre os dois primeiros (a e b). Um segundo passo, portanto é necessário para chegar no resultado esperado.
Entrada

O arquivo de entrada contém três valores inteiros.
Saída

Imprima o maior dos três valores seguido por um espaço e a mensagem "eh o maior".

*/

use std::io;

fn main(){
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("erro");
    let valorentrada: Vec<&str> = input.trim().split_whitespace().collect();
    
    
    let valora: i64 = valorentrada[0].parse().unwrap();
    let valorb: i64 = valorentrada[1].parse().unwrap();
    let valorc: i64 = valorentrada[2].parse().unwrap();
    
    let maior_ab: i64 = (valora + valorb + (valora - valorb).abs()) / 2;
    let maior: i64 = (maior_ab + valorc + (maior_ab - valorc).abs()) / 2;
    
    println!("{} eh o maior", maior);
}