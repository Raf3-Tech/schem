# Changelog

All notable changes to `schem` will be documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [0.1.0] — 2026-06-03

### Added
- `.schem` DSL — a human- and LLM-readable format for PCB schematics
- PEG grammar (`grammar.pest`) parsed via the `pest` crate
- AST types: Schematic, ComponentDecl, PinAssignment, ConstraintDecl, Measurement
- Parser: converts pest parse tree into typed AST
- Validator: 5 passes — undeclared nets, duplicate refs, duplicate nets,
  floating nets, constraint unit validation with sanity ranges
- KiCad legacy netlist emitter (.net) — importable into pcbnew
- CLI subcommands: check, build, dump
- Colored terminal output and CI-friendly exit codes
- Reference design: examples/zap_bracelet.schem — full ZAP Bracelet NFC
  payment wearable (ESP32-C3-MINI-1, PN532, W25Q32, MCP73831, RGB LED)

### Planned (v0.2)
- KiCad schematic emitter (.kicad_sch S-expression format)
- Gerber-ready JSON output
- Component library integration
