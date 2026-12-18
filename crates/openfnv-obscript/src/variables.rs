//! ShowVars script-local snapshots and formatting.

use openfnv_data::{Script, ScriptReference};

use crate::vm::double_to_int;
use crate::vm::locals::Locals;

/// Display treatment for one script local variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptVariableKind {
    /// Reference-valued local printed as an eight-digit FormID.
    Reference,

    /// Integer or string-flag local printed as a decimal integer.
    Integer,

    /// Floating-point local printed with four decimal places.
    Float,
}

/// One named local variable value prepared for `ShowVars`.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptVariableValue {
    /// Owning script editor ID.
    pub script_name: String,

    /// Variable name from `SCVR`.
    pub name: String,

    /// Value formatting category.
    pub kind: ScriptVariableKind,

    /// Current local variable value.
    pub value: f64,
}

impl ScriptVariableValue {
    /// Formats one `ShowVars` output line using the original branch formats.
    #[must_use]
    pub fn display_line(&self) -> String {
        match self.kind {
            ScriptVariableKind::Reference => format!(
                "{}->{} = ({:08X})",
                self.script_name,
                self.name,
                self.value.to_bits() as u32
            ),
            ScriptVariableKind::Integer => format!(
                "{}->{} = {}",
                self.script_name,
                self.name,
                double_to_int(self.value)
            ),
            ScriptVariableKind::Float => {
                format!("{}->{} = {:.4}", self.script_name, self.name, self.value)
            }
        }
    }
}

/// One script attachment's locals, in script variable order.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptLocalsView {
    /// Script editor ID used as the line prefix.
    pub script_name: String,

    /// Local variable values in `SLSD` order.
    pub variables: Vec<ScriptVariableValue>,
}

impl ScriptLocalsView {
    /// Builds a formatted snapshot from a script and its runtime locals.
    pub(crate) fn from_script(script: &Script, locals: &Locals) -> Self {
        let script_name = script.editor_id.clone().unwrap_or_default();
        let variables = script
            .variables
            .iter()
            .map(|variable| {
                let kind = if script.references.iter().any(|reference| {
                    matches!(
                        reference,
                        ScriptReference::Variable { variable_id }
                            if *variable_id == variable.id
                    )
                }) {
                    ScriptVariableKind::Reference
                } else if variable.is_string {
                    ScriptVariableKind::Integer
                } else {
                    ScriptVariableKind::Float
                };

                ScriptVariableValue {
                    script_name: script_name.clone(),
                    name: variable.name.clone().unwrap_or_default(),
                    kind,
                    value: locals.get(variable.id),
                }
            })
            .collect();

        Self {
            script_name,
            variables,
        }
    }

    /// Returns the output lines for this script attachment.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        if self.variables.is_empty() {
            return vec![format!("No variables in script {}", self.script_name)];
        }

        self.variables
            .iter()
            .map(ScriptVariableValue::display_line)
            .collect()
    }
}

/// Dynamic script locals visible to the `ShowVars` console command.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowVarsSnapshot {
    /// Script attached to the target reference through its base form.
    pub reference: Option<ScriptLocalsView>,

    /// Scripted inventory item locals in inventory order.
    pub items: Vec<ScriptLocalsView>,
}

impl ShowVarsSnapshot {
    /// Returns whether any reference or item script suppressed global output.
    #[must_use]
    pub const fn has_scripts(&self) -> bool {
        self.reference.is_some() || !self.items.is_empty()
    }

    /// Formats every reference and item local line in retail order.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();

        if let Some(reference) = &self.reference {
            lines.extend(reference.lines());
        }

        for item in &self.items {
            lines.extend(item.lines());
        }

        lines
    }
}
