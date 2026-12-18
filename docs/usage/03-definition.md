# Definition Files

A definition file (`.l2c`) describes how each input line is parsed and which
captured values become CSV columns.

## Syntax

A definition file is parsed in terms of lines. Every line is viewed separately.
If the line begins with a `#` or is empty, it is ignored and will be skipped.

Every other line is viewed as a key-value pair of the form `key: value` where
the first `:` indicates the split between the key and value.

For example: 
```
key: value
+++  ^^^^^

my awesome key: my awesome value
++++++++++++++  ^^^^^^^^^^^^^^^^

key is here : value with a : colon
+++++++++++   ^^^^^^^^^^^^^^^^^^^^

key: value # that looks like a comment
+++  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
_(The keys are marked with `+` and the values with `^`)_

If a line does not contain a colon, it is considered as invalid syntax and will
produce an error. The same will be true if the key is not recognized. To find
the possible values for the keys, they can be found in the section
[Keys](#keys).

## Keys

| Key          | Required | Description                                                                                                     |
| ------------ | -------- | --------------------------------------------------------------------------------------------------------------- |
| `regex`      | Yes      | Regular expression applied to each line. Uses named capture groups in Rust `regex` syntax, e.g. `(?<name>...)`. |
| `order`      | Yes      | Space-separated list of capture group names. Defines the CSV columns and their order.                           |
| `constraint` | No       | Filter expression. May be repeated; all constraints must be true. See [Constraints](04-constraints.md).         |

### `regex`

Each line that matches the regular expression is processed. Lines that do not
match are skipped.

Named captures are written as `(?<name>pattern)`. These capture groups can later
on be used in the order to define which data should be put into the CSV.

### `order`

The names must match capture groups defined in `regex`. Each name may appear
multiple times. Captures not listed in `order` are ignored.

```yaml
regex: (?<key>\w+):(?<value>\w+)
order: key value
```

### `constraint`

Constraints are evaluated after the `regex` matches. A row is written only if
every constraint evaluates to `true`.

```yaml
regex: (?<name>\w+)\s+(?<age>\d+)
order: name age
constraint: age.int >= 18
```

More information about the constraints can be found in the article
[Constraints](04-constraints.md).

## Minimal Example

Input (`people.log`):

```log
Alice 34 Berlin
Bob 22 Paris
```

Definition (`people.l2c`):

```yaml
regex: (?<name>\w+)\s+(?<age>\d+)\s+(?<city>\w+)
order: name age city
```

Output:

```csv
name,age,city
Alice,34,Berlin
Bob,22,Paris
```
