use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Write};
use std::path::PathBuf;
use std::process;

use codespan_reporting::diagnostic::Diagnostic;
use codespan_reporting::files::SimpleFiles;
use codespan_reporting::term;
use codespan_reporting::term::termcolor::{ColorChoice, StandardStream};
use regex::Regex;

use crate::WriteError::{IncompleteWrite, IoError, TooManyRetries};
use crate::error::{ErrorType, ProgramError};
use crate::expression::{ConstraintExpression, check_constraint, parse_expression};

mod error;
mod expression;

const WRITE_RETRY_CAP: usize = 10;

#[derive(Debug)]
struct L2C {
    regex: Regex,
    order: Vec<String>,
    constraints: Vec<ConstraintExpression>,
}

fn get_kv_pair(base: &str) -> Option<(&str, &str)> {
    if let Some(mid) = base.find(':') {
        let (left, right) = base.split_at(mid);

        return Some((left.trim_end(), right.trim_start_matches(':')));
    }

    None
}

fn get_list(value: &str) -> Vec<String> {
    let mut result = Vec::new();

    for v in value.split_whitespace() {
        result.push(v.to_string());
    }

    result
}

fn for_each_line<F>(source: &str, mut f: F)
where
    F: FnMut(&str, usize),
{
    let bytes = source.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let line_start = i;

        // Scan until newline or EOF
        while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
            i += 1;
        }

        let line_end = i;
        let line = &source[line_start..line_end];

        f(line, line_start);

        // Handle newline
        if i < bytes.len() {
            if bytes[i] == b'\r' {
                i += 1;
                if i < bytes.len() && bytes[i] == b'\n' {
                    i += 1; // Windows CRLF
                }
            } else {
                i += 1; // Unix LF
            }
        }
    }
}

fn l2c_parse(source: &str, file_id: usize) -> Option<Result<L2C, Vec<Diagnostic<usize>>>> {
    let mut regex: Option<Regex> = None;
    let mut order: Option<Vec<String>> = None;
    let mut constraints = Vec::new();
    let mut diagnostics = Vec::new();

    for_each_line(source, |line, line_start| {
        let original_line = line;

        let trimmed_line = original_line.trim_start();
        let trim_offset = original_line.len() - trimmed_line.len();

        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            return;
        }

        if let Some((key, value)) = get_kv_pair(trimmed_line) {
            match key.to_lowercase().as_str() {
                "regex" => {
                    if let Ok(r) = Regex::new(value.trim()) {
                        regex = Some(r);
                    } else {
                        let start = line_start + trim_offset;
                        let end = start + key.len();

                        diagnostics.push(
                            ProgramError {
                                file: file_id,
                                span: start..end,
                                error_type: ErrorType::InvalidSyntax,
                            }
                            .to_diagnostic(),
                        );
                    }
                }

                "order" => {
                    order = Some(get_list(value.trim()));
                }

                "constraint" => {
                    match parse_expression(file_id, line_start + trim_offset + key.len() + 1, value)
                    {
                        Ok(expr) => constraints.push(expr),
                        Err(x) => {
                            diagnostics.push(x.to_diagnostic());
                        }
                    }
                }

                _ => {
                    let key_start_in_trimmed = trimmed_line.find(key).unwrap_or(0);
                    let start = line_start + trim_offset + key_start_in_trimmed;
                    let end = start + key.len();

                    diagnostics.push(
                        ProgramError {
                            file: file_id,
                            span: start..end,
                            error_type: ErrorType::UnknownKey,
                        }
                        .to_diagnostic(),
                    );
                }
            }
        } else {
            diagnostics.push(
                ProgramError {
                    file: file_id,
                    span: line_start..(line_start + original_line.len()),
                    error_type: ErrorType::InvalidSyntax,
                }
                .to_diagnostic(),
            );
        }
    });

    if !diagnostics.is_empty() {
        return Some(Err(diagnostics));
    }

    if regex.is_none() || order.is_none() {
        return None;
    }

    Some(Ok(L2C {
        regex: regex.unwrap(),
        order: order.unwrap_or_default(),
        constraints,
    }))
}

#[derive(Debug)]
enum WriteError {
    IoError(io::Error),
    IncompleteWrite { tried: usize, written: usize },
    TooManyRetries,
}

impl Error for WriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            IoError(err) => Some(err),
            _ => None,
        }
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IoError(err) => err.fmt(f),
            IncompleteWrite { tried, written } => write!(
                f,
                "Tried writing {tried} bytes, but only wrote {written} bytes."
            ),
            TooManyRetries => f.write_str("Tried to write ten times unsuccessfully. Giving up."),
        }
    }
}

fn build_string(builder: &mut Vec<u8>, capture: &str) {
    builder.extend_from_slice(b"\""); // Starting "

    for (i, s) in capture.split('"').enumerate() {
        if i > 0 {
            //    Based on the RFC 4180 specification
            //
            //    7.  If double-quotes are used to enclose fields, then a double-quote
            //        appearing inside a field must be escaped by preceding it with
            //        another double quote.  For example:
            //
            //        "aaa","b""bb","ccc"
            builder.extend_from_slice(b"\"\"");
        }

        builder.extend_from_slice(s.as_bytes());
    }

    builder.extend_from_slice(b"\""); // Ending "
}

/// Takes in the writer and a buffer that was created and writes the data into
/// the writer. It checks for errors that may happen whilst writing and if the
/// action was interrupted tries again.
///
/// The amount of retires are capped to prevent an infinity loop by the global
/// const `WRITE_RETRY_CAP`.
fn buf_write<W: Write>(writer: &mut W, buffer: &[u8]) -> Result<(), WriteError> {
    let len = buffer.len();

    for _ in 0..WRITE_RETRY_CAP {
        let written = writer.write(buffer);

        // This is not nice code.
        // However it gets the job done...
        return match written {
            Ok(size) => {
                if size == len {
                    Ok(())
                } else {
                    Err(WriteError::IncompleteWrite {
                        tried: len,
                        written: size,
                    })
                }
            }
            Err(err) => {
                if err.kind() == ErrorKind::Interrupted {
                    continue;
                } else {
                    Err(WriteError::IoError(err))
                }
            }
        };
    }

    Err(WriteError::TooManyRetries)
}

fn log_execute<R: BufRead, W: Write>(
    input: R,
    writer: &mut W,
    l2c: &L2C,
    sep: String,
) -> Result<(), WriteError> {
    let mut builder = Vec::new();
    for (i, element) in l2c.order.iter().enumerate() {
        if i != 0 {
            builder.extend_from_slice(sep.as_bytes());
        }

        builder.extend_from_slice(element.as_bytes());
    }
    builder.extend_from_slice(b"\n");

    buf_write(writer, &builder)?;
    builder.clear(); // Remove everything from the builder

    'outer: for line in input.lines().map_while(Result::ok) {
        let captures = l2c.regex.captures(&line);
        if captures.is_none() {
            continue;
        }
        let captures = captures.unwrap();

        for constraint in l2c.constraints.iter() {
            if !check_constraint(&constraint, &captures) {
                continue 'outer;
            }
        }

        for (i, element) in l2c.order.iter().enumerate() {
            if i != 0 {
                builder.extend_from_slice(sep.as_bytes());
            }

            let capture = captures.name(&element).unwrap().as_str();

            if !capture.contains(&sep) && !capture.contains('"') {
                builder.extend_from_slice(capture.as_bytes());
            } else {
                build_string(&mut builder, capture);
            }
        }
        builder.extend_from_slice(b"\n");

        buf_write(writer, &builder)?;

        builder.clear(); // Remove everything from the builder
    }

    // Ensure that the writer has actually written all the content
    writer.flush().map_err(|e| WriteError::IoError(e))?;

    Ok(())
}

pub fn main() -> Result<(), Box<dyn Error>> {
    let flags = xflags::parse_or_exit! {
        /// The path of the l2c file
        required l2c_path: PathBuf

        // - Flags -
        /// The path of the log file
        optional -i, --input input_path: PathBuf

        /// The output file path (defaults to 'output.csv')
        optional -o, --output output_path: PathBuf

        /// The separator sequence (defaults to ',')
        optional --separator separator: String
    };

    let l2c_path = flags.l2c_path.as_path();
    let l2c_file = fs::read_to_string(l2c_path)
        .map_err(|_| format!("Could not open file {}", l2c_path.display()))?;

    let mut files = SimpleFiles::new();
    let file_id = files.add(l2c_path.file_name().unwrap().to_str().unwrap(), &l2c_file);

    let l2c = match l2c_parse(&l2c_file, file_id) {
        Some(v) => v,
        None => {
            return Err(format!(
                "{} has to contain at least an entry for regex and order.",
                l2c_path.file_name().unwrap().to_str().unwrap()
            )
            .into());
        }
    };

    let l2c = match l2c {
        Ok(l2c) => l2c,
        Err(diagnostics) => {
            let writer = StandardStream::stderr(ColorChoice::Always);
            let config = codespan_reporting::term::Config::default();

            for diagnostic in diagnostics {
                term::emit_to_io_write(&mut writer.lock(), &config, &files, &diagnostic).unwrap();
            }

            process::exit(1);
        }
    };

    let reader: Box<dyn BufRead> = if let Some(input) = flags.input {
        Box::new(BufReader::new(File::open(&input).map_err(|_| {
            format!("Could not read file {}", input.display())
        })?))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    let writer: Box<dyn Write> = if let Some(output) = flags.output {
        Box::new(
            File::create(&output)
                .map_err(|_| format!("Could not create file {}", output.display()))?,
        )
    } else {
        Box::new(io::stdout())
    };

    let mut writer = BufWriter::new(writer);

    log_execute(
        reader,
        &mut writer,
        &l2c,
        flags.separator.unwrap_or(",".to_string()),
    )?;

    Ok(())
}
