use std::io;

fn main(){

 let mut entrada01 = String::new();
 let mut entrada02 = String::new();


println!("Digite a temperatura em Fahrenheit");
io::stdin()
          .read_line(&mut entrada01)
          .expect("O valor que voce digitou está errado");

let fahrenheit: f64 = entrada01.trim().parse().expect("Erro");

println!("Digite a temperatura em Celsiu");
io::stdin()
          .read_line(&mut entrada02)
          .expect("O valor que voce digitou está errado");

let celsiu: f64 = entrada02.trim().parse().expect("erro");

let somacel:f64 = (fahrenheit - 32.0) * 5.0/9.0  ;
println!("Celsiu:{}",somacel);

let somafah:f64 = (celsiu *  9.0/5.0) + 32.0 ;
println!("Fahrenheit:{}",somafah);


}
