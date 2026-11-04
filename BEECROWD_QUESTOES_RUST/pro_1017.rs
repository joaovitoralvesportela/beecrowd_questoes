/*
Joaozinho quer calcular e mostrar a quantidade de litros de combustível gastos em uma viagem, ao utilizar um automóvel que faz 12 KM/L. Para isso, ele gostaria que você o auxiliasse através de um simples programa. Para efetuar o cálculo, deve-se fornecer o tempo gasto na viagem (em horas) e a velocidade média durante a mesma (em km/h). Assim, pode-se obter distância percorrida e, em seguida, calcular quantos litros seriam necessários. Mostre o valor com 3 casas decimais após o ponto.
Entrada

O arquivo de entrada contém dois inteiros. O primeiro é o tempo gasto na viagem (em horas) e o segundo é a velocidade média durante a mesma (em km/h).
Saída

Imprima a quantidade de litros necessária para realizar a viagem, com três dígitos após o ponto decima
*/
use std::io;

fn main(){
    let mut tempo = String::new();
    io::stdin().read_line(&mut tempo).expect("erro");
    let mut velocidade = String::new();
    io::stdin().read_line(&mut velocidade).expect("erro");
    
    let tempo: f64 = tempo.trim().parse().expect("");
    let velocidade: f64 = velocidade.trim().parse().expect("");
    let distancia: f64 = tempo * velocidade;
    
    println!("{:.3}", distancia / 12.0);
}