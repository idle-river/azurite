use std::{iter::Peekable, vec::IntoIter};

use ast::{Expr, Program, Stmt};
use lexer::Token;

pub struct Interpreter {
    tokens: Peekable<IntoIter<Token>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            tokens: vec![].into_iter().peekable(),
        }
    }

    pub fn produce_ast(&mut self, tokens: Vec<Token>) -> Program {
        self.tokens = tokens.into_iter().peekable();
        let mut program = Program { body: vec![] };

        while self.tokens.peek() != Some(&Token::EOF) {
            program.body.push(self.parse_stmt());
        }

        program
    }

    fn parse_stmt(&mut self) -> Stmt {
        // Since there is only one stmt variant
        Stmt::Expr(self.parse_expr())
    }

    fn parse_expr(&mut self) -> Expr {
        unimplemented!()
    }
}
