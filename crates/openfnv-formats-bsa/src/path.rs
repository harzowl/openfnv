//! Canonical root-relative archive paths.

use std::fmt;
use std::path::PathBuf;

/// Separator used by the archive namespace.
const SEPARATOR: char = '\\';

/// Canonical separator used in archive names and lookups.
const SEPARATOR_TEXT: &str = "\\";

/// Alternative separator folded to [`SEPARATOR`].
const FOREIGN_SEPARATOR: char = '/';

/// Prefix removed once so callers can pass paths rooted at the data directory.
const DATA_PREFIX: &str = "data\\";

/// Directory that model paths are relative to.
const MODEL_PREFIX: &str = "meshes\\";

/// Directory that texture paths are relative to.
const TEXTURE_PREFIX: &str = "textures\\";

/// Length of a drive prefix such as `C:`.
const DRIVE_PREFIX_LEN: usize = 2;

/// Index of the colon in a drive prefix.
const DRIVE_COLON_INDEX: usize = 1;

/// Why an input could not become an [`ArchivePath`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    /// The input was empty after normalisation.
    #[error("archive path is empty")]
    Empty,

    /// The input started with a separator or a drive prefix.
    #[error("archive path is absolute")]
    Absolute,

    /// A parent-directory segment would escape the archive root.
    #[error("archive path contains a parent-directory segment")]
    ParentDirectory,

    /// A current-directory segment is not canonical.
    #[error("archive path contains a current-directory segment")]
    CurrentDirectory,

    /// Two separators produced an empty segment.
    #[error("archive path contains an empty segment")]
    EmptySegment,

    /// The input contained a NUL byte.
    #[error("archive path contains a NUL byte")]
    NulByte,

    /// A colon can only appear in a rejected drive prefix.
    #[error("archive path contains a colon")]
    Colon,
}

/// A canonical, root-relative archive path.
///
/// The canonical form is lower-case, uses backslash separators and has no
/// leading separator. Construct one with [`ArchivePath::parse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ArchivePath {
    /// Lower-case, backslash-separated path without a leading separator.
    raw: String,
}

impl ArchivePath {
    /// Normalises `input` into the archive namespace.
    ///
    /// Forward slashes become backslashes, one leading `data\` is removed and
    /// the result is lower-cased. Absolute paths, `.` and `..` segments, empty
    /// segments and NUL bytes are rejected.
    pub fn parse(input: &str) -> Result<Self, PathError> {
        if input.is_empty() {
            return Err(PathError::Empty);
        }

        if input.contains('\0') {
            return Err(PathError::NulByte);
        }

        if input.starts_with(SEPARATOR) || input.starts_with(FOREIGN_SEPARATOR) {
            return Err(PathError::Absolute);
        }

        if has_drive_prefix(input) {
            return Err(PathError::Absolute);
        }

        let folded = input
            .replace(FOREIGN_SEPARATOR, SEPARATOR_TEXT)
            .to_ascii_lowercase();
        let relative = folded.strip_prefix(DATA_PREFIX).unwrap_or(&folded);

        if relative.is_empty() {
            return Err(PathError::Empty);
        }

        let mut segments = Vec::new();

        for segment in relative.split(SEPARATOR) {
            match segment {
                "" => return Err(PathError::EmptySegment),
                "." => return Err(PathError::CurrentDirectory),
                ".." => return Err(PathError::ParentDirectory),
                _ if segment.contains(':') => return Err(PathError::Colon),
                _ => segments.push(segment),
            }
        }

        Ok(Self {
            raw: segments.join(SEPARATOR_TEXT),
        })
    }

    /// Normalises a model path, which records store relative to `Data\Meshes`.
    pub fn model(input: &str) -> Result<Self, PathError> {
        Self::under(MODEL_PREFIX, input)
    }

    /// Normalises a texture path, which records store relative to `Data\Textures`.
    pub fn texture(input: &str) -> Result<Self, PathError> {
        Self::under(TEXTURE_PREFIX, input)
    }

    /// Borrows the lower-case backslash form used for hashing and lookup.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Returns the folder part, or an empty string for a root-level file.
    pub(crate) fn folder(&self) -> &str {
        self.raw
            .rsplit_once(SEPARATOR)
            .map_or("", |(folder, _)| folder)
    }

    /// Returns the last segment; a root-level path returns the whole path.
    pub(crate) fn file_name(&self) -> &str {
        self.raw
            .rsplit_once(SEPARATOR)
            .map_or(self.raw.as_str(), |(_, file)| file)
    }

    /// Returns the containing folder, or `None` for a root-level file.
    pub(crate) fn parent(&self) -> Option<Self> {
        self.raw.rsplit_once(SEPARATOR).map(|(folder, _)| Self {
            raw: folder.to_string(),
        })
    }

    /// Builds a relative OS path with one component per archive segment.
    #[must_use]
    pub fn to_path_buf(&self) -> PathBuf {
        let mut path = PathBuf::new();

        for segment in self.raw.split(SEPARATOR) {
            path.push(segment);
        }

        path
    }

    /// Parses `input` and adds `prefix` unless the canonical form already has it.
    fn under(prefix: &str, input: &str) -> Result<Self, PathError> {
        let path = Self::parse(input)?;

        if path.raw.starts_with(prefix) {
            return Ok(path);
        }

        Self::parse(&format!("{prefix}{}", path.raw))
    }
}

impl fmt::Display for ArchivePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.raw)
    }
}

/// Returns whether `input` starts with a Windows drive prefix.
fn has_drive_prefix(input: &str) -> bool {
    let bytes = input.as_bytes();

    bytes.len() >= DRIVE_PREFIX_LEN
        && bytes[0].is_ascii_alphabetic()
        && bytes[DRIVE_COLON_INDEX] == b':'
}

#[cfg(test)]
mod tests {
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
}
