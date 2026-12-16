use super::*;

#[test]
fn normalises_case_separators_and_data_prefix() {
    let canonical = ArchivePath::parse("textures\\effects\\foo.dds").expect("path");

    assert_eq!(canonical.as_str(), "textures\\effects\\foo.dds");
    assert_eq!(
        ArchivePath::parse("Textures/Effects/Foo.DDS").expect("path"),
        canonical
    );
    assert_eq!(
        ArchivePath::parse("data\\TEXTURES\\Effects\\Foo.dds").expect("path"),
        canonical
    );
    assert_eq!(
        canonical.to_path_buf(),
        PathBuf::from("textures").join("effects").join("foo.dds")
    );
}

#[test]
fn strips_only_one_data_prefix() {
    assert_eq!(
        ArchivePath::parse("data\\data\\x.dds")
            .expect("path")
            .as_str(),
        "data\\x.dds"
    );
}

#[test]
fn rejects_absolute_parent_and_empty_paths() {
    assert!(matches!(ArchivePath::parse(""), Err(PathError::Empty)));
    assert!(matches!(
        ArchivePath::parse("/textures/foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        ArchivePath::parse("\\textures\\foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        ArchivePath::parse("C:\\textures\\foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        ArchivePath::parse("textures\\..\\foo.dds"),
        Err(PathError::ParentDirectory)
    ));
    assert!(matches!(
        ArchivePath::parse("textures\\.\\foo.dds"),
        Err(PathError::CurrentDirectory)
    ));
}

#[test]
fn adds_model_and_texture_prefixes_once() {
    assert_eq!(
        ArchivePath::model("landscape\\rock.nif")
            .expect("model")
            .as_str(),
        "meshes\\landscape\\rock.nif"
    );
    assert_eq!(
        ArchivePath::model("meshes\\landscape\\rock.nif")
            .expect("model")
            .as_str(),
        "meshes\\landscape\\rock.nif"
    );
    assert_eq!(
        ArchivePath::texture("landscape\\rock.dds")
            .expect("texture")
            .as_str(),
        "textures\\landscape\\rock.dds"
    );
}
