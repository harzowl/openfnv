//! Comment and attribute spacing rules.

/// Returns line numbers and messages for spacing failures.
pub(crate) fn failures(text: &str) -> Vec<(usize, &'static str)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut failures = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        let Some(previous) = index.checked_sub(1).and_then(|i| lines.get(i)) else {
            continue;
        };
        let trimmed = line.trim_start();
        let previous_trimmed = previous.trim_end();

        if trimmed.starts_with("///") || trimmed.starts_with("#[") {
            let opened_here = previous_trimmed.ends_with('{')
                || previous_trimmed.ends_with('(')
                || previous_trimmed.ends_with('[');
            let same_block = previous.trim().is_empty()
                || previous.trim_start().starts_with("///")
                || previous.trim_start().starts_with("//!")
                || previous.trim_start().starts_with("#[")
                || previous.trim_start().starts_with("#![")
                || opened_here;

            if !same_block {
                failures.push((
                    index + 1,
                    "put a blank line before this doc comment or attribute",
                ));
            }
        } else if trimmed.starts_with("//")
            && !trimmed.starts_with("//!")
            && (previous_trimmed.ends_with(';') || previous_trimmed.ends_with('}'))
        {
            failures.push((index + 1, "put a blank line before this comment"));
        }
    }

    failures
}
