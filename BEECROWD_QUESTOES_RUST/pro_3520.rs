use std::io;

fn main() {
    let valor_acumulado: i64 = 0;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erro");
    
    let valor: i64 = input.trim().parse().expect("");
    if valor % 2 == 0 {
        let valor_acumulado = valor + 1;
        println!("{}",valor_acumulado);
    } else {
        let valor_acumulado = valor + 2;
        println!("{}",valor_acumulado);
    }
}
