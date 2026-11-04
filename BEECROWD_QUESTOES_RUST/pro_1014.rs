/*Calcule o consumo médio de um automóvel sendo fornecidos a distância total percorrida (em Km) e o total de combustível gasto (em litros).
Entrada

O arquivo de entrada contém dois valores: um valor inteiro X representando a distância total percorrida (em Km), e um valor real Y representando o total de combustível gasto, com um dígito após o ponto decimal.
Saída

Apresente o valor que representa o consumo médio do automóvel com 3 casas após a vírgula, seguido da mensagem "km/l".
*/

use std::io;

fn main(){
    let mut x = String::new();
    let mut y = String::new();
    
    io::stdin().read_line(&mut x).expect("");
    io::stdin().read_line(&mut y).expect("");
    
    let x: i64 = x.trim().parse().expect("");
    let y: f64 = y.trim().parse().expect("");
    
    println!("{:.3} km/l", (x as f64) / y);
}