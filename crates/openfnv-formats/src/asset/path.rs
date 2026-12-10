use std::fmt;
use std::path::PathBuf;

/// Separator used by the virtual asset namespace.
const PATH_SEPARATOR: char = '\\';

/// String form of [`PATH_SEPARATOR`] for joins and replacements.
const PATH_SEPARATOR_TEXT: &str = "\\";

/// Alternative separator accepted from callers and folded to [`PATH_SEPARATOR`].
const FOREIGN_SEPARATOR: char = '/';

/// Prefix removed once so callers can pass paths rooted at the data directory.
const DATA_PREFIX: &str = "data\\";

/// Directory that ESM `MODL` paths are relative to.
const MODEL_PREFIX: &str = "meshes\\";

/// Directory that `TXST` texture paths are relative to.
const TEXTURE_PREFIX: &str = "textures\\";

/// A drive letter is two characters, for example `C:`.
const DRIVE_PREFIX_LEN: usize = 2;

/// Index of the colon in a drive prefix.
const DRIVE_PREFIX_COLON_INDEX: usize = 1;

/// ASCII range check for the drive letter.
const DRIVE_PREFIX_LETTER: usize = 0;

/// Why an input could not become a canonical [`AssetPath`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    /// The input was empty after normalisation.
    #[error("asset path is empty")]
    Empty,

    /// The input started with a separator or a drive prefix.
    #[error("asset path is absolute")]
    Absolute,

    /// A parent-directory segment would escape the data directory.
    #[error("asset path contains a parent-directory segment")]
    ParentDirectory,

    /// A current-directory segment is not canonical.
    #[error("asset path contains a current-directory segment")]
    CurrentDirectory,

    /// Two separators produced an empty segment.
    #[error("asset path contains an empty segment")]
    EmptySegment,

    /// The input contained a NUL byte.
    #[error("asset path contains a NUL byte")]
    NulByte,

    /// A colon can only appear in a rejected drive prefix.
    #[error("asset path contains a colon")]
    Colon,
}

/// A canonical, root-relative asset path.
///
/// The canonical form is lower-case, uses backslash separators, and is relative
/// to the game's `Data` directory. Construct one with [`AssetPath::parse`] and
/// never re-derive the form at a call site.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssetPath {
    /// Lower-case, backslash-separated path without a leading separator.
    raw: String,
}

impl AssetPath {
    /// Normalises `input` into the canonical asset namespace.
    ///
    /// Forward slashes become backslashes, one leading `data\` is removed, and
    /// the result is lower-cased. Absolute paths, `.` and `..` segments, empty
    /// segments, and NUL bytes are rejected.
    pub fn parse(input: &str) -> Result<Self, PathError> {
        if input.is_empty() {
            return Err(PathError::Empty);
        }

        if input.contains('\0') {
            return Err(PathError::NulByte);
        }

        if input.starts_with(PATH_SEPARATOR) || input.starts_with(FOREIGN_SEPARATOR) {
            return Err(PathError::Absolute);
        }

        if has_drive_prefix(input) {
            return Err(PathError::Absolute);
        }

        let folded = input
            .replace(FOREIGN_SEPARATOR, PATH_SEPARATOR_TEXT)
            .to_ascii_lowercase();
        let relative = folded.strip_prefix(DATA_PREFIX).unwrap_or(&folded);

        if relative.is_empty() {
            return Err(PathError::Empty);
        }

        let mut segments = Vec::new();

        for segment in relative.split(PATH_SEPARATOR) {
            match segment {
                "" => return Err(PathError::EmptySegment),
                "." => return Err(PathError::CurrentDirectory),
                ".." => return Err(PathError::ParentDirectory),
                _ if segment.contains(':') => return Err(PathError::Colon),
                _ => segments.push(segment),
            }
        }

        Ok(Self {
            raw: segments.join(PATH_SEPARATOR_TEXT),
        })
    }

    /// Normalises a static model path, which ESM `MODL` fields store relative
    /// to `Data\Meshes`.
    ///
    /// Paths that already start with `meshes\` are accepted unchanged, so the
    /// same helper works for mixed data.
    pub fn model(input: &str) -> Result<Self, PathError> {
        Self::under(MODEL_PREFIX, input)
    }

    /// Normalises a texture path, which `TXST` fields store relative to
    /// `Data\Textures`.
    ///
    /// NIF texture properties may already include the prefix; both forms
    /// normalise to the same canonical path.
    pub fn texture(input: &str) -> Result<Self, PathError> {
        Self::under(TEXTURE_PREFIX, input)
    }

    /// Returns the canonical path as a string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Returns the folder part, or an empty string for a root-level file.
    pub(crate) fn folder(&self) -> &str {
        self.raw
            .rsplit_once(PATH_SEPARATOR)
            .map_or("", |(folder, _)| folder)
    }

    /// Returns the file part of the path.
    pub(crate) fn file_name(&self) -> &str {
        self.raw
            .rsplit_once(PATH_SEPARATOR)
            .map_or(self.raw.as_str(), |(_, file)| file)
    }

    /// Returns the containing folder, or `None` for a root-level file.
    pub(crate) fn parent(&self) -> Option<Self> {
        self.raw
            .rsplit_once(PATH_SEPARATOR)
            .map(|(folder, _)| Self {
                raw: folder.to_string(),
            })
    }

    /// Parses `input` and adds `prefix` unless the canonical form already has
    /// it.
    fn under(prefix: &str, input: &str) -> Result<Self, PathError> {
        let path = Self::parse(input)?;

        if path.raw.starts_with(prefix) {
            return Ok(path);
        }

        Self::parse(&format!("{prefix}{}", path.raw))
    }

    /// Converts the canonical path to an operating-system path.
    #[must_use]
    pub fn to_path_buf(&self) -> PathBuf {
        let mut path = PathBuf::new();

        for segment in self.raw.split(PATH_SEPARATOR) {
            path.push(segment);
        }

        path
    }
}

impl fmt::Display for AssetPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.raw)
    }
}

impl AsRef<str> for AssetPath {
    fn as_ref(&self) -> &str {
        &self.raw
    }
}

impl std::str::FromStr for AssetPath {
    type Err = PathError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

fn has_drive_prefix(input: &str) -> bool {
    let bytes = input.as_bytes();

    bytes.len() >= DRIVE_PREFIX_LEN
        && bytes[DRIVE_PREFIX_LETTER].is_ascii_alphabetic()
        && bytes[DRIVE_PREFIX_COLON_INDEX] == b':'
}
