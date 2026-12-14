use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
struct Settings {
    /// Value with an undocumented default.
    #[config(default)]
    value: usize,
}

fn main() {}
