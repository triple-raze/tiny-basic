use std::borrow::Cow;

use stdext::function_name;

use crate::ast::{Expr, RawStmt, Stmt};
use crate::error::Error;
use crate::parser::expr::parse_expr;
use crate::parser::utils::{is_expr_token_kind};
use crate::token::{Keyword, Literal, Punctuator, TokenKind, TokenIter};

const INTERNAL_EOF_ERR_MSG: &'static str = "It should be impossible to get this error. Its either unexpected EOF or unexcepted token.";

/// Makes "_ => unreachable!" case for match cases if even first token is wrong.
macro_rules! unreachable_parse_raw_stmt {
    () => {{
        let stmt = function_name!().replace("parse_", "").replace("_raw_stmt", "");
        unreachable!("parse_{stmt}_raw_stmt should be used on {stmt} statement")
    }};
}

fn parse_let_raw_stmt<'a>(iter: &mut TokenIter, src: &'a str) -> Result<RawStmt<'a>, Error> {
    const ERR: Error = Error::UnexpectedToken(TokenKind::Eof);

    let first_token = iter.next().ok_or(ERR)?;
    let second_token = iter.next().ok_or(ERR)?;
    let third_token = iter.next().ok_or(ERR)?;

    let token_kinds = [
        first_token.kind,
        second_token.kind,
        third_token.kind,
    ];

    let variable_name = second_token.span.slice(src);

    let expr: Expr = parse_expr(iter, src)?;

    match token_kinds {
        [TokenKind::Keyword(Keyword::Let), TokenKind::Ident, TokenKind::Eq] => Ok(RawStmt::Let {
            variable: variable_name,
            expr: Box::new(expr),
        }),
        [TokenKind::Keyword(Keyword::Let), TokenKind::Ident, ..] => Err(Error::ExpectedToken(TokenKind::Eq)),
        [TokenKind::Keyword(Keyword::Let), ..] => Err(Error::ExpectedToken(TokenKind::Ident)),
        _ => unreachable_parse_raw_stmt!(),
    }
}

fn parse_if_raw_stmt<'a>(iter: &mut TokenIter, src: &'a str) -> Result<RawStmt<'a>, Error> {
    let if_token_kind = iter.next().expect(INTERNAL_EOF_ERR_MSG).kind;
    let condition = parse_expr(iter, src)?;

    let then_token_kind = iter.next().expect(INTERNAL_EOF_ERR_MSG).kind;
    let then_branch = parse_raw_stmt(iter, src)?;

    let else_token_kind;
    let else_branch;

    if let Some(token) = iter.peek()
    && token.kind == TokenKind::Keyword(Keyword::Else) {
        else_token_kind = iter.next().map(|t| t.kind);
        else_branch = Some(parse_raw_stmt(iter, src)?);
    } else {
        else_token_kind = None;
        else_branch = None;
    }

    match (if_token_kind, then_token_kind, else_token_kind) {
        (
            TokenKind::Keyword(Keyword::If),
            TokenKind::Keyword(Keyword::Then),
            Some(TokenKind::Keyword(Keyword::Else)),
        ) => Ok(RawStmt::If {
            condition,
            then_branch: Box::new(then_branch),
            else_branch: Some(Box::new(else_branch.unwrap())),
        }),
        (TokenKind::Keyword(Keyword::If), TokenKind::Keyword(Keyword::Then), None) => Ok(RawStmt::If {
            condition,
            then_branch: Box::new(then_branch),
            else_branch: None,
        }),
        (TokenKind::Keyword(Keyword::If), ..) => Err(Error::ExpectedToken(TokenKind::Keyword(Keyword::Else))),
        _ => unreachable!("parse_let_raw_stmt should be used on let statement"),
    }
}

fn parse_print_raw_stmt<'a>(iter: &mut TokenIter, src: &'a str) -> Result<RawStmt<'a>, Error> {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_print_raw_stmt"),
    };

    let mut values: Vec<Expr> = Vec::new();

    while let Some(token) = iter.peek() {
        if is_expr_token_kind(&token.kind) {
            values.push(parse_expr(iter, src)?);
        } else if token.kind == TokenKind::Punctuator(Punctuator::Comma) {
            iter.next();
        } else {
            break;
        }
    }

    match token.kind {
        TokenKind::Keyword(Keyword::Print) => Ok(RawStmt::Print { values }),
        _ => unreachable!("parse_print_raw_stmt should be used on print statement"),
    }
}

fn parse_input_raw_stmt(iter: &mut TokenIter) -> RawStmt {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_input_raw_stmt"),
    };

    let prompt = match iter.next() {
        Some(TokenKind::Literal(Literal::Str(name))) => Some(name),
        _ => None,
    };

    let variables = iter
        .by_ref()
        .map_while(|item| match item {
            TokenKind::Literal(Literal::Str(name)) => Some(name),
            _ => None,
        })
        .collect();

    match token {
        TokenKind::Keyword(Keyword::Input) => RawStmt::Input { prompt, variables },
        _ => unreachable!("parse_input_raw_stmt should be used on input statement"),
    }
}

fn parse_goto_raw_stmt<'a>(iter: &mut TokenIter) -> Result<RawStmt, Cow<'a, str>> {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_input_raw_stmt while fetching goto token"),
    };

    let line_token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_input_raw_stmt while fetching line number"),
    };

    let line = match line_token {
        TokenKind::Literal(Literal::Num(value)) => value as u8,
        token => {
            let err_msg = format!("excepted line number, found {} token", token);
            return Err(Cow::Owned(err_msg));
        }
    };

    match token {
        TokenKind::Keyword(Keyword::Goto) => Ok(RawStmt::Goto { line }),
        _ => unreachable!("parse_goto_raw_stmt should be used on goto statement"),
    }
}

fn parse_gosub_raw_stmt<'a>(iter: &mut TokenIter) -> Result<RawStmt, Cow<'a, str>> {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_gosub_raw_stmt while fetching goto token"),
    };

    let line_token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_gosub_raw_stmt while fetching line number"),
    };

    let line = match line_token {
        TokenKind::Literal(Literal::Num(value)) => value as u8,
        token => {
            let err_msg = format!("excepted line number, found {} token", token);
            return Err(Cow::Owned(err_msg));
        }
    };

    match token {
        TokenKind::Keyword(Keyword::Gosub) => Ok(RawStmt::Gosub { line }),
        _ => unreachable!("parse_gosub_raw_stmt should be used on gosub statement"),
    }
}

fn parse_return_raw_stmt(iter: &mut TokenIter) -> RawStmt {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_return_raw_stmt"),
    };

    match token {
        TokenKind::Keyword(Keyword::Return) => RawStmt::Return,
        _ => unreachable!("parse_return_raw_stmt should be used on return statement"),
    }
}

fn parse_end_raw_stmt(iter: &mut TokenIter) -> RawStmt {
    let token = match iter.next() {
        Some(t) => t,
        None => unreachable!("unexcepted EOF in parse_end_raw_stmt"),
    };

    match token {
        TokenKind::Keyword(Keyword::End) => RawStmt::End,
        _ => unreachable!("parse_end_raw_stmt should be used on end statement"),
    }
}

fn parse_raw_stmt<'a>(iter: &mut TokenIter, src: &'a str) -> Result<RawStmt<'a>, Error> {
    match iter.peek().unwrap() {
        TokenKind::Keyword(keyword) => {
            let raw_stmt = match keyword {
                Keyword::Let => parse_let_raw_stmt(iter, src)?,
                Keyword::If => parse_if_raw_stmt(iter, src)?,
                Keyword::Print => parse_print_raw_stmt(iter)?,
                Keyword::Input => parse_input_raw_stmt(iter),
                Keyword::Goto => parse_goto_raw_stmt(iter)?,
                Keyword::Gosub => parse_gosub_raw_stmt(iter)?,
                Keyword::Return => parse_return_raw_stmt(iter),
                Keyword::End => parse_end_raw_stmt(iter),
                Keyword::Else | Keyword::Then => {
                    let err_msg = format!("keyword '{:?}' should not be used standalone", keyword);
                    return Err(Cow::Owned(err_msg));
                }
            };
            Ok(raw_stmt)
        }
        token => {
            let err_msg = format!("unexcepted {} token", token);
            Err(Cow::Owned(err_msg))
        }
    }
}

/// It is internal implementation and it should get iterator instead of vector.
fn parse_stmts<'a>(iter: &mut TokenIter) -> Result<Vec<Stmt>, Cow<'a, str>> {
    let mut ast: Vec<Stmt> = Vec::new();
    let mut line_number = 0;

    while let Some(token) = iter.peek() {
        match token {
            TokenKind::Keyword(_) => {
                let raw_stmt = parse_raw_stmt(iter)?;
                let stmt = Stmt {
                    data: raw_stmt,
                    line_number,
                };
                ast.push(stmt);
            }
            &TokenKind::Literal(Literal::Num(num)) => {
                line_number = num as u8;
                iter.next();
            }
            token => {
                let err_msg = format!(
                    "unexcepted token '{}'. excepted keyword or line number",
                    token
                );
                return Err(Cow::Owned(err_msg));
            }
        }
    }

    Ok(ast)
}

pub fn parse<'a>(tokens: Vec<TokenKind>) -> Result<Vec<Stmt>, Cow<'a, str>> {
    let mut iter: TokenIter = tokens.into_iter().peekable();

    parse_stmts(&mut iter)
}
