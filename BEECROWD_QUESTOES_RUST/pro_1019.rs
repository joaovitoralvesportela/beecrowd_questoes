/*
Leia um valor inteiro, que é o tempo de duração em segundos de um determinado evento em uma fábrica, e informe-o expresso no formato horas:minutos:segundos.
Entrada

O arquivo de entrada contém um valor inteiro N.
Saída

Imprima o tempo lido no arquivo de entrada (segundos), convertido para horas:minutos:segundos, conforme exemplo fornecido.
*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let x: i64 = input.split_whitespace().next().unwrap().parse().unwrap();
    
    let horas: i64 = x / 3600;
    let minutos: i64 = (x % 3600) / 60;
    let segundos: i64 = x % 60;
    
    println!("{}:{}:{}", horas, minutos, segundos);
}