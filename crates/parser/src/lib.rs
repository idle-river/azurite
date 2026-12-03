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

        while self.not_eof() {
            statements.push(self.statement()?);
        }

        Ok(Program { body: statements })
    }

    fn not_eof(&mut self) -> bool {
        if let Some(token) = self.tokens.peek() {
            !matches!(token.kind, TokenType::EOF)
        } else {
            false
        }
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

    fn statement(&mut self) -> Result<Stmt, InterpreterError<'_>> {
        self.equality_expr().map(Stmt::Expr)
    }

    fn primary_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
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
            TokenType::LeftParen => {
                self.eat(); // consume '('
                let expr = self.equality_expr()?;
                self.expect(|t| matches!(t.kind, TokenType::RightParen), "')'");
                Ok(expr)
            }
            _ => Err(InterpreterError::IllegalToken(token, token.line)),
        }
    }

    fn equality_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        let mut expr = self.comparison_expr()?;

        while let Some(token) = self.tokens.peek() {
            let is_equality = match &token.kind {
                TokenType::CompOp(op) => op == "==" || op == "!=",
                _ => false,
            };

            if !is_equality {
                break;
            }

            let op = self.eat().unwrap().kind;
            let right = self.comparison_expr()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn comparison_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        let mut expr = self.additive_expr()?;

        while let Some(token) = self.tokens.peek() {
            let is_comparison = match &token.kind {
                TokenType::CompOp(op) => op == "<" || op == "<=" || op == ">" || op == ">=",
                _ => false,
            };

            if !is_comparison {
                break;
            }

            let op = self.eat().unwrap().kind;
            let right = self.additive_expr()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn additive_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        let mut expr = self.multiplicative_expr()?;

        while let Some(token) = self.tokens.peek() {
            let is_additive = match &token.kind {
                TokenType::BinaryOp(op) => *op == '+' || *op == '-',
                _ => false,
            };

            if !is_additive {
                break;
            }

            let op = self.eat().unwrap().kind;
            let right = self.multiplicative_expr()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn multiplicative_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        let mut expr = self.unary_expr()?;

        while let Some(token) = self.tokens.peek() {
            let is_multiplicative = match &token.kind {
                TokenType::BinaryOp(op) => *op == '*' || *op == '/',
                _ => false,
            };

            if !is_multiplicative {
                break;
            }

            let op = self.eat().unwrap().kind;
            let right = self.unary_expr()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn unary_expr(&mut self) -> Result<Expr, InterpreterError<'_>> {
        if let Some(token) = self.tokens.peek() {
            let is_unary = match &token.kind {
                TokenType::BinaryOp(op) => *op == '+' || *op == '-',
                _ => false,
            };

            if is_unary {
                let op = self.eat().unwrap().kind;
                let expr = self.unary_expr()?;
                return Ok(Expr::Unary {
                    op,
                    expr: Box::new(expr),
                });
            }
        }

        self.primary_expr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lexer::tokenize;

    fn parse_expression(source: &str) -> Expr {
        let tokens = tokenize(source).unwrap();
        let program = Parser::new().produce_ast(tokens).unwrap();
        let [Stmt::Expr(expr)] = program.body.as_slice() else {
            panic!("expected one expression statement");
        };
        expr.clone()
    }

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        assert_eq!(
            parse_expression("3 + 5 * 3"),
            Expr::Binary {
                left: Box::new(Expr::Number(3.0)),
                op: TokenType::BinaryOp('+'),
                right: Box::new(Expr::Binary {
                    left: Box::new(Expr::Number(5.0)),
                    op: TokenType::BinaryOp('*'),
                    right: Box::new(Expr::Number(3.0)),
                }),
            }
        );
    }

    #[test]
    fn parentheses_override_operator_precedence() {
        assert_eq!(
            parse_expression("(3 + 5) * 3"),
            Expr::Binary {
                left: Box::new(Expr::Binary {
                    left: Box::new(Expr::Number(3.0)),
                    op: TokenType::BinaryOp('+'),
                    right: Box::new(Expr::Number(5.0)),
                }),
                op: TokenType::BinaryOp('*'),
                right: Box::new(Expr::Number(3.0)),
            }
        );
    }
}
