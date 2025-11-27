use std::{io, process::exit};

use test_project::find_min;


fn main() {

    let mut v = vec![];
    let mut user_input = String::new();
    let stdin = io::stdin();
    println!("Enter number of elements:");
    stdin.read_line(&mut user_input).unwrap();
    if let Ok(n) = user_input.trim().parse::<u8>() {
        for i in 0..n {
            println!("Enter element {i}:");
            user_input.clear();
            stdin.read_line(&mut user_input).unwrap();
            if let Ok(em) = user_input.trim().parse::<i32>() {
                v.push(em);
            }
            else {
                println!("Elements must be of integer type.");
                exit(1);
            }
        }
    } else {
        println!("A number of elements must be of integer type.");
        exit(1);
    }

    let arr = v.as_slice();
    println!("The min element is: {}",find_min(arr));
}