use openfnv_config::OpenFnvValueEnum;

#[derive(OpenFnvValueEnum)]
enum TraceTargets {
    /// Off.
    Off,
    All,
}

fn main() {}
