mod ast;
mod lexer;
mod parser;
mod token;
mod error;

fn main() {
    let tokens = match lexer::tokenize("10 let x = 11 ") {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Syntax Error: {:?}", err);
            std::process::exit(1)
        }
    };
    match parser::parse(tokens, "10 let x =") {
        Ok(ast) => println!("{:?}\n", ast),
        Err(err) => {
            eprintln!("Syntax Error: {:?}", err);
            std::process::exit(1)
        }
    }
}