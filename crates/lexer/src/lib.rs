pub mod error;
use error::LexerError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    // Single Char
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Semicolon,
    BinaryOp(char),
    Equals,
    Bang,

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenType,
    pub line: u16,
}

impl std::fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::EOF => write!(f, "EOF"),
            TokenType::LeftParen => write!(f, "("),
            TokenType::RightParen => write!(f, ")"),
            TokenType::LeftBrace => write!(f, "{{"),
            TokenType::RightBrace => write!(f, "}}"),
            TokenType::Comma => write!(f, ","),
            TokenType::Dot => write!(f, "."),
            TokenType::Semicolon => write!(f, ";"),
            TokenType::Equals => write!(f, "="),
            TokenType::Bang => write!(f, "!"),
            TokenType::BinaryOp(op) => write!(f, "BinaryOp({op})"),
            TokenType::CompOp(op) => write!(f, "CompOp({op})"),
            TokenType::Identifier(name) => write!(f, "Identifier({name})"),
            TokenType::StrLiteral(s) => write!(f, "StrLiteral({s})"),
            TokenType::Number(n) => write!(f, "Number({n})"),

            // Keywords
            TokenType::Class => write!(f, "class"),
            TokenType::Else => write!(f, "else"),
            TokenType::For => write!(f, "for"),
            TokenType::If => write!(f, "if"),
            TokenType::Or => write!(f, "or"),
            TokenType::Return => write!(f, "return"),
            TokenType::Super => write!(f, "super"),
            TokenType::This => write!(f, "this"),
            TokenType::Let => write!(f, "let"),
            TokenType::While => write!(f, "while"),
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[line {}] {}", self.line, self.kind)
    }
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, LexerError> {
    let mut chars = src.chars().peekable();
    let mut current_line = 1u16;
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
                                break;
                            }
                            chars.next();
                        }
                        continue;
                    } else {
                        TokenType::BinaryOp(tok)
                    }
                } else {
                    TokenType::BinaryOp(tok)
                }
            }

            // Single Character Tokens
            '(' => TokenType::LeftParen,
            ')' => TokenType::RightParen,
            '{' => TokenType::LeftBrace,
            '}' => TokenType::RightBrace,
            ',' => TokenType::Comma,
            '.' => TokenType::Dot,
            ';' => TokenType::Semicolon,
            '=' => TokenType::Equals,

            // Binary Operators
            '+' | '-' | '*' => TokenType::BinaryOp(tok),

            // Two Character Operators
            '!' | '<' | '>' => {
                if let Some(&next) = chars.peek() {
                    if next == '=' {
                        chars.next();
                        TokenType::CompOp(format!("{}=", tok))
                    } else {
                        TokenType::Bang
                    }
                } else {
                    if tok == '!' {
                        TokenType::Bang
                    } else {
                        TokenType::CompOp(tok.to_string())
                    }
                }
            }

            // Functional
            c if c.is_whitespace() => {
                if c == '\n' {
                    current_line += 1;
                }

                continue;
            }
            c if c.is_ascii_digit() => {
                let mut number = String::new();
                number.push(c);

                while let Some(&next) = chars.peek() {
                    if next.is_ascii_digit() {
                        number.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                TokenType::Number(number)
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

            _ => return Err(LexerError::IllegalToken(tok, current_line)),
        };

        tokens.push(Token {
            kind: token,
            line: current_line,
        });
    }

    tokens.push(Token {
        kind: TokenType::EOF,
        line: current_line,
    });

    Ok(tokens)
}

fn match_ident(ident: String) -> TokenType {
    match ident.as_str() {
        "class" => TokenType::Class,
        "else" => TokenType::Else,
        "for" => TokenType::For,
        "if" => TokenType::If,
        "or" => TokenType::Or,
        "return" => TokenType::Return,
        "super" => TokenType::Super,
        "this" => TokenType::This,
        "let" => TokenType::Let,
        "while" => TokenType::While,
        _ => TokenType::Identifier(ident),
    }
}
