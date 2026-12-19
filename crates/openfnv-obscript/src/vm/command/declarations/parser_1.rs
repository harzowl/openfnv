//! Non-runnable `parser` declarations (part 1).

use crate::ObscriptCommand;

/// Parser keyword 'Begin' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 16,
    name = "Begin",
    docs = "https://geckwiki.com/index.php?search=Begin",
    unimplemented
)]
struct Begin {}

/// Parser keyword 'End' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 17,
    name = "End",
    docs = "https://geckwiki.com/index.php?search=End",
    unimplemented
)]
struct End {}

/// Parser keyword 'Short' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 18,
    name = "Short",
    alias = "int",
    docs = "https://geckwiki.com/index.php?search=Short",
    unimplemented
)]
struct Short {}

/// Parser keyword 'Long' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 19,
    name = "Long",
    docs = "https://geckwiki.com/index.php?search=Long",
    unimplemented
)]
struct Long {}

/// Parser keyword 'Float' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 20,
    name = "Float",
    docs = "https://geckwiki.com/index.php?search=Float",
    unimplemented
)]
struct Float {}

/// Parser keyword 'Set' declaration. Set a global or quest variable.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 21,
    name = "Set",
    description = "Set a global or quest variable.",
    docs = "https://geckwiki.com/index.php?search=Set",
    unimplemented
)]
struct Set {}

/// Parser keyword 'If' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 22,
    name = "If",
    docs = "https://geckwiki.com/index.php?search=If",
    unimplemented
)]
struct If {}

/// Parser keyword 'Else' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 23,
    name = "Else",
    docs = "https://geckwiki.com/index.php?search=Else",
    unimplemented
)]
struct Else {}

/// Parser keyword 'ElseIf' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 24,
    name = "ElseIf",
    docs = "https://geckwiki.com/index.php?search=ElseIf",
    unimplemented
)]
struct ElseIf {}

/// Parser keyword 'EndIf' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 25,
    name = "EndIf",
    docs = "https://geckwiki.com/index.php?search=EndIf",
    unimplemented
)]
struct EndIf {}

/// Parser keyword 'While_DEPRECATED' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 26,
    name = "While_DEPRECATED",
    docs = "https://geckwiki.com/index.php?search=While_DEPRECATED",
    unimplemented
)]
struct WhileDeprecated {}

/// Parser keyword 'EndWhile_DEPRECATED' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 27,
    name = "EndWhile_DEPRECATED",
    docs = "https://geckwiki.com/index.php?search=EndWhile_DEPRECATED",
    unimplemented
)]
struct EndWhileDeprecated {}

/// Parser keyword '.' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 28,
    name = ".",
    docs = "https://geckwiki.com/index.php?search=.",
    unimplemented
)]
struct DotKeyword {}

/// Parser keyword 'ScriptName' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 29,
    name = "ScriptName",
    alias = "scn",
    docs = "https://geckwiki.com/index.php?search=ScriptName",
    unimplemented
)]
struct ScriptName {}

/// Parser keyword 'Return' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 30,
    name = "Return",
    docs = "https://geckwiki.com/index.php?search=Return",
    unimplemented
)]
struct Return {}

/// Parser keyword 'Reference' declaration.
#[derive(Debug, ObscriptCommand)]
#[command(
    parser,
    opcode = 31,
    name = "Reference",
    alias = "ref",
    docs = "https://geckwiki.com/index.php?search=Reference",
    unimplemented
)]
struct Reference {}
