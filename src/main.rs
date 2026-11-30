use tue_2imf35_a1::formulas::Parser;
use ::std::io;

fn main() {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match Parser::parse(input.trim()) {
            Err(err) => println!("Error: {:?}", err),
            Ok(result) => println!("{:?}", result),
        };
    }
}
