use std::{io, ops::ControlFlow::Break};
use std::cmp::Ordering;
use rand::{self, random_range};



fn main(){
    let dados: u32 = rand::random_range(1..=100);
    let mut contador:u32 = 0;


    loop {
        
        let mut entrada:String =String::new();
        contador = contador + 1;

        println!("Digite um valor:");

         io::stdin()
                    .read_line(&mut entrada)
                    .expect("Não foi um numero que voce digitou!");


        let resposta:u32 = match entrada.trim().parse(){
            Ok(n) => n,
            Err(_) => {
               println!("VocÊ não digitou um Numero");
               continue;
            }


        };
                    
        
     match resposta.cmp(&dados) {
        Ordering::Greater => println!("Menor"),
        Ordering::Equal => {
        println!("VocÊ acertou!!!!! a sua quantidade de vezes foram:{}",contador);
        break;}
        Ordering::Less => println!("Maior")
         
     };

        }
    }


