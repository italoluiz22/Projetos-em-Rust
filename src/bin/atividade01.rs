use std::io::{self, Read, stdin};



fn main(){
    let mut entrada01: String = String::new();
    let mut entrada02: String = String::new();

    println!("Digite o primeiro valor");
    io::stdin()
               .read_line(&mut entrada01)
               .expect("Falha ao receber sua entrada");

    let numero01: i32 = entrada01.trim().parse().expect("Valor invalido");
    
    println!("Digite o segundo valor");
    io::stdin()
                .read_line(&mut entrada02)
                .expect("Falha ao receber sua entrada");
    
    let numero02: i32 = entrada02.trim().parse().expect("Numero invalido");

    let soma: i32 = numero01 + numero02;
    println!("A soma dos valores é {}",soma);
}