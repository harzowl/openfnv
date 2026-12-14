use openfnv_config::OpenFnvConfig;

#[derive(OpenFnvConfig)]
struct Settings {
    /// Value with a short option but no CLI role.
    #[config(short, required)]
    value: usize,
}

fn main() {}
