//! Multisample anti-aliasing modes and their retail spellings.

use repo_tools::config::ValueMeta;
use repo_tools::config::clap::builder::PossibleValue;

/// Multisample anti-aliasing sample count; TOML uses the kebab-case names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Antialiasing {
    /// No multisampling.
    #[default]
    Off,

    /// Two-sample MSAA.
    MsaaTwo,

    /// Four-sample MSAA.
    MsaaFour,

    /// Eight-sample MSAA.
    MsaaEight,
}

impl Antialiasing {
    /// Accepted spellings, labels and help in command-line and configuration order.
    pub const VALUES: &'static [ValueMeta] = &[
        Self::Off.metadata(),
        Self::MsaaTwo.metadata(),
        Self::MsaaFour.metadata(),
        Self::MsaaEight.metadata(),
    ];

    /// Spellings accepted by the command line and configuration file.
    const SPELLINGS: &'static [&'static str] = &[
        Self::Off.metadata().name,
        Self::MsaaTwo.metadata().name,
        Self::MsaaFour.metadata().name,
        Self::MsaaEight.metadata().name,
    ];

    /// Returns the number of MSAA samples; zero is off.
    #[must_use]
    pub const fn samples(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::MsaaTwo => 2,
            Self::MsaaFour => 4,
            Self::MsaaEight => 8,
        }
    }

    /// Returns the spelling, UI label and help text for this mode.
    const fn metadata(self) -> ValueMeta {
        match self {
            Self::Off => ValueMeta {
                name: "off",
                label: Some("Off"),
                help: "No multisampling.",
            },
            Self::MsaaTwo => ValueMeta {
                name: "msaa2",
                label: Some("2x"),
                help: "Two-sample MSAA.",
            },
            Self::MsaaFour => ValueMeta {
                name: "msaa4",
                label: Some("4x"),
                help: "Four-sample MSAA.",
            },
            Self::MsaaEight => ValueMeta {
                name: "msaa8",
                label: Some("8x"),
                help: "Eight-sample MSAA.",
            },
        }
    }
}

impl repo_tools::config::clap::ValueEnum for Antialiasing {
    fn value_variants<'a>() -> &'a [Self]
    where
        Self: 'a,
    {
        &[Self::Off, Self::MsaaTwo, Self::MsaaFour, Self::MsaaEight]
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        let metadata = self.metadata();

        Some(PossibleValue::new(metadata.name).help(metadata.help))
    }
}

impl std::fmt::Display for Antialiasing {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.metadata().name)
    }
}

impl std::str::FromStr for Antialiasing {
    type Err = String;

    fn from_str(spelling: &str) -> Result<Self, Self::Err> {
        for candidate in <Self as repo_tools::config::clap::ValueEnum>::value_variants() {
            if candidate.metadata().name == spelling {
                return Ok(*candidate);
            }
        }

        Err(format!(
            "unknown value '{spelling}'; expected one of: {}",
            Self::SPELLINGS.join(", ")
        ))
    }
}

impl<'de> repo_tools::config::serde::Deserialize<'de> for Antialiasing {
    fn deserialize<D>(
        deserializer: D,
    ) -> Result<Self, <D as repo_tools::config::serde::Deserializer<'de>>::Error>
    where
        D: repo_tools::config::serde::Deserializer<'de>,
    {
        let spelling =
            <String as repo_tools::config::serde::Deserialize<'de>>::deserialize(deserializer)?;

        <Self as std::str::FromStr>::from_str(&spelling).map_err(|_| {
            <D::Error as repo_tools::config::serde::de::Error>::unknown_variant(
                &spelling,
                Self::SPELLINGS,
            )
        })
    }
}

impl repo_tools::config::serde::Serialize for Antialiasing {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<<S as repo_tools::config::serde::Serializer>::Ok, S::Error>
    where
        S: repo_tools::config::serde::Serializer,
    {
        serializer.serialize_str(self.metadata().name)
    }
}
