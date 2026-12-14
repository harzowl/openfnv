use std::path::PathBuf as Path;

use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
#[config(prefix = "DUPLONG", file = "long.toml")]
struct LongSettings {
    /// Left path section.
    #[config(section)]
    left: Left,

    /// Right path section.
    #[config(section)]
    right: Right,
}

#[derive(OpenFnvConfig)]
struct Left {
    /// Directory holding the game data.
    #[config(cli, default, default_text = "unused")]
    data_dir: Path,
}

#[derive(OpenFnvConfig)]
struct Right {
    /// Directory holding the trace output.
    #[config(cli, default, default_text = "unused")]
    data_dir: Path,
}

fn main() {}
