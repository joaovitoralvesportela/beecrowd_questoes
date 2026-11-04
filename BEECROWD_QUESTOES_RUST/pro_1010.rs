/*
Neste problema, deve-se ler o código de uma peça 1, o número de peças 1, o valor unitário de cada peça 1, o código de uma peça 2, o número de peças 2 e o valor unitário de cada peça 2. Após, calcule e mostre o valor a ser pago.
Entrada

O arquivo de entrada contém duas linhas de dados. Em cada linha haverá 3 valores, respectivamente dois inteiros e um valor com 2 casas decimais.
Saída

A saída deverá ser uma mensagem conforme o exemplo fornecido abaixo, lembrando de deixar um espaço após os dois pontos e um espaço após o "R$". O valor deverá ser apresentado com 2 casas após o ponto.

*/


use std::io;

fn main(){
    
    let mut linha1 = String::new();
    let mut linha2 = String::new();

    io::stdin().read_line(&mut linha1).expect("Erro");
    io::stdin().read_line(&mut linha2).expect("Erro");

    let partes: Vec<&str> = linha1.trim().split_whitespace().collect();
    let partes2: Vec<&str> = linha2.trim().split_whitespace().collect();

    let cod: f64 = partes[0].parse().unwrap();
    let qtd: f64 = partes[1].parse().unwrap();
    let vlr: f64 = partes[2].parse().unwrap();

    let cod2: f64 = partes2[0].parse().unwrap();
    let qtd2: f64 = partes2[1].parse().unwrap();
    let vlr2: f64 = partes2[2].parse().unwrap();
    
    let valor: f64 = (qtd * vlr) + (qtd2 * vlr2);

    println!("VALOR A PAGAR: R$ {:.2}", valor);
    
    
}