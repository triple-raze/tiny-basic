use crate::token::{Literal, MathOp};

#[derive(Debug, PartialEq)]
pub enum Expr<'a> {
    Literal {
        literal: Literal,
    },
    Variable {
        name: &'a str,
    },
    Eq {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    Ne {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    Lt {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    Le {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    Gt {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    Ge {
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    BinOp {
        op: MathOp,
        left: Box<Expr<'a>>,
        right: Box<Expr<'a>>,
    },
    UnaryOp {
        op: MathOp,
        expr: Box<Expr<'a>>,
    },
}

#[derive(Debug, PartialEq)]
pub enum RawStmt<'a> {
    Let {
        variable: &'a str,
        expr: Box<Expr<'a>>,
    },
    If {
        condition: Expr<'a>,
        then_branch: Box<RawStmt<'a>>,
        else_branch: Option<Box<RawStmt<'a>>>,
    },
    Print {
        values: Vec<Expr<'a>>,
    },
    Input {
        prompt: Option<&'a str>,
        variables: Vec<&'a str>,
    },
    Goto {
        line: u8,
    },
    Gosub {
        line: u8,
    },
    Return,
    End,
}

#[derive(Debug, PartialEq)]
pub struct Stmt<'a> {
    pub data: RawStmt<'a>,
    pub line_number: u8,
}
