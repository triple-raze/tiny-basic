use crate::token::{Punctuator, TokenKind};

pub fn is_expr_token_kind(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Literal(_)
            | TokenKind::Ident
            | TokenKind::MathOp(_)
            | TokenKind::Eq
            | TokenKind::InequalityOp(_)
            | TokenKind::Punctuator(Punctuator::LParen)
            | TokenKind::Punctuator(Punctuator::RParen)
    )
}
