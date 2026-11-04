/*
Leia um valor de ponto flutuante com duas casas decimais. 
Este valor representa um valor monetário. A seguir, calcule o menor número de notas e 
moedas possíveis no qual o valor pode ser decomposto. As notas consideradas são de 100, 50, 20, 10, 5, 2. As moedas possíveis são de 1, 0.50, 0.25, 0.10, 0.05 e 0.01. A seguir mostre a relação de notas necessárias.

Entrada
O arquivo de entrada contém um valor de ponto flutuante N (0 ≤ N ≤ 1000000.00).

Saída
Imprima a quantidade mínima de notas e moedas necessárias para trocar o valor inicial, conforme exemplo fornecido.

Obs: Utilize ponto (.) para separar a parte decimal.

*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Erro");
    
    let valor_lido: f64 = input.trim().parse().expect("Erro ao ler o valor");
    
    let mut resto = (valor_lido * 100.0).round() as i64;
    
    let notas = [10000, 5000, 2000, 1000, 500, 200];
    let moedas = [100, 50, 25, 10, 5, 1];
    
    println!("NOTAS:");
    for &nota in &notas {
        let qtd = resto / nota;
        resto %= nota;
        println!("{} nota(s) de R$ {:.2}", qtd, (nota as f64) / 100.0);
    }
    println!("MOEDAS:");
    for &moeda in &moedas {
        let qtd = resto / moeda;
        resto %= moeda;
        println!("{} moeda(s) de R$ {:.2}", qtd, (moeda as f64) / 100.0);
    }
}