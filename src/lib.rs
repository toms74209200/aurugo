mod contract;
mod fidelity;
mod functions;
mod gopackage;
mod gotype;
mod observe;
mod options;
mod products;
mod results;
mod sequences;
mod sums;
mod tests;
mod text;
mod valuesemantics;

pub use gopackage::{CrateOutput, GoOutput, Module};
pub use tests::Substitution;

#[derive(Debug)]
pub enum TranspileError {
    Parse(syn::Error),
    Unsupported {
        construct: String,
        line: usize,
    },
    InModule {
        module: String,
        inner: Box<TranspileError>,
    },
}

impl TranspileError {
    pub fn in_module(self, module: &str) -> Self {
        match self {
            TranspileError::InModule { .. } => self,
            inner => TranspileError::InModule {
                module: module.to_string(),
                inner: Box::new(inner),
            },
        }
    }
}

impl std::fmt::Display for TranspileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TranspileError::Parse(e) => write!(f, "parse error: {e}"),
            TranspileError::Unsupported { construct, line } => write!(
                f,
                "line {line}: unsupported construct (outside subset): {construct}"
            ),
            TranspileError::InModule { module, inner } => write!(f, "{module}: {inner}"),
        }
    }
}

impl std::error::Error for TranspileError {}

pub fn transpile(source: &str) -> Result<GoOutput, TranspileError> {
    let file = syn::parse_file(source).map_err(TranspileError::Parse)?;
    gopackage::emit(&file)
}

pub fn transpile_crate(modules: &[Module]) -> Result<CrateOutput, TranspileError> {
    gopackage::emit_crate(modules)
}

pub struct FidelityPlan {
    pub harness: String,
    pub covered: Vec<String>,
    pub skipped: Vec<(String, String)>,
}

pub fn fidelity_plan(modules: &[Module], cases: usize) -> Result<FidelityPlan, TranspileError> {
    gopackage::fidelity_plan(modules, cases)
}
