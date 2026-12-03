mod error;

use ast::{Expr, Program, Stmt};
use lexer::{Token, TokenType};
use std::iter::Peekable;
use std::vec::IntoIter;

use crate::error::InterpreterError;

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new().into_iter().peekable(),
        }
    }

    pub fn produce_ast(&mut self, tokens: Vec<Token>) -> Result<Program, InterpreterError<'_>> {
        self.tokens = tokens.into_iter().peekable();
        let mut statements = Vec::new();

        while self.tokens.peek().is_some() {
            statements.push(self.parse_stmt()?);
        }

        Ok(Program { body: statements })
    }

    fn eat(&mut self) -> Option<Token> {
        self.tokens.next()
    }

    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    fn expect<P>(&mut self, predicate: P, expected: &str) -> Token
    where
        P: Fn(&Token) -> bool,
    {
        let token = self.eat().unwrap();
        if !predicate(&token) {
            panic!("Expected {}, but found {:?}", expected, token);
        }

        token
    }

    fn parse_stmt(&mut self) -> Result<Stmt, InterpreterError<'_>> {
        self.parse_primary_expr().map(Stmt::Expr)
    }

    fn parse_primary_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        let token = self.tokens.peek().unwrap();

        match &token.kind {
            TokenType::Number(num) => {
                let number = num.parse().unwrap();
                self.eat();
                Ok(Expr::Number(number))
            }
            TokenType::Identifier(name) => {
                let name = name.clone();
                self.eat();
                Ok(Expr::Identifier(name))
            }
            _ => Err(InterpreterError::IllegalToken(token, token.line)),
        }
    }
}
