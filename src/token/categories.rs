use strum_macros::Display;

#[derive(Display, Debug, PartialEq, Clone, Copy)]
#[strum(serialize_all = "lowercase")]
pub enum Keyword {
    Let,
    If,
    Then,
    Else,
    Input,
    Print,
    Goto,
    Gosub,
    Return,
    End,
}

#[derive(Display, Debug, PartialEq, Clone, Copy)]
pub enum MathOp {
    #[strum(to_string = "+")]
    Plus,
    #[strum(to_string = "-")]
    Minus,
    #[strum(to_string = "*")]
    Star,
    #[strum(to_string = "/")]
    Slash,
}

#[derive(Display, Debug, PartialEq, Clone, Copy)]
pub enum InequalityOp {
    #[strum(to_string = "<>")]
    Ne,
    #[strum(to_string = "<")]
    Lt,
    #[strum(to_string = "<=")]
    Le,
    #[strum(to_string = ">")]
    Gt,
    #[strum(to_string = ">=")]
    Ge,
}

#[derive(Display, Debug, PartialEq, Clone, Copy)]
pub enum Punctuator {
    #[strum(to_string = ",")]
    Comma,
    #[strum(to_string = ":")]
    Colon,
    #[strum(to_string = ";")]
    Semicolon,

    #[strum(to_string = "(")]
    LParen,
    #[strum(to_string = ")")]
    RParen,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Literal {
    Str,
    Num,
}