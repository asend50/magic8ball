/*
By: <Asen Doiron>
Date: 2026-03-26
Program Details: <The purpose of this program is to allow the user to ask the 8-ball a question and recieve a random answer.>
*/

use rand::{Rng, rng, rngs::ThreadRng};

fn answer(dice: i32) {
    if dice == 1 {
        println!("Yes");
    } else if dice == 2 {
        println!("Definetly");
    } else if dice == 3 {
        println!("Maybe");
    } else if dice == 4 {
        println!("Probably");
    } else if dice == 5 {
        println!("No");
    } else if dice == 6 {
        println!("Definetly not");
    } else {
        println!("Error: Invalid output");
    }}
fn main() {
let mut rng: ThreadRng = rng();
 println!("Enter a question:");
 let mut question = String::new();
 std::io::stdin()
    .read_line(&mut question)
    .expect("Failed to read line");
    let dice: i32 = {
        let this = &mut rng;
        let range = 1..=6;
        this.random_range(range)
    };
    answer(dice);}
    

