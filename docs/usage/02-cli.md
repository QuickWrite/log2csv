# Command Line Interface

```console
log2csv <definition.l2c> [--input <file>] [--output <file>] [--separator <string>]
```

## Arguments

| Argument           | Description                                   |
| ------------------ | --------------------------------------------- |
| `<definition.l2c>` | Path to the `.l2c` definition file. Required. |

## Options

| Option                  | Description                                     |
| ----------------------- | ----------------------------------------------- |
| `-i`, `--input <file>`  | Read log lines from a file instead of `stdin`.  |
| `-o`, `--output <file>` | Write CSV output to a file instead of `stdout`. |
| `--separator <string>`  | Field separator. Defaults to `,`.               |

## Examples

```console
# Read from stdin, write to stdout
$ log2csv parsedef.l2c < measurements.txt > result.csv

# Read from and write to files
$ log2csv parsedef.l2c --input measurements.txt --output result.csv

# Use a different separator
$ log2csv parsedef.l2c --input measurements.txt --separator ";"
```

If the definition file is invalid or cannot be opened, `log2csv` prints an error
to stderr and exits with a non-zero status.

The definition file documentation can be found under
[Definitions](03-definitions.md).
