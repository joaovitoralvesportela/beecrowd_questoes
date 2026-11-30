use std::io;

fn main(){
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erro");
    
    let mut inputb = String::new();
    io::stdin().read_line(&mut inputb).expect("erro");
    
    let a: i64 = input.trim().parse().expect("");
    let p: i64 = inputb.trim().parse().expect("");
    
    let t: i64 = (p - 2 * a) / 2;
    let g: i64 = a - t;
    
    println!("{}", t);
    println!("{}", g);
    
}
