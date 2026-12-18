# Introduction
`log2csv` is a lightweight, configurable tool that transforms plain‑text log files into structured CSV tables.
But this can also be used for anything that is separated by lines and has some sort of structure in each line.

## Structure of the program
`log2csv` parses an `.l2c` file and executes it either against a provided `--input` or the `stdin`:
```console
$ log2csv <definition.l2c> --input <input.log>
... Output/CSV ...
```

## Structure of the definition
The definition on how to actually parse the logfile has the file extension of `.l2c` (which is variable).

Each `.l2c` file is separated into key-value pairs. These pairs are separated by the first `:` that can be found:
```yaml
key: value

this can be anything: value also here
```
The key is case insensitive. This means that `regex` and `RegEx` are the same key for `log2csv`:
```yaml
Same key: Here
sAmE KeY: Also here
```

Lines starting with `#` are comments:
```yaml
# This is a comment
my key: my value

# Also a
# key : value pair
```

----

To actually create a valid `.l2c` file there have to be two different keys present:
| Key     | Value                                                            |
|---------|------------------------------------------------------------------|
| `regex` | The regular expression that should be used to parse a line.      |
| `order` | The different columns that should be used inside of the CSV file |

The `order` uses the captions defined in the `regex`.

This means that in order to parse a file that consists of Key-Value Pairs like `a:b` a file like this can be created:
```yaml
regex: (?<key>\w):(?<value>\w)
order: key value
```
> [!NOTE]
> This works as anything with the syntax of `(?<name> ...)` is a named capturing group. The parentheses define a capturing group and the `?<...>` has the name of this capturing group defined. <br />
> This means that there are two different capturing groups with the names of `key` and `value`. And these two are later on being used in `order` as a space separated list.
>
> If you want to learn about how to use regular expressions [you can find a RegEx tutorial here](https://www.regexone.com/). 

For a file that just contains `a:b` this would result in the following output:
```csv
key,value
a,b
```

## Next Steps

- [Command Line Interface](02-cli.md)
- [Definition Files](03-definition.md)
- [Constraints](04-constraints.md)
- [Errors](05-errors.md)
