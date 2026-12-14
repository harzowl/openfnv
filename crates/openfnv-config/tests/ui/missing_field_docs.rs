use std::path::PathBuf;

use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
struct MissingDocs {
    #[config(section)]
    paths: Paths,
}

#[derive(OpenFnvConfig)]
struct Paths {
    #[config(required)]
    game_data_dir: PathBuf,
}

fn main() {}
