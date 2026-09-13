# schem

A DSL and Rust compiler for PCB schematics that validates circuit constraints and emits a KiCad netlist.

## What it does

Writing schematics directly in KiCad or Altium means clicking through a GUI, and the underlying file formats — KiCad's S-expression `.kicad_sch` in particular — are not something a human or an LLM can write from scratch. `schem` takes a plain-text `.schem` file describing nets, components, and pin connections, parses it with a proper grammar, checks it against a set of structural and electrical rules, and emits a KiCad legacy netlist (`.net`) that imports directly into `pcbnew` for layout.

```
net VCC_3V3
net GND
net NFC_IRQ

component U1 ESP32-C3-MINI-1 {
  power { vcc: VCC_3V3  gnd: GND }
  gpio  { 4: NFC_IRQ }
}

component U2 PN532 {
  power { vcc: VCC_3V3  gnd: GND }
  irq: NFC_IRQ
}

constraint trace_width >= 0.2mm
constraint max_voltage <= 3.3V
```

```
$ schem build examples/zap_bracelet.schem
✓ examples/zap_bracelet.schem → examples/zap_bracelet.net
  16 nets  •  5 components  •  6 constraints
```

## Status

v0.1, in active development. What works:

- Parsing, validation, and KiCad `.net` emission are functional and tested against a real reference design (below).

What's missing:

- **No automated test suite.** `cargo test` currently runs zero tests. The parser, validator, and emitter are only exercised manually against the one reference schematic.
- `.kicad_sch` (S-expression schematic) emission is not implemented — only the legacy netlist format.
- No Gerber-ready output and no component library integration yet.
- No LSP / editor support.

See the table in [Language reference](#language-reference) below and `CHANGELOG.md` for the itemized plan.

## Architecture

The pipeline is a straight line: `source → parse → validate → emit`, with each stage in its own module and its own data type, so a bug in one stage can't hide inside another.

```
.schem file
    │
    ▼
grammar.pest ──► parser.rs ──► ast::Schematic
  (PEG grammar)   (pest tree        │
                   → typed AST)     ▼
                              validator.rs ──► Vec<Diagnostic>
                                    │           (errors + warnings,
                                    ▼            collected not fail-fast)
                          emitter::kicad_net ──► .net file
```

A few decisions worth calling out:

- **Grammar and AST are separate files, and every AST node maps to one grammar rule.** This makes it possible to trace a parse error back to the exact source construct, and keeps the parser (`parser.rs`) a thin translation layer instead of a place where DSL semantics leak in.
- **Validation returns a report instead of failing on the first error.** `validator::validate` runs all five passes (undeclared nets, duplicate refs, duplicate nets, floating nets, constraint sanity checks) unconditionally and collects every diagnostic with a severity (`Error` or `Warning`). This means a `schem check` on a large schematic surfaces every problem in one pass, the way a real compiler does, rather than making you fix issues one at a time.
- **Constraint checking includes physical sanity ranges, not just type checking.** For example, a `trace_width` below 0.1mm or a `max_voltage` above 50V produces a warning even though both are syntactically valid — the validator encodes some actual PCB fabrication knowledge, not just grammar conformance.
- **The netlist emitter targets the legacy KiCad format, not the newer S-expression schematic format.** The legacy `.net` format is simpler to emit correctly and is still what `pcbnew` (KiCad's layout tool) consumes for import, so it gets the full workflow (DSL → validated design → importable layout input) working end to end before taking on the more complex `.kicad_sch` emitter.

## Tech stack

- Rust, 2021 edition
- [`pest`](https://pest.rs/) 2.7 — PEG parser generator, used for the `.schem` grammar
- [`clap`](https://docs.rs/clap/) 4.5 (derive) — CLI argument parsing
- [`thiserror`](https://docs.rs/thiserror/) 1.0 — error types
- [`serde`](https://serde.rs/) / `serde_json` 1.0 — reserved for future JSON output (Gerber-ready emit, planned)
- [`colored`](https://docs.rs/colored/) 2.1 — terminal diagnostic output

## Getting started

### Prerequisites

- Rust and Cargo (stable toolchain)

### Install

```bash
cargo install --path .
```

### Run

```bash
# Validate a schematic without emitting anything
schem check design.schem

# Compile to a KiCad netlist (defaults to <input>.net)
schem build design.schem

# Compile with an explicit output path
schem build design.schem --output build/design.net

# Print the parsed AST — useful when authoring or debugging the DSL
schem dump design.schem
```

Try it against the bundled reference design:

```bash
cargo run -- build examples/zap_bracelet.schem
```

### Test

```bash
cargo test
```

There is currently no test suite — see [Status](#status).

## Project structure

```
src/
  grammar.pest        PEG grammar for the .schem language
  ast.rs              Typed AST — one type per grammar rule
  parser.rs           pest parse tree → ast::Schematic
  validator.rs         5 validation passes, returns collected diagnostics
  emitter/
    kicad_net.rs       ast::Schematic → KiCad legacy .net format
  error.rs            Error and Diagnostic types
  main.rs             CLI (check / build / dump subcommands)
examples/
  zap_bracelet.schem  Reference design: full NFC payment wearable
  zap_bracelet.net    Its compiled netlist output
```

## Language reference

### Nets

```
net NET_NAME
```

All nets must be declared before being referenced by a component pin.

### Components

```
component REF_PART {
  group_name {
    pin_name: NET_NAME
  }
  pin_name: NET_NAME
}
```

- `REF` — reference designator, e.g. `U1`, `C3`, `D1`
- `PART` — part value or footprint name, e.g. `ESP32-C3-MINI-1`
- Groups (`power {}`, `gpio {}`, `i2c {}`) are organizational only in v0.1 — they carry no semantic meaning yet, but are intended to map to KiCad pin groups in v0.2
- Pins can also be declared flat, outside any group, as `pin: NET`

### Constraints

```
constraint PROPERTY OP VALUE UNIT
```

| Property | Units | Notes |
|---|---|---|
| `trace_width` | `mm`, `mil` | min trace width |
| `clearance` | `mm`, `mil` | min copper clearance |
| `via_drill` | `mm`, `mil` | min via drill diameter |
| `via_annular` | `mm`, `mil` | min via annular ring |
| `max_voltage` | `V`, `mV` | |
| `max_current` | `A`, `mA` | |
| `max_impedance` | `ohm` | |

Operators: `>=`, `<=`, `==`, `>`, `<`

Unknown properties are passed through with a warning rather than rejected, so the constraint list can be extended without breaking existing files.

## Reference design

[`examples/zap_bracelet.schem`](examples/zap_bracelet.schem) is a complete schematic for an NFC payment wearable — ESP32-C3-MINI-1 MCU, PN532 NFC reader over I2C, W25Q32 SPI flash, MCP73831 battery charger, and an RGB status LED — targeting Malawi's mobile money ecosystem (Airtel Money / TNM Mpamba). It's used as the working example throughout this README and is the schematic the project is built to actually handle, rather than a minimal smoke-test file.

## Contributing

PRs welcome. The immediate priorities are the gaps listed under [Status](#status). If you're adding a new emitter, add a module under `src/emitter/` and wire it into `main.rs` as a new subcommand.

## License

MIT
