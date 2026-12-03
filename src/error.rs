use std::borrow::Cow;

use codespan_reporting::diagnostic::{Diagnostic, Label};

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LexerError {
    UnterminatedString,
    UnexpectedChar { ch: char },
    InvalidAnd,
    InvalidOr,
    InvalidEquals,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ParserError {
    UnexpectedEof,
    UnexpectedToken { token: String },
    MismatchedParen,
    InvalidNumber { text: String },
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ErrorType {
    UnknownKey,
    InvalidSyntax,
    Lexer(LexerError),
    Parser(ParserError),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ProgramError {
    pub file: usize,
    pub span: std::ops::Range<usize>,
    pub error_type: ErrorType,
}

impl ProgramError {
    pub fn to_diagnostic(&self) -> Diagnostic<usize> {
        let message: (Cow<'static, str>, Cow<'static, str>) = match &self.error_type {
            ErrorType::UnknownKey => (
                "Unknown Key".into(),
                "Could not interpret this key".into(),
            ),
            ErrorType::InvalidSyntax => (
                "Invalid Syntax".into(),
                "Could not interpret what this syntax should represent".into(),
            ),
            ErrorType::Lexer(le) => match le {
                LexerError::UnterminatedString => (
                    "Unterminated string.".into(),
                    "Consider terminating it with a \" character".into(),
                ),
                LexerError::UnexpectedChar { ch } => (
                    "Unexpected Character".into(),
                    format!(
                        "Could not interpret character '{}'. Did you mean something else?",
                        ch
                    ).into(),
                ),
                LexerError::InvalidAnd => (
                    "Invalid AND.".into(),
                    "Consider adding a second '&' character. E.g. '&&'".into(),
                ),
                LexerError::InvalidOr => (
                    "Invalid OR.".into(),
                    "Consider adding a second '|' character. E.g: '||'".into(),
                ),
                LexerError::InvalidEquals => (
                    "Invalid Equals.".into(),
                    "Consider adding a second '=' character. E.g: '=='".into(),
                ),
            },
            ErrorType::Parser(pe) => match pe {
                ParserError::UnexpectedEof => (
                    "Unexpected End of Input".into(),
                    "The expression ended unexpectedly. Check whether you are missing an operand, closing parenthesis, or other required syntax.".into(),
                ),
                ParserError::UnexpectedToken { token } => (
                    "Unexpected Token".into(),
                    format!(
                        "Encountered unexpected token '{}'. Check whether it belongs at this position.",
                        token
                    ).into(),
                ),
                ParserError::MismatchedParen => (
                    "Mismatched Parentheses".into(),
                    "The opening and closing parentheses do not match. Check that every '(' has a corresponding ')'.".into(),
                ),
                ParserError::InvalidNumber { text } => (
                    "Invalid Number".into(),
                    format!(
                        "Could not interpret '{}' as a valid number. Check its format.",
                        text
                    ).into(),
                ),
            },
        };

        Diagnostic::error()
            .with_message(message.0)
            .with_labels(vec![Label::primary(self.file, self.span.clone())])
            .with_note(message.1)
    }
}
