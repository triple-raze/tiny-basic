use strum_macros::Display;
use crate::token::categories::*;

#[derive(Display, Debug, PartialEq, Clone, Copy)]
pub enum TokenKind {
    Keyword(Keyword),
    MathOp(MathOp),
    InequalityOp(InequalityOp),
    Punctuator(Punctuator),
    // These is valued tokens (tokens with values, as counterpart of constant tokens like keywords)
    Literal(Literal),
    Ident,

    // Eq has two meanings depending on context (comprasion and assignment)
    #[strum(to_string = "=")]
    Eq,
    // Its a keyword, but its ignored after lexing. Seperating these helps keep code cleaner
    Rem, 
    // Special token. Helps keep
    #[strum(to_string = "EOF")]
    Eof
}

impl TokenKind {
    pub const OPERATORS: &[&str] = &["+", "-", "*", "/", "=", "<>", "<", "<=", ">", ">="];
    pub const PUNCTUATORS: &[char] = &[',', ':', ';', '(', ')'];

    pub fn from_lexeme(s: &str) -> Self {
        match s {
            "LET" => Self::Keyword(Keyword::Let),
            "IF" => Self::Keyword(Keyword::If),
            "THEN" => Self::Keyword(Keyword::Then),
            "INPUT" => Self::Keyword(Keyword::Input),
            "PRINT" => Self::Keyword(Keyword::Print),
            "GOTO" => Self::Keyword(Keyword::Goto),
            "GOSUB" => Self::Keyword(Keyword::Gosub),
            "RETURN" => Self::Keyword(Keyword::Return),
            "END" => Self::Keyword(Keyword::End),
            "REM" => Self::Rem,
            // TODO: add these in (currently non-existent) interactive mode
            // "CLEAR" => Self::Keyword(Keyword::Clear),
            // "LIST" => Self::Keyword(Keyword::List),
            // "RUN" => Self::Keyword(Keyword::Run),
            "+" => Self::MathOp(MathOp::Plus),
            "-" => Self::MathOp(MathOp::Minus),
            "*" => Self::MathOp(MathOp::Star),
            "/" => Self::MathOp(MathOp::Slash),
            "=" => Self::Eq,
            "<>" => Self::InequalityOp(InequalityOp::Ne),
            "<" => Self::InequalityOp(InequalityOp::Lt),
            "<=" => Self::InequalityOp(InequalityOp::Le),
            ">" => Self::InequalityOp(InequalityOp::Gt),
            ">=" => Self::InequalityOp(InequalityOp::Ge),
            "," => Self::Punctuator(Punctuator::Comma),
            ":" => Self::Punctuator(Punctuator::Colon),
            ";" => Self::Punctuator(Punctuator::Semicolon),
            "(" => Self::Punctuator(Punctuator::LParen),
            ")" => Self::Punctuator(Punctuator::RParen),
            _ => match s.parse::<i16>() {
                Ok(_) => Self::Literal(Literal::Num),
                Err(_) => Self::Ident,
            },
        }
    }

    /// Used primarily in math operators context
    pub fn from_char_lexeme(ch: char) -> Self {
        let mut buffer = [0; 4];
        let s = ch.encode_utf8(&mut buffer);

        TokenKind::from_lexeme(s)
    }
}
