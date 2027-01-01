use crate::is_even::is_even;
use std::env;

pub fn run() {
    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("is_even") => {
            let n = args
                .next()
                .expect("Unexcepted a number")
                .parse::<i32>()
                .expect("Invalid Usage");
            is_even(n);
        }
        Some(_) => println!("Why an unknown args ;) "),
        None => println!("You forget a args nerd ;)\n"),
    }
}
