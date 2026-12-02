mod ast;
mod lexer;
mod parser;
mod token;
mod error;

fn main() {
    println!("{}", 123);
}

// fn main1() {
//     let tokens = match lexer::tokenize("10 let x =") {
//         Ok(t) => t,
//         Err(msg) => {
//             eprintln!("Syntax Error: {}", msg);
//             std::process::exit(1)
//         }
//     };

//     match parser::parse(tokens) {
//         Ok(ast) => println!("{:?}\n", ast),
//         Err(msg) => {
//             eprintln!("Syntax Error: {}", msg);
//             std::process::exit(1)
//         }
//     }
// }
