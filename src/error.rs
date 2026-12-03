use std::fmt::Display;

use crate::token::TokenKind;

#[derive(Debug)]
pub enum Error {
    // Use this when a lot of tokens expected
    UnexpectedToken(TokenKind),
    // Use this when only one token expected
    ExpectedToken(TokenKind),
    // Use this when " wasnt closed
    UnclosedString,
    // Use this when lexer cant resolve some strange character. Happens rarely
    UnexpectedChar(char),
}