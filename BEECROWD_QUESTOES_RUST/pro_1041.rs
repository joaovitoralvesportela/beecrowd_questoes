use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erro");
    let valor: Vec<&str> = input.trim().split_whitespace().collect();
    
    let x: f64 = valor[0].parse().unwrap();
    let y: f64 = valor[1].parse().unwrap();
    
    if x == 0.0 && y == 0.0 {
        println!("Origem");
    } else if x == 0.0 {
        println!("Eixo Y");
    } else if y == 0.0 {
        println!("Eixo X");
    } else if x > 0.0 && y > 0.0{
        println!("Q1");
    } else if x < 0.0 && y >= 0.0 {
        println!("Q2");
    } else if x < 0.0 && y < 0.0 {
        println!("Q3");
    } else {
        println!("Q4");
    }
}
