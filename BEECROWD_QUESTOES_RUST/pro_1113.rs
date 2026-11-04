/*
Leia uma quantidade indeterminada de duplas de valores inteiros X e Y. Escreva para cada X e Y uma mensagem que indique se estes valores foram digitados em ordem crescente ou decrescente.
Entrada

A entrada contém vários casos de teste. Cada caso contém dois valores inteiros X e Y. A leitura deve ser encerrada ao ser fornecido valores iguais para X e Y.
Saída

Para cada caso de teste imprima “Crescente”, caso os valores tenham sido digitados na ordem crescente, caso contrário imprima a mensagem “Decrescente”.

*/
use std::io;

fn main(){
    while true {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("erro");
        let valor: Vec<&str> = input.trim().split_whitespace().collect();
        
        let a: i64 = valor[0].parse().unwrap();
        let b: i64 = valor[1].parse().unwrap();
        
        if a > b {
            println!("Decrescente");
        } else if a < b {
            println!("Crescente");
        } else {
            break
        }
    }
}
