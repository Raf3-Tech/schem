use pest::Parser;
use pest_derive::Parser;
use pest::iterators::Pair;

use crate::ast::*;
use crate::error::SchemError;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct SchemParser;

/// Parse a `.schem` source string into a [`Schematic`] AST.
pub fn parse(source: &str) -> Result<Schematic, SchemError> {
    let file = SchemParser::parse(Rule::file, source)
        .map_err(|e| SchemError::Parse(e.to_string()))?
        .next()
        .unwrap();

    let mut nets = Vec::new();
    let mut components = Vec::new();
    let mut constraints = Vec::new();

    for stmt in file.into_inner() {
        match stmt.as_rule() {
            Rule::statement => {
                let inner = stmt.into_inner().next().unwrap();
                match inner.as_rule() {
                    Rule::net_decl       => nets.push(parse_net(inner)),
                    Rule::component_decl => components.push(parse_component(inner)?),
                    Rule::constraint_decl => constraints.push(parse_constraint(inner)?),
                    _ => {}
                }
            }
            Rule::EOI => {}
            _ => {}
        }
    }

    Ok(Schematic { nets, components, constraints })
}

fn parse_net(pair: Pair<Rule>) -> NetDecl {
    let name = pair.into_inner().next().unwrap().as_str().to_string();
    NetDecl { name }
}

fn parse_component(pair: Pair<Rule>) -> Result<ComponentDecl, SchemError> {
    let mut inner = pair.into_inner();
    let ref_des = inner.next().unwrap().as_str().to_string();
    let part    = inner.next().unwrap().as_str().to_string();

    let mut pins = Vec::new();

    for group in inner {
        // The grammar wraps each entry in a `pin_group` node, so descend
        // one level to reach the actual `named_group` / `single_pin` rule.
        let item = match group.as_rule() {
            Rule::pin_group => group.into_inner().next().unwrap(),
            _ => group,
        };
        match item.as_rule() {
            Rule::named_group => {
                // e.g.  power { vcc: VCC_3V3  gnd: GND }
                let mut g = item.into_inner();
                let _group_name = g.next().unwrap(); // "power", "gpio", "i2c" — informational only
                for assignment in g {
                    pins.push(parse_pin_assignment(assignment));
                }
            }
            Rule::single_pin => {
                pins.push(parse_single_pin(item));
            }
            _ => {}
        }
    }

    Ok(ComponentDecl { ref_des, part, pins })
}

fn parse_pin_assignment(pair: Pair<Rule>) -> PinAssignment {
    let mut inner = pair.into_inner();
    let pin = inner.next().unwrap().as_str().to_string();
    let net = inner.next().unwrap().as_str().to_string();
    PinAssignment { pin, net }
}

fn parse_single_pin(pair: Pair<Rule>) -> PinAssignment {
    let mut inner = pair.into_inner();
    let pin = inner.next().unwrap().as_str().to_string();
    let net = inner.next().unwrap().as_str().to_string();
    PinAssignment { pin, net }
}

fn parse_constraint(pair: Pair<Rule>) -> Result<ConstraintDecl, SchemError> {
    let mut inner = pair.into_inner();
    let property = inner.next().unwrap().as_str().to_string();
    let op_str   = inner.next().unwrap().as_str();
    let meas     = inner.next().unwrap();

    let op = match op_str {
        ">=" => ConstraintOp::Gte,
        "<=" => ConstraintOp::Lte,
        "==" => ConstraintOp::Eq,
        ">"  => ConstraintOp::Gt,
        "<"  => ConstraintOp::Lt,
        other => return Err(SchemError::Parse(format!("unknown operator: {}", other))),
    };

    let mut meas_inner = meas.into_inner();
    let value: f64 = meas_inner.next().unwrap().as_str().parse()
        .map_err(|_| SchemError::Parse("invalid measurement value".into()))?;
    let unit = meas_inner.next().unwrap().as_str().to_string();

    Ok(ConstraintDecl { property, op, value: Measurement { value, unit } })
}
