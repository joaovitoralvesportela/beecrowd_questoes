/*


Leia 3 valores, no caso, variáveis A, B e C, que são as três notas de um aluno. A seguir, calcule a média do aluno, sabendo que a nota A tem peso 2, a nota B tem peso 3 e a nota C tem peso 5. Considere que cada nota pode ir de 0 até 10.0, sempre com uma casa decimal.
Entrada

O arquivo de entrada contém 3 valores com uma casa decimal, de dupla precisão (double).
Saída

Imprima a mensagem "MEDIA" e a média do aluno conforme exemplo abaixo, com 1 dígito após o ponto decimal e com um espaço em branco antes e depois da igualdade
*/


use std::io;

fn main(){
    let mut a = String::new();
    let mut b = String::new();
    let mut c = String::new();
    
    io::stdin().read_line(&mut a).expect("");
    io::stdin().read_line(&mut b).expect("");
    io::stdin().read_line(&mut c).expect("");
    
    let a: f64 = a.trim().parse().expect("");
    let b: f64 = b.trim().parse().expect("");
    let c: f64 = c.trim().parse().expect("");
    let media: f64 = (a * 2.0 + b * 3.0 + c * 5.0) / 10.0;
    
    println!("MEDIA = {:.1}", media);
    
}