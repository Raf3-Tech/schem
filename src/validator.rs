use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::error::{Diagnostic, DiagLevel};

pub struct ValidationReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.level == DiagLevel::Error)
    }
}

/// Run all validation passes over a parsed schematic.
/// Returns a report — never panics; errors are collected as diagnostics.
pub fn validate(schem: &Schematic) -> ValidationReport {
    let mut diags = Vec::new();

    check_net_references(schem, &mut diags);
    check_duplicate_refs(schem, &mut diags);
    check_duplicate_nets(schem, &mut diags);
    check_floating_nets(schem, &mut diags);
    check_constraints(schem, &mut diags);

    ValidationReport { diagnostics: diags }
}

/// Every net referenced in a component pin must be declared at the top level.
fn check_net_references(schem: &Schematic, diags: &mut Vec<Diagnostic>) {
    let declared: HashSet<&str> = schem.nets.iter().map(|n| n.name.as_str()).collect();

    for comp in &schem.components {
        for pin in &comp.pins {
            if !declared.contains(pin.net.as_str()) {
                diags.push(Diagnostic {
                    level: DiagLevel::Error,
                    message: format!(
                        "component {} pin {} references undeclared net \"{}\"",
                        comp.ref_des, pin.pin, pin.net
                    ),
                });
            }
        }
    }
}

/// Reference designators must be unique.
fn check_duplicate_refs(schem: &Schematic, diags: &mut Vec<Diagnostic>) {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for (i, comp) in schem.components.iter().enumerate() {
        if let Some(prev) = seen.insert(comp.ref_des.as_str(), i) {
            diags.push(Diagnostic {
                level: DiagLevel::Error,
                message: format!(
                    "duplicate reference designator \"{}\" (first at component #{}, again at #{})",
                    comp.ref_des, prev + 1, i + 1
                ),
            });
        }
    }
}

/// Net names must be unique.
fn check_duplicate_nets(schem: &Schematic, diags: &mut Vec<Diagnostic>) {
    let mut seen: HashSet<&str> = HashSet::new();
    for net in &schem.nets {
        if !seen.insert(net.name.as_str()) {
            diags.push(Diagnostic {
                level: DiagLevel::Warning,
                message: format!("net \"{}\" declared more than once", net.name),
            });
        }
    }
}

/// Warn about nets that are declared but never used by any component.
fn check_floating_nets(schem: &Schematic, diags: &mut Vec<Diagnostic>) {
    let mut used: HashSet<&str> = HashSet::new();
    for comp in &schem.components {
        for pin in &comp.pins {
            used.insert(pin.net.as_str());
        }
    }
    for net in &schem.nets {
        if !used.contains(net.name.as_str()) {
            diags.push(Diagnostic {
                level: DiagLevel::Warning,
                message: format!("net \"{}\" is declared but not connected to any pin", net.name),
            });
        }
    }
}

/// Validate that constraint properties are known and units make sense.
fn check_constraints(schem: &Schematic, diags: &mut Vec<Diagnostic>) {
    let physical_constraints: HashMap<&str, Vec<&str>> = [
        ("trace_width",   vec!["mm", "mil"]),
        ("clearance",     vec!["mm", "mil"]),
        ("via_drill",     vec!["mm", "mil"]),
        ("via_annular",   vec!["mm", "mil"]),
        ("max_voltage",   vec!["V", "mV"]),
        ("min_voltage",   vec!["V", "mV"]),
        ("max_current",   vec!["A", "mA"]),
        ("max_impedance", vec!["ohm"]),
    ].iter().cloned().collect();

    for c in &schem.constraints {
        match physical_constraints.get(c.property.as_str()) {
            None => {
                diags.push(Diagnostic {
                    level: DiagLevel::Warning,
                    message: format!(
                        "unknown constraint property \"{}\"; will be passed through to output",
                        c.property
                    ),
                });
            }
            Some(valid_units) => {
                if !valid_units.contains(&c.value.unit.as_str()) {
                    diags.push(Diagnostic {
                        level: DiagLevel::Error,
                        message: format!(
                            "constraint \"{}\" has unit \"{}\", expected one of: {}",
                            c.property,
                            c.value.unit,
                            valid_units.join(", ")
                        ),
                    });
                }
                // Basic sanity ranges
                if c.property == "trace_width" && c.value.unit == "mm" && c.value.value < 0.1 {
                    diags.push(Diagnostic {
                        level: DiagLevel::Warning,
                        message: format!(
                            "trace_width {:.3}mm is below typical fab minimum of 0.1mm",
                            c.value.value
                        ),
                    });
                }
                if c.property == "max_voltage" && c.value.unit == "V" && c.value.value > 50.0 {
                    diags.push(Diagnostic {
                        level: DiagLevel::Warning,
                        message: format!(
                            "max_voltage {:.1}V exceeds 50V — double-check safety requirements",
                            c.value.value
                        ),
                    });
                }
            }
        }
    }
}
