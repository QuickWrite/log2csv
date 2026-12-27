# Constraints

Constraints filter output rows. Each `constraint` line in the definition file is
one expression, and every expression must evaluate to true for a row to be
written.

```yaml
regex: (?<name>\w+)\s+(?<age>\d+)
order: name age
constraint: age.int > 30
constraint: name != "Alice"
```

## Variables and Literals

- Capture group names reference the text captured from the current line.
- String literals use double quotes: `"Berlin"`, with `\"` and `\\` escapes.
- Number literals support integers and floats: `30`, `3.14`.

## Member Access

Capture values are strings. Accessor fields return some data about these fields:

| Accessor | Result                                           |
| -------- | ------------------------------------------------ |
| `.int`   | Integer value; `0` if conversion fails.          |
| `.float` | Floating-point value; `0.0` if conversion fails. |
| `.len`   | Number of characters.                            |
| `.text`  | Original string value.                           |

## Arithmetic Expressions

Constraints support arithmetic expressions using `+`, `-`, `*`, and `/`.
Arithmetic expressions can be used wherever a value is expected, for example as
an operand of a comparison:

```yaml
constraint: age.int + 10 >= 40
constraint: age.int * 2 - 10 > 50
constraint: (width.int * height.int) / 2 >= 100
constraint: temperature.float > -5.0
```

- `+`, `-`, `*`, and `/` perform addition, subtraction, multiplication, and
  division.
- Unary `-` negates a value, as in `-5`, `-temperature.float`, or
  `-(age.int + 1)`. Unary `+` however is not supported.
- Arithmetic on non-numeric operands, or division by zero, produces `NaN`.
- Parentheses can be used to group arithmetic expressions and override the
  default precedence.

## Operators

From lowest to highest precedence:

| Operator                         | Description                 |
| -------------------------------- | --------------------------- |
| `\|\|`                           | Logical OR                  |
| `&&`                             | Logical AND                 |
| `^`                              | Logical XOR                 |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Comparisons                 |
| `+`, `-`                         | Addition and subtraction    |
| `*`, `/`                         | Multiplication and division |
| unary `-`                        | Numeric negation            |
| `(...)`                          | Grouping                    |

Comparisons use numeric comparison when both sides can be parsed as numbers
(including numeric capture strings), otherwise string comparison.

## Examples

```yaml
constraint: age.int > 30
constraint: city == "Berlin"
constraint: name.len >= 3 && name.len <= 10
constraint: (city == "Berlin" || city == "Paris") && age.int < 60
constraint: age.int >= 18 && age.int - 5 != 30
constraint: price.float * quantity.int < 100.0
constraint: temperature.float - 273.15 >= 0.0
```
