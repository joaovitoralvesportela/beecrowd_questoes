/*
Escreva um programa que leia três valores com ponto flutuante de dupla precisão: A, B e C. Em seguida, calcule e mostre:
a) a área do triângulo retângulo que tem A por base e C por altura.
b) a área do círculo de raio C. (pi = 3.14159)
c) a área do trapézio que tem A e B por bases e C por altura.
d) a área do quadrado que tem lado B.
e) a área do retângulo que tem lados A e B.
Entrada

O arquivo de entrada contém três valores com um dígito após o ponto decimal.
Saída

O arquivo de saída deverá conter 5 linhas de dados. Cada linha corresponde a uma das áreas descritas acima, sempre com mensagem correspondente e um espaço entre os dois pontos e o valor. O valor calculado deve ser apresentado com 3 dígitos após o ponto decimal.

*/
use std::io;

fn main() {
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("Erro ao ler linha");
    
    let valores: Vec<&str> = input.trim().split_whitespace().collect();

    let valora: f64 = valores[0].parse().unwrap();
    let valorb: f64 = valores[1].parse().unwrap();
    let valorc: f64 = valores[2].parse().unwrap();
    
    let area_triangulo: f64 = (valora * valorc) / 2.0;
    let area_circulo: f64 = 3.14159 * (valorc * valorc);
    let area_trapezio: f64 = (valora + valorb) * valorc / 2.0;
    let area_quadrado: f64 = valorb * valorb;
    let area_retangulo: f64 = valora * valorb;
    
    println!("TRIANGULO: {:.3}", area_triangulo);
    println!("CIRCULO: {:.3}", area_circulo);
    println!("TRAPEZIO: {:.3}", area_trapezio);
    println!("QUADRADO: {:.3}", area_quadrado);
    println!("RETANGULO: {:.3}", area_retangulo);
}