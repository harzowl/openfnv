use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
struct Settings {
    /// Runtime-only value.
    #[config(no_config, required)]
    value: usize,
}

fn main() {}
