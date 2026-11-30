use std::io::{self, BufRead};

fn main(){
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
    
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        
        let mut partes = line.split_whitespace();
        let v: i64 = partes.next().unwrap().parse().unwrap();
        let t: i64 = partes.next().unwrap().parse().unwrap();
        
        let r = 2 * v * t;
        println!("{}",r);
    }
}
