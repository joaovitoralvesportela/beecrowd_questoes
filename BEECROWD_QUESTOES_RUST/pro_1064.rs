use std::io;

fn main() {
    
    let mut valores_positivos: f64 = 0.0;
    let mut soma_valores: f64 = 0.0;

    for _ in 0..6 {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("erro");
        let valor: f64 = input.trim().parse().expect("erro");

        if valor > 0.0 {
            
            valores_positivos += 1.0;
            soma_valores += valor;
        }
    }

    let media: f64 = soma_valores / valores_positivos;

    println!("{:.0} valores positivos", valores_positivos);
    println!("{:.1}", media);
}
