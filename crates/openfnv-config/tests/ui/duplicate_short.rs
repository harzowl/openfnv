use std::path::PathBuf as Path;

use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
#[config(prefix = "DUPSHORT", file = "short.toml")]
struct ShortSettings {
    /// Files used by the test.
    #[config(section)]
    files: Files,
}

#[derive(OpenFnvConfig)]
struct Files {
    /// Game data location.
    #[config(cli, short, required)]
    data_dir: Path,

    /// Debug dump location.
    #[config(cli, short, required)]
    dump_dir: Path,
}

fn main() {}
