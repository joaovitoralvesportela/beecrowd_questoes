/*
Faça um programa que leia o nome de um vendedor, o seu salário fixo e o total de vendas efetuadas
por ele no mês (em dinheiro). Sabendo que este vendedor ganha 15% de comissão sobre suas vendas 
efetuadas, informar o total a receber no final do mês, com duas casas decimais.

Entrada
O arquivo de entrada contém um texto (primeiro nome do vendedor) e 2 valores de dupla precisão (double) com duas casas decimais, 
representando o salário fixo do vendedor e montante total das vendas efetuadas por este vendedor, respectivamente.

Saída
Imprima o total que o funcionário deverá receber, conforme exemplo fornecido.

*/

use std::io;

fn main(){
    
    let mut nome = String::new();
    let mut salario_fixo = String::new();
    let mut montante_vendas = String::new();
    
    io::stdin().read_line(&mut nome).expect("");
    io::stdin().read_line(&mut salario_fixo).expect("");
    io::stdin().read_line(&mut montante_vendas).expect("");
    
    let nome = nome.trim().to_string();
    let salario_fixo: f64 = salario_fixo.trim().parse().expect("");
    let montante_vendas: f64 = montante_vendas.trim().parse().expect("");
    
    println!("TOTAL = R$ {:.2}", (montante_vendas * 0.15) + salario_fixo);
    
}
