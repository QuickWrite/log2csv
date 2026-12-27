# Errors

Errors are reported on stderr with a code, message, source location, and a short
note. The program exits with status `1`.

## Error Number Structure

Codes have the format `E###`:

| Range  | Category       | Source                                       |
| ------ | -------------- | -------------------------------------------- |
| `E1xx` | Lexer errors   | Invalid tokens in a constraint expression    |
| `E2xx` | Parser errors  | Invalid structure in a constraint expression |
| `E3xx` | Generic errors | Invalid `.l2c` definition                    |

The first digit is the category. The last two digits are sequential within that
category and carry no further meaning.

## Error List

| Code   | Name                    | Cause                                                                                                                                       | Fix                                                                                      |
| ------ | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `E101` | Unterminated string     | A string literal in a constraint has no closing `"`.                                                                                        | Close the string. Escape inner quotes as `\"`.                                           |
| `E102` | Unexpected Character    | A character is not valid in a constraint expression (e.g. `?` or `@`).                                                                      | Remove it or rewrite the expression using supported syntax.                              |
| `E103` | Invalid AND             | A single `&` was used.                                                                                                                      | Use `&&`.                                                                                |
| `E104` | Invalid OR              | A single `\|` was used.                                                                                                                     | Use `\|\|`.                                                                              |
| `E105` | Invalid Equals          | A single `=` was used.                                                                                                                      | Use `==`.                                                                                |
| `E201` | Unexpected End of Input | The constraint ends early, e.g. empty constraint, trailing operator (`age >`, `age +`), unclosed parenthesis (`(age > 1`), or trailing dot (`age.`). | Complete the expression.                                                                 |
| `E202` | Unexpected Token        | A token is misplaced or unsupported, e.g. missing operator (`age > 1 2`), stray token, non-identifier after `.` (`age.5`), unary `!`, or unary `+`. | Check operator order and syntax.                                                         |
| `E203` | Mismatched Parentheses  | A closing `)` has no matching `(`.                                                                                                          | Remove the extra `)` or add the matching `(`. Note: a missing `)` is reported as `E201`. |
| `E204` | Invalid Number          | A numeric literal cannot be parsed, e.g. an integer larger than `i64`.                                                                      | Use a smaller number or a float.                                                         |
| `E301` | Unknown Key             | A definition line uses a key other than `regex`, `order`, or `constraint`.                                                                  | Fix the key name or remove the line. Keys are case-insensitive.                          |
| `E302` | Invalid Syntax          | A non-empty, non-comment line has no `:`, or `regex` contains an invalid regular expression.                                                | Use `key: value` or fix the regular expression.                                          |

## Examples

```yaml
# E103: use &&
constraint: age.int > 30 & age.int < 60

# E202: unary ! is not supported; compare explicitly
constraint: !city == "Berlin"
constraint: city != "Berlin"

# E301: unknown key
sort: age
```
