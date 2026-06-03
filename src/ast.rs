/// Abstract Syntax Tree for .schem files.
///
/// Every node corresponds 1-to-1 with a grammar rule so it's easy
/// to trace a parse error back to the source text.

#[derive(Debug, Clone, PartialEq)]
pub struct Schematic {
    pub nets: Vec<NetDecl>,
    pub components: Vec<ComponentDecl>,
    pub constraints: Vec<ConstraintDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetDecl {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentDecl {
    /// Reference designator, e.g. "U1"
    pub ref_des: String,
    /// Part value / footprint name, e.g. "ESP32-C3-MINI-1"
    pub part: String,
    pub pins: Vec<PinAssignment>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PinAssignment {
    /// Pin name or number, e.g. "vcc", "4", "sda"
    pub pin: String,
    /// Net this pin connects to, e.g. "VCC_3V3"
    pub net: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstraintDecl {
    pub property: String,
    pub op: ConstraintOp,
    pub value: Measurement,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConstraintOp {
    Gte,
    Lte,
    Eq,
    Gt,
    Lt,
}

impl std::fmt::Display for ConstraintOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConstraintOp::Gte => write!(f, ">="),
            ConstraintOp::Lte => write!(f, "<="),
            ConstraintOp::Eq  => write!(f, "=="),
            ConstraintOp::Gt  => write!(f, ">"),
            ConstraintOp::Lt  => write!(f, "<"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub value: f64,
    pub unit: String,
}

impl std::fmt::Display for Measurement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.value, self.unit)
    }
}
