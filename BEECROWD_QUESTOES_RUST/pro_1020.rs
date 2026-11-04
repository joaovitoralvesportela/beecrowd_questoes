/*
Leia um valor inteiro correspondente à idade de uma pessoa em dias e informe-a em anos, meses e dias

Obs.: apenas para facilitar o cálculo, considere todo ano com 365 dias e todo mês com 30 dias. Nos casos de teste nunca haverá uma situação que permite 12 meses e alguns dias, como 360, 363 ou 364. Este é apenas um exercício com objetivo de testar raciocínio matemático simples.
Entrada

O arquivo de entrada contém um valor inteiro.
Saída

Imprima a saída conforme exemplo fornecido.

*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let data: i64 = input.trim().parse().expect("");
    
    let ano: i64 = data / 365;
    let resto_ano: i64 = data % 365;
    
    let mes: i64 = resto_ano / 30;
    let qtd_dias: i64 = resto_ano % 30;
    
    println!("{} ano(s)", ano);
    println!("{} mes(es)", mes);
    println!("{} dia(s)", qtd_dias);
}