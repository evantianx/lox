mod reader;
mod tokenize;
mod parser;
mod evaluate;

fn main() {
    println!("Hello, lox!");
    reader::read_source();
    tokenize::tokenize();
    parser::parser();
    evaluate::evaluate();
}
