# durparse

`durparse` converts compact human durations such as `1h30m` into a single
number of seconds, milliseconds, minutes, or hours. It is aimed at timing
columns in CSV exports and config files where units are mixed by hand.

Source: https://github.com/ophut/durparse

## Behavior

- Supported suffixes are `w`, `d`, `h`, `m`, `s`, and `ms`.
- Input is case-insensitive and surrounding whitespace is ignored.
- Components may appear in any order, but each unit at most once.
- A trailing number without a suffix is read as seconds: `1h30` is 5400s.
- Fractions are rejected; write `1500ms` instead of `1.5s`.
- All arithmetic happens in integer milliseconds, so output is exact.

## Usage

```console
$ durparse 1h30m
5400
$ durparse 1h30m --to min
90
$ durparse 90s --to ms
90000
$ durparse 1d2h --to human
1d2h
```

`--to` accepts `sec` (default), `ms`, `min`, `h`, and `human`. Invalid input
prints a short reason on stderr and exits with code 2.

## Caveats

- Weeks and days are fixed at 7 and 24 hours; no calendar awareness.
- Values above `u64` milliseconds overflow and are reported as errors.
- Only one duration is parsed per invocation.

## Tests

```console
$ cargo test
```

Issues and patches: https://github.com/ophut/durparse
