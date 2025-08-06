
use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main(){
  println!("This is Manojseetaram...!");
  let  secret_number = rand::thread_rng().gen_range(1..=100);
  println!("The scret number is : {}" , secret_number);
  loop {
   println!("plese enter your guess.");
  let mut guess = String::new();
  io::stdin()
     .read_line(&mut guess)
     .expect("Failed to read line");


     let guess:u32 = match guess.trim().parse() {
         Ok(num)=> num,
        Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
     };     
  
  
println!("You guessed : {guess}");
match guess.cmp(&secret_number) {
    Ordering::Less=>println!("To small"),
    Ordering::Equal=>println!("To Equal"),
    Ordering::Greater=>{
      println!("To Big");
          break;
  }
    }
      }
}