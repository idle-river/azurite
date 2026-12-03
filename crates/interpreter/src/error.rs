use ast::Expr;

#[derive(Debug, PartialEq, Clone, Copy)]

pub enum InterpreterError<'a> {
    IllegalExpr(&'a Expr, u16),
}

impl std::fmt::Display for InterpreterError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterError::IllegalExpr(expr, line) => {
                write!(f, "[line {}] found illegal expression: {:?}", line, expr)
            }
        }
    }
}

impl std::error::Error for InterpreterError<'_> {}
