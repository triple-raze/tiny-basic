mod categories;
mod kind;
mod span;

pub use categories::*;
pub use kind::TokenKind;
pub use span::Span;

use std::iter::Peekable;
use std::vec::IntoIter;
use std::str::CharIndices;

pub struct Token {
    pub kind: TokenKind,
    pub span: Span
}

pub type TokenIter = Peekable<IntoIter<Token>>;
