use crate::error::Error::{self, UnexpectedToken};
use crate::ast::Expr;
use crate::token::{InequalityOp, MathOp, Punctuator, Token, TokenKind, TokenIter};

const DEFAULT_PRECEDENCE: u8 = 0;
const COMPARSION_PRECEDENCE: u8 = 1;
const PLUS_MINUS_PRECEDENCE: u8 = 2;
const STAR_SLASH_PRECEDENCE: u8 = 3;

// precedence means priority of tokens in math expression
const fn precedence_from_math_op(op: &MathOp) -> u8 {
    match op {
        MathOp::Plus | MathOp::Minus => PLUS_MINUS_PRECEDENCE,
        MathOp::Star | MathOp::Slash => STAR_SLASH_PRECEDENCE,
    }
}

// Literals and variables should have precedence=0
const fn precedence_from_token_kind(kind: &TokenKind) -> u8 {
    match kind {
        TokenKind::MathOp(op) => precedence_from_math_op(&op),
        TokenKind::InequalityOp(_) => COMPARSION_PRECEDENCE,
        TokenKind::Eq => COMPARSION_PRECEDENCE,
        _ => DEFAULT_PRECEDENCE,
    }
}

/// Parses token without left expression (unary operators, variables, literals)
fn nud<'a>(token: Token, iter: &mut TokenIter, src: &'a str) -> Result<Expr<'a>, Error> {
    match token.kind {
        TokenKind::MathOp(op) => {
            if op != MathOp::Minus {
                return Err(UnexpectedToken(TokenKind::MathOp(op)));
            };

            let expr = parse_expr_with_precedence(iter, src, u8::MAX)?;
            Ok(Expr::UnaryOp {
                op,
                expr: Box::new(expr),
            })
        }
        TokenKind::Punctuator(Punctuator::LParen) => {
            let expr = parse_expr_with_precedence(iter, src, 0)?;
            if let Some(token) = iter.next()
                && token.kind != TokenKind::Punctuator(Punctuator::LParen) {
                    return Err(Error::ExpectedToken(TokenKind::Punctuator(Punctuator::LParen)))
                }
            Ok(expr)
        }
        TokenKind::Ident => Ok(Expr::Variable { name: token.span.slice(src) }),
        TokenKind::Literal(literal) => Ok(Expr::Literal { literal }),
        token => {
            Err(Error::UnexpectedToken(token))
        }
    }
}

/// Parses token with left expression (binary operators)
fn led<'a>(left: Expr<'a>, token: TokenKind, iter: &mut TokenIter, src: &'a str) -> Result<Expr<'a>, Error> {
    let expr = match token {
        TokenKind::MathOp(op) => {
            let right = parse_expr_with_precedence(iter, src, precedence_from_math_op(&op) + 1)?;
            Expr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            }
        }
        TokenKind::Eq => {
            let right = parse_expr_with_precedence(iter, src, COMPARSION_PRECEDENCE + 1)?;
            Expr::Eq {
                left: Box::new(left),
                right: Box::new(right),
            }
        }
        TokenKind::InequalityOp(op) => {
            let right = parse_expr_with_precedence(iter, src, COMPARSION_PRECEDENCE + 1)?;
            match op {
                InequalityOp::Ne => Expr::Ne {
                    left: Box::new(left),
                    right: Box::new(right),
                },
                InequalityOp::Lt => Expr::Lt {
                    left: Box::new(left),
                    right: Box::new(right),
                },
                InequalityOp::Le => Expr::Le {
                    left: Box::new(left),
                    right: Box::new(right),
                },
                InequalityOp::Gt => Expr::Gt {
                    left: Box::new(left),
                    right: Box::new(right),
                },
                InequalityOp::Ge => Expr::Ge {
                    left: Box::new(left),
                    right: Box::new(right),
                },
            }
        }
        _ => return Err(Error::UnexpectedToken(token)),
    };
    Ok(expr)
}

/// It is internal implementation and it should get iterator instead of vector
fn parse_expr_with_precedence<'a>(
    iter: &mut TokenIter,
    src: &'a str,
    min_precedence: u8,
) -> Result<Expr<'a>, Error> {
    let first = iter.next().ok_or(Error::UnexpectedToken(TokenKind::Eof))?;
    let mut left = nud(first, iter, src)?;

    while let Some(token) = iter.peek() {
        if token.kind == TokenKind::Punctuator(Punctuator::LParen)
            || token.kind == TokenKind::Punctuator(Punctuator::RParen)
        {
            break;
        };

        if precedence_from_token_kind(&token.kind) < min_precedence {
            break;
        }

        let next = iter.peek().unwrap();
        match next.kind {
            TokenKind::MathOp(_) | TokenKind::Eq | TokenKind::InequalityOp(_) => {
                left = led(left, iter.next().unwrap().kind, iter, src)?
            }
            _ => break,
        }
    }

    Ok(left)
}

pub fn parse_expr<'a>(iter: &mut TokenIter, src: &'a str) -> Result<Expr<'a>, Error> {
    parse_expr_with_precedence(iter, src, 0)
}
