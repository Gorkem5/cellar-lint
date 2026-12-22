# cellar-lint

A linter for wine cellar inventories. You keep your bottles in a CSV file with a
drinking window per row; `cellar-lint` reads it and tells you which bottles are
past their window, which windows make no sense, which styles have implausible
ageing ranges, and which bottles are stored somewhere too warm. Output looks
like compiler diagnostics, with the offending cell underlined.

## Build

Needs a recent stable Rust (edition 2024). No dependencies.

```
cargo build --release
cargo test
```

The binary ends up in `target/release/cellar-lint`.

## Input format

A header row plus one bottle per line. `#` lines are comments. Required columns:
`producer`, `wine`, `vintage` (a year or `NV`), `drink_from`, `drink_to`.
Optional: `style`, `qty`, `bin`, `storage`. Column order doesn't matter, quoted
fields can contain commas. See `examples/cellar.csv`.

```
producer,wine,vintage,style,qty,drink_from,drink_to,bin,storage
Vietti,Castiglione Barolo,2018,barolo,2,2020,2022,A2-02,cellar
```

## Run

```
cellar-lint [options] <cellar.csv>

  --as-of YEAR        pretend it is this year (default: current year)
  --styles FILE       extra style ranges, e.g. `barolo = 8..40`
  --disable CODES     comma separated codes to skip, e.g. N101,W101
  --strict            exit 1 on warnings as well as errors
  --format text|json  output style
  --explain CODE      describe a rule and exit
```

Exit status: `0` nothing serious, `1` errors found (or warnings with
`--strict`), `2` bad usage or unreadable input.

Example:

```
$ cellar-lint --as-of 2026 examples/cellar.csv
error[E006]: Vietti Castiglione Barolo 2018 is 4 years past its window
 --> examples/cellar.csv:6
  |
6 | Vietti,Castiglione Barolo,2018,barolo,2,2020,2022,A2-02,cellar
  |                                              ^^^^ window closed in 2022
  = help: open it or pour it out; if the window is wrong, fix the window
...
found 7 errors, 4 warnings, 2 notes
```

## Rules

| code | what |
|------|------|
| E001 | cell is not a number |
| E002 | `drink_from` after `drink_to` |
| E003 | window opens before the vintage |
| E004 | vintage in the future |
| E005 | required value missing (or row too short) |
| E006 | more than 2 years past the window |
| W101 | past the window (up to 2 years) |
| W201 / W202 | window opens too early / closes too late for the style |
| W203 | style not in the table (suggests a close name) |
| W301 | window runs 3+ years but the bottle lives in kitchen, garage, attic, loft or conservatory |
| W302 | duplicate row (same producer, wine, vintage, bin) |
| W303 | two different wines in one bin |
| N101 | last year of the window |
| N301 | qty is 0 |
| N401 | an ignore comment suppressed nothing |

`cellar-lint --explain W201` gives the longer story for each.

Silence a code for a single row with a comment right above it:

```
# cellar-lint: ignore W201, W303
Vietti,Castiglione Barolo,2018,barolo,2,2020,2040,A2-02,cellar
```

If the comment suppresses nothing on the next data row, or there is no next
row, N401 points to the comment. One matching code is enough to use the
whole comment. Like other notes, N401 does not fail `--strict`.

Style ranges (years after harvest) are built in for about 16 styles, see
`src/styles.rs`. They are rough rules of thumb, not gospel. Override or add with
a file passed to `--styles`:

```
# my.styles
barolo = 6..35
my-pet-nat = 0..2
```

## Known limitations

- Years only, no months. A window closing "this year" is a note even in December.
- Style ranges are generic. They don't know about producer or vintage quality,
  and bottle size (magnums, halves) is ignored.
- One record per line, no multi-line quoted fields.
- Style and storage names are matched by lower-casing only, so `rosé` won't match `rose`.
- In `--format json` mode, fatal errors (exit 2) are printed as plain text on stderr.
- The number of years in some rules (2 for E006, 3 for W301) is hardcoded.

## License

MIT
