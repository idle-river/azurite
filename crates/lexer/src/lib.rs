pub mod error;
use error::LexerError;

pub enum Token {
    EOF,
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, LexerError> {
    let mut chars = src.chars().peekable();
    let mut current_line = 0u16;
    let mut tokens = vec![];

    while let Some(tok) = chars.peek() {
        match tok {
            _ => return Err(LexerError::IllegalToken(tok.to_owned(), current_line)),
        }
    }

    tokens.push(Token::EOF);

    Ok(tokens)
}
