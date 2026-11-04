/*


Leia dois valores inteiros. A seguir, calcule o produto entre estes dois valores e atribua esta operação à variável PROD. A seguir mostre a variável PROD com mensagem correspondente.   
Entrada

O arquivo de entrada contém 2 valores inteiros.
Saída

Imprima a mensagem "PROD" e a variável PROD conforme exemplo abaixo, com um espaço em branco antes e depois da igualdade. 
*/

use std::io;

fn main(){
    let mut a = String::new();
    let mut b = String::new();

    io::stdin().read_line(&mut a).expect("");
    io::stdin().read_line(&mut b).expect("");

    let a: i128 = a.trim().parse().expect("");
    let b: i128 = b.trim().parse().expect("");
    let prod: i128 =  a * b;
    
    println!("PROD = {}", prod);
    
}