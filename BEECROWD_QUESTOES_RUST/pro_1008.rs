/*
Escreva um programa que leia o número de um funcionário, seu número de horas trabalhadas,
o valor que recebe por hora e calcula o salário desse funcionário.
A seguir, mostre o número e o salário do funcionário, com duas casas decimais.

Entrada
O arquivo de entrada contém 2 números inteiros e 1 número com duas casas decimais, representando o número, quantidade de horas trabalhadas e o valor que o funcionário recebe por hora trabalhada, respectivamente.

Saída
Imprima o número e o salário do funcionário, conforme exemplo fornecido, com um espaço em branco antes e depois da igualdade. No caso do salário, também deve haver um espaço em branco após o $.

*/

use std::io;

fn main(){
    
    let mut funcionarios = String::new();
    let mut quantidade_horas = String::new();
    let mut salario = String::new();
    
    io::stdin().read_line(&mut funcionarios).expect("");
    io::stdin().read_line(&mut quantidade_horas).expect("");
    io::stdin().read_line(&mut salario).expect("");
    
    let funcionarios: i64 = funcionarios.trim().parse().expect("");
    let quantidade_horas: f64 = quantidade_horas.trim().parse().expect("");
    let salario: f64 = salario.trim().parse().expect("");
    
    println!("NUMBER = {}", funcionarios);
    println!("SALARY = U$ {:.2}", quantidade_horas * salario);
}