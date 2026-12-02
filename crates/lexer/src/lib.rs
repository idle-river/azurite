pub mod error;
use error::LexerError;

pub enum Token {
    // Single Char
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Semicolon,
    BinaryOp(char),

    // Two Character
    CompOp(String),

    // Literals
    Identifier(String),
    StrLiteral(String),
    Number(String),

    // Keywords
    Class,
    Else,
    For,
    If,
    Or,
    Return,
    Super,
    This,
    Let,
    While,

    // Other Tokens
    EOF,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::EOF => write!(f, "EOF"),
            Token::LeftParen => write!(f, "("),
            Token::RightParen => write!(f, ")"),
            Token::LeftBrace => write!(f, "{{"),
            Token::RightBrace => write!(f, "}}"),
            Token::Comma => write!(f, ","),
            Token::Dot => write!(f, "."),
            Token::Semicolon => write!(f, ";"),
            Token::BinaryOp(op) => write!(f, "BinaryOp({op})"),
            Token::CompOp(op) => write!(f, "CompOp({op})"),
            Token::Identifier(name) => write!(f, "Identifier({name})"),
            Token::StrLiteral(s) => write!(f, "StrLiteral({s})"),
            Token::Number(n) => write!(f, "Number({n})"),

            // Keywords
            Token::Class => write!(f, "class"),
            Token::Else => write!(f, "else"),
            Token::For => write!(f, "for"),
            Token::If => write!(f, "if"),
            Token::Or => write!(f, "or"),
            Token::Return => write!(f, "return"),
            Token::Super => write!(f, "super"),
            Token::This => write!(f, "this"),
            Token::Let => write!(f, "let"),
            Token::While => write!(f, "while"),
        }
    }
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, LexerError> {
    let mut chars = src.chars().peekable();
    let mut current_line = 0u16;
    let mut tokens = vec![];

    while let Some(tok) = chars.next() {
        let token = match tok {
            // Comments
            '/' => {
                if let Some(&next) = chars.peek() {
                    if next == '/' {
                        // Skip the rest of the line
                        while let Some(&next) = chars.peek() {
                            if next == '\n' {
                                current_line += 1;
                                break;
                            }
                            chars.next();
                        }
                    }
                    continue;
                }

                Token::BinaryOp(tok)
            }

            // Single Character Tokens
            '(' => Token::LeftParen,
            ')' => Token::RightParen,
            '{' => Token::LeftBrace,
            '}' => Token::RightBrace,
            ',' => Token::Comma,
            '.' => Token::Dot,
            ';' => Token::Semicolon,

            // Binary Operators
            '+' | '-' | '*' => Token::BinaryOp(tok),

            // Functional
            c if c.is_whitespace() => {
                if c == '\n' {
                    current_line += 1;
                }

                continue;
            }
            c if c.is_ascii_digit() => {
                let mut number = String::new();

                while let Some(&next) = chars.peek() {
                    if next.is_ascii_digit() {
                        number.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                Token::Number(number)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut identifier = String::new();
                identifier.push(c);

                while let Some(&next) = chars.peek() {
                    if next.is_ascii_alphanumeric() || next == '_' {
                        identifier.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                match_ident(identifier)
            }

            _ => return Err(LexerError::IllegalToken(tok.to_owned(), current_line)),
        };

        tokens.push(token);
    }

    tokens.push(Token::EOF);

    Ok(tokens)
}

fn match_ident(ident: String) -> Token {
    match ident.as_str() {
        "class" => Token::Class,
        "else" => Token::Else,
        "for" => Token::For,
        "if" => Token::If,
        "or" => Token::Or,
        "return" => Token::Return,
        "super" => Token::Super,
        "this" => Token::This,
        "let" => Token::Let,
        "while" => Token::While,
        _ => Token::Identifier(ident),
    }
}
