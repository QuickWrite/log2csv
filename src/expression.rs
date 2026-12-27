use std::iter::{Iterator, Peekable};
use std::str::Chars;

use regex::Captures;

use crate::error::{ErrorType, LexerError, ParserError, ProgramError};

#[derive(Debug, PartialEq, Eq)]
enum TokenType {
    Equals,
    NotEquals,
    LessThan,
    LessThanEquals,
    GreaterThan,
    GreaterThanEquals,
    Bang, // The `!` character
    And,
    Or,
    Xor,
    Dot,
    Minus,
    Plus,
    Star,
    Solidus, // Also named 'Slash'
    OpenParen,
    CloseParen,
    Number,
    String,
    Identifier,
}

#[derive(Debug)]
struct Token<'a> {
    ttype: TokenType,
    sequence: &'a str,
    pos: usize,
}

impl<'a> Token<'a> {
    fn from(lexer: &Lexer<'a>, ttype: TokenType, from: usize, to: usize, pos: usize) -> Token<'a> {
        Token {
            ttype,
            sequence: &lexer.expression[(from - 1)..to],
            pos,
        }
    }

    fn from_char(lexer: &Lexer<'a>, ttype: TokenType, charpos: usize, pos: usize) -> Token<'a> {
        Token::from(lexer, ttype, charpos, charpos, pos)
    }

    fn as_str(&self) -> String {
        match self.ttype {
            TokenType::String => {
                let inner = &self.sequence[1..self.sequence.len() - 1];
                let mut out = String::with_capacity(inner.len());
                let mut chars = inner.chars();
                while let Some(ch) = chars.next() {
                    if ch == '\\' {
                        match chars.next() {
                            Some('\"') => out.push('\"'),
                            Some('\\') => out.push('\\'),

                            Some(other) => {
                                out.push('\\');
                                out.push(other);
                            }
                            None => {
                                out.push('\\');
                            }
                        }
                    } else {
                        out.push(ch);
                    }
                }
                out
            }
            _ => self.sequence.to_string(),
        }
    }

    fn as_span(&self) -> std::ops::Range<usize> {
        self.pos..(self.pos + self.sequence.len())
    }
}

struct Lexer<'a> {
    file: usize,
    expression: &'a str,
    chars: Peekable<Chars<'a>>,
    cursor: usize,
    filepos: usize,
}

impl Lexer<'_> {
    fn new(file: usize, filepos: usize, input: &str) -> Lexer<'_> {
        Lexer {
            file,
            expression: input,
            chars: input.chars().peekable(),
            cursor: 0,
            filepos,
        }
    }

    fn next_char(&mut self) -> char {
        let char = self.chars.next();

        if char.is_none() {
            return '\0';
        }

        self.cursor += 1;

        char.unwrap()
    }

    fn peek(&mut self) -> char {
        *self.chars.peek().unwrap_or(&'\0')
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_ascii_whitespace() {
            self.next_char();
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token<'a>, ProgramError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_whitespace(); // Ignore Whitespace

        let first = self.next_char();
        if first == '\0' {
            return None;
        }

        let pos = self.filepos + self.cursor - 1;

        // Helper that creates a token from the current cursor position.
        let make_char = |lexer, tt| Token::from_char(lexer, tt, lexer.cursor, pos);

        let token = match first {
            '(' => Ok(make_char(self, TokenType::OpenParen)),
            ')' => Ok(make_char(self, TokenType::CloseParen)),
            '^' => Ok(make_char(self, TokenType::Xor)),
            '.' => Ok(make_char(self, TokenType::Dot)),
            '+' => Ok(make_char(self, TokenType::Plus)),
            '-' => Ok(make_char(self, TokenType::Minus)),
            '*' => Ok(make_char(self, TokenType::Star)),
            '/' => Ok(make_char(self, TokenType::Solidus)),

            '<' => {
                if self.peek() == '=' {
                    self.next_char(); // consume '='
                    Ok(Token::from(
                        self,
                        TokenType::LessThanEquals,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Ok(make_char(self, TokenType::LessThan))
                }
            }

            '>' => {
                if self.peek() == '=' {
                    self.next_char();
                    Ok(Token::from(
                        self,
                        TokenType::GreaterThanEquals,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Ok(make_char(self, TokenType::GreaterThan))
                }
            }

            '!' => {
                if self.peek() == '=' {
                    self.next_char();
                    Ok(Token::from(
                        self,
                        TokenType::NotEquals,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Ok(make_char(self, TokenType::Bang))
                }
            }

            '&' => {
                if self.next_char() == '&' {
                    Ok(Token::from(
                        self,
                        TokenType::And,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Err(ProgramError {
                        file: self.file,
                        span: pos..pos,
                        error_type: ErrorType::Lexer(LexerError::InvalidAnd),
                    })
                }
            }

            '|' => {
                if self.next_char() == '|' {
                    Ok(Token::from(
                        self,
                        TokenType::Or,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Err(ProgramError {
                        file: self.file,
                        span: pos..pos,
                        error_type: ErrorType::Lexer(LexerError::InvalidOr),
                    })
                }
            }

            '=' => {
                if self.next_char() == '=' {
                    Ok(Token::from(
                        self,
                        TokenType::Equals,
                        self.cursor - 1,
                        self.cursor,
                        pos,
                    ))
                } else {
                    Err(ProgramError {
                        file: self.file,
                        span: pos..pos,
                        error_type: ErrorType::Lexer(LexerError::InvalidEquals),
                    })
                }
            }

            '"' => {
                let start = self.cursor;

                loop {
                    let ch = self.next_char();
                    match ch {
                        '\\' => {
                            let _ = self.next_char();
                        }
                        '"' => {
                            break;
                        }
                        '\0' => {
                            return Some(Err(ProgramError {
                                file: self.file,
                                span: start..self.cursor,
                                error_type: ErrorType::Lexer(LexerError::UnterminatedString),
                            }));
                        }
                        _ => {}
                    }
                }

                Ok(Token::from(
                    self,
                    TokenType::String,
                    start,
                    self.cursor,
                    pos,
                ))
            }

            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = self.cursor - 1;

                while {
                    let nxt = self.peek();
                    nxt.is_ascii_alphanumeric() || nxt == '_'
                } {
                    self.next_char();
                }

                Ok(Token::from(
                    self,
                    TokenType::Identifier,
                    start + 1,
                    self.cursor,
                    pos,
                ))
            }

            c if c.is_ascii_digit() || (c == '.' && self.peek().is_ascii_digit()) => {
                let start = self.cursor - 1;
                let mut seen_dot = c == '.';

                while {
                    let nxt = self.peek();
                    if nxt.is_ascii_digit() {
                        true
                    } else if nxt == '.' && !seen_dot {
                        // First dot – part of a floating point literal.
                        seen_dot = true;
                        true
                    } else {
                        false
                    }
                } {
                    self.next_char();
                }

                Ok(Token::from(
                    self,
                    TokenType::Number,
                    start + 1,
                    self.cursor,
                    pos,
                ))
            }

            // -----------------------------------------------------------------
            // Anything else is an error (including stray characters that are not
            // whitespace – they have already been filtered out above).
            // -----------------------------------------------------------------
            other => Err(ProgramError {
                file: self.file,
                span: pos..pos,
                error_type: ErrorType::Lexer(LexerError::UnexpectedChar { ch: other }),
            }),
        };

        Some(token)
    }
}

#[derive(Debug, PartialEq)]
pub enum ConstraintOperator {
    Equals {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    GreaterThan {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    GreaterEqualThan {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    LesserThan {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    LesserEqualThan {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    And {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Or {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Xor {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Not(Box<ConstraintExpression>),
    Addition {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Subtraction {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Multiplication {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Division {
        left: Box<ConstraintExpression>,
        right: Box<ConstraintExpression>,
    },
    Negation {
        expr: Box<ConstraintExpression>,
    },
    MemberAccess {
        object: Box<ConstraintExpression>,
        field: String,
    },
}

#[derive(Debug, PartialEq)]
pub enum ConstraintExpression {
    Variable(String),
    StringLiteral(String),
    IntegerLiteral(i64),
    FloatLiteral(f64),
    Operator(Box<ConstraintOperator>),
}

/// Returns a numeric precedence
///
/// larger = tighter binding.
fn precedence(tt: &TokenType) -> Option<u8> {
    match tt {
        TokenType::Or => Some(1),
        TokenType::And => Some(2),
        TokenType::Xor => Some(3),
        TokenType::Equals
        | TokenType::NotEquals
        | TokenType::LessThan
        | TokenType::LessThanEquals
        | TokenType::GreaterThan
        | TokenType::GreaterThanEquals => Some(4),
        TokenType::Plus | TokenType::Minus => Some(5),
        TokenType::Star | TokenType::Solidus => Some(6),
        _ => None,
    }
}

pub fn parse_expression(
    file: usize,
    filepos: usize,
    input: &str,
) -> Result<ConstraintExpression, ProgramError> {
    let mut lexer = Lexer::new(file, filepos, input).peekable();
    let expr = parse_expr(file, &mut lexer, 0)?;
    // Ensure we consumed the whole input (except trailing whitespace)
    match lexer.peek() {
        Some(Ok(tok)) if tok.ttype == TokenType::CloseParen => Err(ProgramError {
            file,
            span: tok.as_span(),
            error_type: ErrorType::Parser(ParserError::MismatchedParen),
        }),
        Some(Ok(tok)) => Err(ProgramError {
            file,
            span: tok.as_span(),
            error_type: ErrorType::Parser(ParserError::UnexpectedToken {
                token: tok.sequence.to_string(),
            }),
        }),
        Some(Err(x)) => Err(x.clone()),
        None => Ok(expr),
    }
}

fn parse_expr<'a>(
    file: usize,
    lexer: &mut Peekable<Lexer<'a>>,
    min_prec: u8,
) -> Result<ConstraintExpression, ProgramError> {
    let mut left = if lexer
        .next_if(|i| i.is_ok() && i.as_ref().unwrap().ttype == TokenType::Minus)
        .is_some()
    {
        let primary = parse_primary(file, lexer)?;
        match primary {
            ConstraintExpression::IntegerLiteral(i) => ConstraintExpression::IntegerLiteral(-i),
            ConstraintExpression::FloatLiteral(f) => ConstraintExpression::FloatLiteral(-f),
            _ => ConstraintExpression::Operator(Box::new(ConstraintOperator::Negation {
                expr: Box::new(primary),
            })),
        }
    } else {
        parse_primary(file, lexer)?
    };

    loop {
        let op_tok = match lexer.peek() {
            Some(Ok(tok)) => tok,
            Some(Err(x)) => {
                return Err(x.clone());
            }
            None => break, // EOF
        };

        let op_prec = match precedence(&op_tok.ttype) {
            Some(p) => p,
            None => break, // not a binary operator
        };

        if op_prec < min_prec {
            break;
        }

        let op = lexer.next().unwrap().unwrap();

        let right = parse_expr(file, lexer, op_prec + 1)?;

        left = ConstraintExpression::Operator(Box::new(match op.ttype {
            TokenType::Equals => ConstraintOperator::Equals {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::NotEquals => ConstraintOperator::Not(Box::new(
                ConstraintExpression::Operator(Box::new(ConstraintOperator::Equals {
                    left: Box::new(left),
                    right: Box::new(right),
                })),
            )),
            TokenType::LessThan => ConstraintOperator::LesserThan {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::LessThanEquals => ConstraintOperator::LesserEqualThan {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::GreaterThan => ConstraintOperator::GreaterThan {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::GreaterThanEquals => ConstraintOperator::GreaterEqualThan {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::And => ConstraintOperator::And {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Or => ConstraintOperator::Or {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Xor => ConstraintOperator::Xor {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Plus => ConstraintOperator::Addition {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Minus => ConstraintOperator::Subtraction {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Star => ConstraintOperator::Multiplication {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Solidus => ConstraintOperator::Division {
                left: Box::new(left),
                right: Box::new(right),
            },
            TokenType::Bang
            | TokenType::Dot
            | TokenType::Identifier
            | TokenType::String
            | TokenType::Number
            | TokenType::OpenParen
            | TokenType::CloseParen => unreachable!(),
        }));
    }

    Ok(left)
}

/// Parse a primary expression: literals, identifiers, or a parenthesised sub‑expr.
fn parse_primary<'a>(
    file: usize,
    lexer: &mut Peekable<Lexer<'a>>,
) -> Result<ConstraintExpression, ProgramError> {
    let token_res = lexer.next().ok_or(ProgramError {
        file,
        // TODO: Do not use usize::Max
        span: usize::MAX..usize::MAX,
        error_type: ErrorType::Parser(ParserError::UnexpectedEof),
    })??;

    match &token_res.ttype {
        TokenType::Number => {
            // Try integer first, then float.
            if token_res.sequence.contains('.') {
                token_res
                    .sequence
                    .parse::<f64>()
                    .map(ConstraintExpression::FloatLiteral)
                    .map_err(|_| ProgramError {
                        file,
                        span: token_res.as_span(),
                        error_type: ErrorType::Parser(ParserError::InvalidNumber {
                            text: token_res.sequence.to_string(),
                        }),
                    })
            } else {
                token_res
                    .sequence
                    .parse::<i64>()
                    .map(ConstraintExpression::IntegerLiteral)
                    .map_err(|_| ProgramError {
                        file,
                        span: token_res.as_span(),
                        error_type: ErrorType::Parser(ParserError::InvalidNumber {
                            text: token_res.sequence.to_string(),
                        }),
                    })
            }
        }

        TokenType::String => Ok(ConstraintExpression::StringLiteral(token_res.as_str())),

        TokenType::Identifier => parse_identifier_chain(file, lexer, token_res),

        TokenType::OpenParen => {
            let expr = parse_expr(file, lexer, 0)?;

            // Matching ")"
            match lexer.next() {
                Some(Ok(tok)) if tok.ttype == TokenType::CloseParen => Ok(expr),
                Some(Ok(tok)) => Err(ProgramError {
                    file,
                    span: tok.as_span(),
                    error_type: ErrorType::Parser(ParserError::MismatchedParen),
                }),
                Some(Err(x)) => Err(x),
                None => Err(ProgramError {
                    file,
                    // TODO: Do not use usize::Max
                    span: usize::MAX..usize::MAX,
                    error_type: ErrorType::Parser(ParserError::UnexpectedEof),
                }),
            }
        }

        other => Err(ProgramError {
            file,
            span: token_res.as_span(),
            error_type: ErrorType::Parser(ParserError::UnexpectedToken {
                token: format!("{:?}", other),
            }),
        }),
    }
}

fn parse_identifier_chain<'a>(
    file: usize,
    lexer: &mut Peekable<Lexer<'a>>,
    first: Token<'a>,
) -> Result<ConstraintExpression, ProgramError> {
    let mut expr = ConstraintExpression::Variable(first.sequence.to_string());

    loop {
        match lexer.peek() {
            Some(Ok(tok)) if tok.ttype == TokenType::Dot => {
                lexer.next();

                let next_tok = lexer.next().ok_or(ProgramError {
                    file,
                    // TODO: Do not use usize::Max
                    span: usize::MAX..usize::MAX,
                    error_type: ErrorType::Parser(ParserError::UnexpectedEof),
                })??;

                if next_tok.ttype != TokenType::Identifier {
                    return Err(ProgramError {
                        file,
                        span: next_tok.as_span(),
                        error_type: ErrorType::Parser(ParserError::UnexpectedToken {
                            token: next_tok.sequence.to_string(),
                        }),
                    });
                }

                expr = ConstraintExpression::Operator(Box::new(ConstraintOperator::MemberAccess {
                    object: Box::new(expr),
                    field: next_tok.sequence.to_string(),
                }));
            }
            _ => break, // no more dots
        }
    }

    Ok(expr)
}

#[derive(Debug, Clone)]
enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

impl Value {
    fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::Str(s) => !s.is_empty(),
        }
    }

    fn as_f64_opt(&self) -> Option<f64> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(i) => Some(*i as f64),
            Value::Str(s) => s.parse::<f64>().ok(),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        }
    }

    fn as_i64_opt(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Float(f) => Some(*f as i64),
            Value::Str(s) => s.parse::<i64>().ok(),
            Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        }
    }

    fn as_string(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => {
                // keep representation simple
                f.to_string()
            }
            Value::Bool(b) => b.to_string(),
        }
    }
}

fn eval_expr(expr: &ConstraintExpression, captures: &Captures<'_>) -> Value {
    match expr {
        ConstraintExpression::Variable(name) => {
            // look up capture by name; if none, empty string
            let s = captures
                .name(name.as_str())
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| "".to_string());
            Value::Str(s)
        }

        ConstraintExpression::StringLiteral(s) => Value::Str(s.clone()),
        ConstraintExpression::IntegerLiteral(i) => Value::Int(*i),
        ConstraintExpression::FloatLiteral(f) => Value::Float(*f),
        ConstraintExpression::Operator(op_box) => {
            match &**op_box {
                ConstraintOperator::MemberAccess { object, field } => {
                    let base = eval_expr(object, captures);

                    match field.as_str() {
                        "len" => Value::Int(base.as_string().chars().count() as i64),
                        "int" => base
                            .as_i64_opt()
                            .map(Value::Int)
                            .unwrap_or_else(|| Value::Int(0)),
                        "float" => base
                            .as_f64_opt()
                            .map(Value::Float)
                            .unwrap_or_else(|| Value::Float(0.0)),

                        "text" => Value::Str(base.as_string()),
                        _ => Value::Str("".to_string()),
                    }
                }
                ConstraintOperator::Not(inner) => {
                    let v = eval_expr(inner, captures);
                    Value::Bool(!v.as_bool())
                }
                ConstraintOperator::Equals { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Bool(ln == rn)
                    } else {
                        Value::Bool(l.as_string() == r.as_string())
                    }
                }
                ConstraintOperator::And { left, right } => {
                    let l = eval_expr(left, captures);

                    if !l.as_bool() {
                        // short circuit false
                        Value::Bool(false)
                    } else {
                        let r = eval_expr(right, captures);
                        Value::Bool(r.as_bool())
                    }
                }
                ConstraintOperator::Or { left, right } => {
                    let l = eval_expr(left, captures);

                    if l.as_bool() {
                        Value::Bool(true)
                    } else {
                        let r = eval_expr(right, captures);
                        Value::Bool(r.as_bool())
                    }
                }
                ConstraintOperator::Xor { left, right } => {
                    let l = eval_expr(left, captures).as_bool();
                    let r = eval_expr(right, captures).as_bool();

                    Value::Bool(l ^ r)
                }
                ConstraintOperator::GreaterThan { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    // numeric preferred
                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Bool(ln > rn)
                    } else {
                        Value::Bool(l.as_string() > r.as_string())
                    }
                }
                ConstraintOperator::GreaterEqualThan { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Bool(ln >= rn)
                    } else {
                        Value::Bool(l.as_string() >= r.as_string())
                    }
                }
                ConstraintOperator::LesserThan { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Bool(ln < rn)
                    } else {
                        Value::Bool(l.as_string() < r.as_string())
                    }
                }
                ConstraintOperator::LesserEqualThan { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Bool(ln <= rn)
                    } else {
                        Value::Bool(l.as_string() <= r.as_string())
                    }
                }
                ConstraintOperator::Addition { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (&Value::Int(l), &Value::Int(r)) = (&l, &r) {
                        return Value::Int(l + r);
                    }

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Float(ln + rn)
                    } else {
                        Value::Float(f64::NAN) // TODO: This should not by quiet.
                    }
                }
                ConstraintOperator::Subtraction { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (&Value::Int(l), &Value::Int(r)) = (&l, &r) {
                        return Value::Int(l - r);
                    }

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Float(ln - rn)
                    } else {
                        Value::Float(f64::NAN) // TODO: This should not by quiet.
                    }
                }
                ConstraintOperator::Multiplication { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (&Value::Int(l), &Value::Int(r)) = (&l, &r) {
                        return Value::Int(l * r);
                    }

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt()) {
                        Value::Float(ln * rn)
                    } else {
                        Value::Float(f64::NAN) // TODO: This should not by quiet.
                    }
                }
                ConstraintOperator::Division { left, right } => {
                    let l = eval_expr(left, captures);
                    let r = eval_expr(right, captures);

                    if let (Some(ln), Some(rn)) = (l.as_f64_opt(), r.as_f64_opt())
                        && rn != 0.0
                    {
                        Value::Float(ln / rn)
                    } else {
                        Value::Float(f64::NAN) // TODO: This should not by quiet.
                    }
                }
                ConstraintOperator::Negation { expr } => {
                    let v = eval_expr(expr, captures);

                    if let Value::Int(v) = v {
                        return Value::Int(-v);
                    }

                    if let Some(v) = v.as_f64_opt() {
                        Value::Float(-v)
                    } else {
                        Value::Float(f64::NAN) // TODO: This should not by quiet.
                    }
                }
            }
        }
    }
}

/// Checks the constraint (interprets the expression as boolean)
pub fn check_constraint(constraint: &ConstraintExpression, captures: &Captures<'_>) -> bool {
    let v = eval_expr(constraint, captures);
    v.as_bool()
}

#[test]
fn test_eval_basic() {
    let re = regex::Regex::new(r"(?P<name>alice)(?P<age>\d+)").unwrap();
    let caps = re.captures("alice42").unwrap();

    // name == "alice"
    let expr = parse_expression(1, 0, r#"name == "alice""#).unwrap();
    assert!(check_constraint(&expr, &caps));

    // age > 40  (age is captured as string -> .int member)
    let expr2 = parse_expression(1, 0, r#"age.int > 40"#).unwrap();
    assert!(check_constraint(&expr2, &caps));

    // name.len == 5
    let expr3 = parse_expression(1, 0, r#"name.len == 5"#).unwrap();
    assert!(check_constraint(&expr3, &caps));

    // logical combine
    let expr4 = parse_expression(1, 0, r#"name == "alice" && age.int >= 42"#).unwrap();
    assert!(check_constraint(&expr4, &caps));

    let expr5 = parse_expression(1, 0, r#"age * 2 + -4 == 40 + 40"#).unwrap();
    assert!(check_constraint(&expr5, &caps));
}
