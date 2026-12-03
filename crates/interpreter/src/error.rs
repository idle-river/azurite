use lexer::Token;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum InterpreterError<'a> {
    IllegalToken(&'a Token, u16),
}

impl std::fmt::Display for InterpreterError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterError::IllegalToken(tok, line) => {
                write!(f, "[line {}] found illegal token: {}", line, tok.kind)
            }
        }
    }
}

impl std::error::Error for InterpreterError<'_> {}
