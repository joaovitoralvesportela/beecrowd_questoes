/* 
Leia 4 valores inteiros A, B, C e D. A seguir, se B for maior do que C e se D for maior do que A, e a soma de C com D for maior que a soma de A e B e se C e D, ambos, forem positivos e se a variável A for par escrever a mensagem "Valores aceitos", senão escrever "Valores nao aceitos".
Entrada

Quatro números inteiros A, B, C e D.
Saída

Mostre a respectiva mensagem após a validação dos valores
*/

use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erro");
    let valor: Vec<&str> = input.trim().split_whitespace().collect();
    
    let a: i64 = valor[0].parse().unwrap();
    let b: i64 = valor[1].parse().unwrap();
    let c: i64 = valor[2].parse().unwrap();
    let d: i64 = valor[3].parse().unwrap();
    
    if(b > c && d > a && (c + d) > (a + b) && c >= 0 && d >= 0 && a % 2 == 0){
        println!("Valores aceitos");
    } else {
        println!("Valores nao aceitos");
    }
}