/*
Gianzin Berranteiro é um aluno muito inteligente, mas de vez em quando ele gosta de dar uma caçoada de em suas provas. Semana que vem ele terá uma prova de Matemática e o professor disse que uma das questões seria determinar se um número é primo ou não. Como Gianzin costuma usar o bordão “Aqui tem coragem”, na mesma hora ele disse para si mesmo que, independentemente do número da prova, ele iria responder da seguinte forma: “o numero eh sobrinho” (sem aspas).

Nesse exercício, você deverá informar a resposta dada pelo aluno em sua prova de matemática para a questão mencionada acima.


Entrada

Você irá receber um inteiro N (1 ≤ N ≤ 1000), que representa o número informado na prova pelo professor de Gianzin Berranteiro.

Saída


Você deverá imprimir a resposta dada por Gianzin Berranteiro na prova.
*/
use std::io;

fn main(){
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("");
    
    let valor: i64 = input.trim().parse().expect("");
    
    
    println!("o numero eh sobrinho");
    
}