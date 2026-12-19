//! Trigonometric and numeric math commands.

use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Evaluates one degree-based trigonometric command or its inverse.
fn trig_result(degrees: f64, arc: i32, forward: fn(f32) -> f32, inverse: fn(f32) -> f32) -> f64 {
    let value = degrees as f32;
    let result = if arc == 0 {
        forward(value.to_radians())
    } else {
        inverse(value).to_degrees()
    };

    f64::from(result)
}

/// Computes the sine of an angle in degrees, or the arcsine in degrees.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21c,
    name = "Sin",
    description = "Get the sine or arcsine of an angle.",
    docs = "https://geckwiki.com/index.php/Sin",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Sin {
    /// Angle in degrees, or a ratio when the arc flag is non-zero.
    #[arg(number)]
    degrees: f64,

    /// Optional non-zero flag selecting the inverse function in degrees.
    #[arg(integer, optional, default = 0)]
    arc: i32,
}

impl ExecuteCommand for Sin {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(trig_result(self.degrees, self.arc, f32::sin, f32::asin))
    }
}

/// Computes the cosine of an angle in degrees, or the arccosine in degrees.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21d,
    name = "Cos",
    description = "Get the cosine or arccosine of an angle.",
    docs = "https://geckwiki.com/index.php/Cos",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Cos {
    /// Angle in degrees, or a ratio when the arc flag is non-zero.
    #[arg(number)]
    degrees: f64,

    /// Optional non-zero flag selecting the arccosine in degrees.
    #[arg(integer, optional, default = 0)]
    arc_cosine: i32,
}

impl ExecuteCommand for Cos {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(trig_result(
            self.degrees,
            self.arc_cosine,
            f32::cos,
            f32::acos,
        ))
    }
}

/// Computes the tangent of an angle in degrees, or the arctangent in degrees.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21e,
    name = "Tan",
    description = "Get the tangent or arctangent of an angle.",
    docs = "https://geckwiki.com/index.php/Tan",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Tan {
    /// Angle in degrees, or a ratio when the arc flag is non-zero.
    #[arg(number)]
    degrees: f64,

    /// Optional non-zero flag selecting the arctangent in degrees.
    #[arg(integer, optional, default = 0)]
    arc_tangent: i32,
}

impl ExecuteCommand for Tan {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(trig_result(
            self.degrees,
            self.arc_tangent,
            f32::tan,
            f32::atan,
        ))
    }
}

/// Computes the square root of one value.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21f,
    name = "Sqrt",
    description = "Get the square root of a value.",
    docs = "https://geckwiki.com/index.php/Sqrt",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Sqrt {
    /// Value whose square root is returned.
    #[arg(number)]
    value: f64,
}

impl ExecuteCommand for Sqrt {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from((self.value as f32).sqrt()))
    }
}

/// Computes the absolute value of one number.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x221,
    name = "Abs",
    description = "Get the absolute value of a number.",
    docs = "https://geckwiki.com/index.php/Abs",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Abs {
    /// Number whose absolute value is returned.
    #[arg(number)]
    value: f64,
}

impl ExecuteCommand for Abs {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = self.value as f32;
        let magnitude = if value < 0.0 { -value } else { value };

        Ok(f64::from(magnitude))
    }
}

/// Computes the natural logarithm or logarithm in an optional base.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x220,
    name = "Log",
    description = "Get the logarithm of a value with an optional base.",
    docs = "https://geckwiki.com/index.php/Log",
    audit = "openfnv-obscript/src/vm/command/commands/math.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct Log {
    /// Value whose logarithm is returned.
    #[arg(number)]
    value: f64,

    /// Optional logarithm base, defaulting to Euler's number.
    #[arg(number, optional, default = std::f64::consts::E)]
    base: f64,
}

impl ExecuteCommand for Log {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = self.value as f32;
        let base = self.base as f32;
        let result = if base == 1.0 {
            0.0
        } else {
            value.ln() / base.ln()
        };

        Ok(f64::from(result))
    }
}
