//! The validator's output: one [`Problem`] per diagnostic, with yls's texts, codes and sources.

use oxyaml_syntax::TextRange;

/// `DiagnosticSeverity`. The validator only produces warnings; yls's validation handler turns them into errors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    /// The LSP number.
    #[must_use]
    pub fn lsp(self) -> u8 {
        match self {
            Severity::Error => 1,
            Severity::Warning => 2,
        }
    }
}

/// yls `ErrorCode.Undefined`.
pub const ERROR_CODE_UNDEFINED: u32 = 0;
/// yls `ErrorCode.EnumValueMismatch`.
pub const ERROR_CODE_ENUM_VALUE_MISMATCH: u32 = 1;
/// yls `ErrorCode.PropertyExpected`.
pub const ERROR_CODE_PROPERTY_EXPECTED: u32 = 513;

/// yls `ProblemType`: the problems whose arguments are merged between oneOf/anyOf alternatives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProblemType {
    MissingRequiredProp,
    TypeMismatch,
    Const,
}

impl ProblemType {
    /// yls `ProblemTypeMessages`.
    fn template(self) -> &'static str {
        match self {
            ProblemType::MissingRequiredProp => "Missing property \"{0}\".",
            ProblemType::TypeMismatch => "Incorrect type. Expected \"{0}\".",
            ProblemType::Const => "Value must be {0}.",
        }
    }
}

/// yls `getWarningMessage`.
pub(crate) fn warning_message(kind: ProblemType, args: &[String]) -> String {
    l10n(kind.template(), &[&args.join(" | ")])
}

/// `l10n.t(template, ...args)`: the template is translated for the selected language, then `{N}` becomes
/// argument N, in one pass.
pub(crate) use crate::l10n::l10n;

/// yls `Diagnostic.data` of a schema problem.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum ProblemData {
    #[default]
    None,
    /// `{ values }`: the accepted `enum` values or the `const`.
    Values(Vec<serde_json::Value>),
    /// `{ properties }`: schema properties the object does not have yet.
    Properties(Vec<String>),
}

/// One schema violation: yls's `JSONSchemaProblem` turned into a diagnostic. The range is in the document's bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Problem {
    pub range: TextRange,
    pub code: u32,
    pub severity: Severity,
    pub message: String,
    /// `yaml-schema: <title or url>` (several joined with ` | `), or `YAML` when the schema has neither.
    pub source: String,
    /// `data.schemaUri`.
    pub schema_uri: Vec<String>,
    pub data: ProblemData,
    pub(crate) kind: Option<ProblemType>,
    pub(crate) args: Vec<String>,
    pub(crate) custom_message: bool,
}
