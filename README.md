# fsplit-cli

Splits delimited records into fields while honouring quoted values, doubled
quotes and backslash escapes. Standard library only: no crates, no build
script, one small binary.

## Quick start

cargo run -- rows.csv --delim ,

Given `rows.csv`:

```csv
id,name,note
1,ada,"likes commas, semicolons"
2,"grace ""the admiral""",ships
```

the default output (tab separated) is:

```text
id	name	note
1	ada	likes commas, semicolons
2	grace "the admiral"	ships
```

## Flags

| flag | default | meaning |
| --- | --- | --- |
| `--delim <char>` | `,` | field separator |
| `--quote <char>` | `"` | quote character |
| `--escape <char\|none>` | `\` | escape character, or `none` to disable |
| `--output-delim <char>` | tab | separator used when printing |
| `--skip-blank` | off | drop blank lines instead of emitting one empty field |
| `--number` | off | prefix each record with its 1-based line number |
| `-h`, `--help` | | print usage and exit 0 |

Every character argument is a single Unicode scalar. Conflicting settings
(delimiter equal to quote, escape equal to either) are rejected before any
input is read.

## Exit codes

| code | meaning |
| --- | --- |
| 0 | all records split |
| 1 | I/O error, unterminated quote, or quote inside an unquoted field |
| 2 | bad usage |

## Behaviour notes

- One record per line; embedded newlines are not supported.
- A trailing delimiter yields a trailing empty field.
- Text after a closing quote is appended to the field, not rejected.
- The line number reported by `--number` counts input lines, not records, so
  gaps left by `--skip-blank` stay visible.

## Tests

cargo test

The unit tests sit inline in `src/parser.rs` and cover quoting, escaping,
blank lines and the formatting helper.
