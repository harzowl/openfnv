//! Message-box text expansion for retail control key entities.

use openfnv_data::GameSettingValue;
use openfnv_world::World;

/// Resolves `&name;` and `&-name;` key entities in one message string.
///
/// Retail messages spell control prompts as entities such as
/// `&-sUActnForward;` or `&sUActnJump;`. String game settings win when the
/// load order defines one; otherwise the default PC bindings supply labels.
pub(crate) fn resolve_message_text(world: &World, text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(normalized.len());
    let mut rest = normalized.as_str();

    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);

        let after = &rest[index + 1..];
        let Some(end) = after.find(';') else {
            out.push_str(&rest[index..]);
            rest = "";

            break;
        };
        let token = &after[..end];
        let name = token.strip_prefix('-').unwrap_or(token);

        if !is_entity_name(name) {
            out.push('&');
            rest = after;

            continue;
        }

        if let Some(label) = entity_label(world, name) {
            out.push_str(&label);
        } else {
            out.push('&');
            out.push_str(token);
            out.push(';');
        }

        rest = &after[end + 1..];
    }

    out.push_str(rest);

    out.trim_end().to_string()
}

/// Returns whether one entity name uses identifier characters only.
fn is_entity_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// Resolves one entity name to its displayed key or device label.
fn entity_label(world: &World, name: &str) -> Option<String> {
    if let Some(GameSettingValue::String { value }) = world.game_setting_value(name)
        && !value.is_empty()
    {
        return Some(value);
    }

    let lower = name.to_ascii_lowercase();

    if let Some(control) = lower.strip_prefix("suactn") {
        return control_label(control).map(str::to_string);
    }

    if let Some(letter) = lower.strip_prefix("skb") {
        return single_letter_label(letter);
    }

    device_label(&lower).map(str::to_string)
}

/// Returns the default PC key label for one control action suffix.
fn control_label(control: &str) -> Option<&'static str> {
    // Default PC bindings from the retail controls documentation and the
    // same keys the host maps for implemented actions.
    match control {
        "forward" => Some("W"),
        "back" => Some("S"),
        "sldleft" => Some("A"),
        "sldright" => Some("D"),
        "jump" => Some("Space"),
        "activate" => Some("E"),
        "grab" => Some("Z"),
        "use" => Some("Left Mouse"),
        "block" => Some("Left Alt"),
        "crouch" => Some("Left Ctrl"),
        "run" => Some("Left Shift"),
        "togglerun" => Some("Caps Lock"),
        "menumode" => Some("Tab"),
        "rdyitem" => Some("R"),
        "togglepov" => Some("F"),
        "vats" => Some("V"),
        "restmenu" => Some("T"),
        "quicksave" => Some("F5"),
        "quickload" => Some("F9"),
        "automove" => Some("Q"),
        _ => None,
    }
}

/// Returns the uppercase letter for one single-character `sKB` entity.
fn single_letter_label(suffix: &str) -> Option<String> {
    (suffix.len() == 1).then(|| suffix.to_ascii_uppercase())
}

/// Returns a label for one mouse or device entity suffix.
fn device_label(name: &str) -> Option<&'static str> {
    match name {
        "sdevicemouse" => Some("Mouse"),
        "smouseleftbutton" => Some("Left Mouse"),
        "smouserightbutton" => Some("Right Mouse"),
        _ => None,
    }
}
