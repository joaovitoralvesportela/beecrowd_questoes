/*
Entrada

O arquivo de entrada contém dois valores inteiros correspondentes ao código e à quantidade de um item conforme tabela acima.
Saída
O arquivo de saída deve conter a mensagem "Total: R$ " seguido pelo valor a ser pago, com 2 casas após o ponto decimal.
*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Erro");
    let valor: Vec<&str> = input.trim().split_whitespace().collect();
    
    let codigo: i64 = valor[0].parse().unwrap();
    let quantidade: f64 = valor[1].parse().unwrap();
    
    if codigo == 1 {
        let cachorro_quente: f64 = quantidade * 4.00; 
        println!("Total: R$ {:.2}", cachorro_quente);
    } else if codigo == 2 {
        let x_salada: f64 = quantidade * 4.50;
        println!("Total: R$ {:.2}", x_salada);
    } else if codigo == 3 {
        let x_bacon: f64 = quantidade * 5.00;
        println!("Total: R$ {:.2}", x_bacon);
    } else if codigo == 4 {
        let torrada_simples: f64 = quantidade * 2.00;
        println!("Total: R$ {:.2}", torrada_simples);
    } else if codigo == 5 {
        let refrigerante: f64 = quantidade * 1.50;
        println!("Total: R$ {:.2}", refrigerante);
    } 
}