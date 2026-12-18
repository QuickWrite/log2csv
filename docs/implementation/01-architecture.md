# Architecture

The program is split into three source files:

| File                | Responsibility                                           |
| ------------------- | -------------------------------------------------------- |
| `src/main.rs`       | CLI parsing, `.l2c` parsing, log processing, CSV output. |
| `src/expression.rs` | Lexer, parser, and evaluator for constraint expressions. |
| `src/error.rs`      | Error types and diagnostic rendering with error codes.   |

## Processing Flow

1. Parse CLI arguments with `xflags`.
2. Read the `.l2c` file and parse it line by line into an `L2C` struct (`regex`,
   `order`, `constraints`). Errors are collected and reported with source spans.
3. Open the input (`stdin` or `--input`) and output (`stdout` or `--output`).
4. Write the header from `order`.
5. For each input line:
   - Skip lines that do not match `regex`.
   - Evaluate every constraint against the line's captures; skip the line if any
     is false.
   - Write the captures listed in `order` as a CSV row.
6. CSV fields containing the separator or `"` are quoted, with `"` escaped as
   `""` (RFC 4180).

## Constraint Expressions

`expression.rs` implements a small expression language:

- `Lexer` converts the expression string into tokens.
- `parse_expression` builds a `ConstraintExpression` tree using precedence
  climbing.
- `eval_expr` evaluates the tree against a regex `Captures`; `check_constraint`
  interprets the result as a boolean.
