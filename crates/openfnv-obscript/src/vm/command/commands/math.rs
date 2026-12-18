//! Trigonometric and numeric math commands.

use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Defines one degree-based trigonometric command with an inverse arc flag.
macro_rules! trig_command {
    ($name:ident, $index:literal, $command:literal, $forward:ident, $inverse:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, ObscriptCommand)]
        #[command(index = $index, name = $command)]
        struct $name {
            /// Angle in degrees, or a ratio when the arc flag is non-zero.
            #[arg(number)]
            degrees: f64,

            /// Optional non-zero flag selecting the inverse function in degrees.
            #[arg(integer, optional, default = 0)]
            arc: i32,
        }

        impl ExecuteCommand for $name {
            fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
                let value = self.degrees as f32;
                let result = if self.arc == 0 {
                    value.to_radians().$forward()
                } else {
                    value.$inverse().to_degrees()
                };

                Ok(f64::from(result))
            }
        }
    };
}

trig_command!(
    Sin,
    0x21c,
    "Sin",
    sin,
    asin,
    "Computes the sine of an angle in degrees, or the arcsine in degrees."
);
trig_command!(
    Cos,
    0x21d,
    "Cos",
    cos,
    acos,
    "Computes the cosine of an angle in degrees, or the arccosine in degrees."
);
trig_command!(
    Tan,
    0x21e,
    "Tan",
    tan,
    atan,
    "Computes the tangent of an angle in degrees, or the arctangent in degrees."
);

/// Computes the square root of one value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x21f, name = "Sqrt")]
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
#[command(index = 0x221, name = "Abs")]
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
#[command(index = 0x220, name = "Log")]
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
