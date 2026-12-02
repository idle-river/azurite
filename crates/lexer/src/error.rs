#[derive(Debug, PartialEq, Clone, Copy)]
pub enum LexerError {
    IllegalToken(char, u16),
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexerError::IllegalToken(tok, line) => {
                write!(f, "[line {}] found illegal token: {}", line, tok)
            }
        }
    }
}

impl std::error::Error for LexerError {}
