//! Deterministic state trace for the complete retail opening through Goodsprings.

use openfnv_core::FormId;
use openfnv_obscript::DisabledControls;

use crate::{Session, Sex};

/// Ordered JSON-lines trace emitted by one complete opening run.
#[derive(Default)]
pub(super) struct OpeningTrace {
    /// Serialized trace lines in occurrence order.
    lines: Vec<String>,
}

impl OpeningTrace {
    /// Records the initial cell, stage and control state.
    pub(super) fn start(&mut self, session: &Session, cell: FormId) {
        self.lines.push(format!(
            "{{\"event\":\"start\",\"cell\":\"0x{:08x}\",\"stage\":{},\"controls\":{}}}",
            cell.raw(),
            stage_number(session),
            controls_mask(session.disabled_controls()),
        ));
    }

    /// Records one quest-stage/objective/controls transition.
    pub(super) fn stage(&mut self, session: &Session, stage: i32) {
        let objectives = quote_join(&session.displayed_objectives());

        self.lines.push(format!(
            "{{\"event\":\"stage\",\"stage\":{stage},\"hud\":{},\"controls\":{},\"objectives\":[{objectives}]}}",
            session.auto_display_objectives(),
            controls_mask(session.disabled_controls()),
        ));
    }

    /// Records one displayed dialogue response line.
    pub(super) fn dialogue(&mut self, text: &str) {
        self.lines.push(format!(
            "{{\"event\":\"dialogue\",\"text\":{}}}",
            quote(text)
        ));
    }

    /// Records one topic menu and the selected zero-based choice.
    pub(super) fn topics(&mut self, session: &Session, pick: usize) {
        let texts: Vec<String> = session
            .dialogue_topics()
            .iter()
            .map(|choice| choice.text.clone())
            .collect();
        let choices = quote_join(&texts);

        self.lines.push(format!(
            "{{\"event\":\"topics\",\"pick\":{pick},\"choices\":[{choices}]}}"
        ));
    }

    /// Records a non-message character-creation modal screen.
    pub(super) fn modal(&mut self, screen: &str) {
        self.lines.push(format!(
            "{{\"event\":\"modal\",\"screen\":{}}}",
            quote(screen)
        ));
    }

    /// Records a message box title and button labels.
    pub(super) fn message(&mut self, title: &str, buttons: &[String]) {
        let buttons = quote_join(buttons);

        self.lines.push(format!(
            "{{\"event\":\"message\",\"title\":{},\"buttons\":[{buttons}]}}",
            quote(title)
        ));
    }

    /// Records one saved opening checkpoint.
    pub(super) fn save(&mut self, checkpoint: &str, session: &Session, stage: Option<i32>) {
        self.lines.push(format!(
            "{{\"event\":\"save\",\"checkpoint\":{},\"stage\":{},\"cell\":\"0x{:08x}\"}}",
            quote(checkpoint),
            stage.map_or(-1, i32::from),
            session.pose().map_or(0, |pose| pose.cell.raw()),
        ));
    }

    /// Records the final Goodsprings state, character, quests and inventory.
    pub(super) fn finish(&mut self, session: &mut Session) {
        let pose = session.pose();
        let cell_id = pose.map_or(0, |pose| pose.cell.raw());
        let (cell_editor, worldspace) = session.with_world(|world| {
            let Some(handle) = world.cell_by_id(FormId::from_raw(cell_id)) else {
                return (String::new(), 0);
            };
            let Some(cell) = world.cell(handle) else {
                return (String::new(), 0);
            };
            let editor = cell.data().named.editor_id.clone().unwrap_or_default();
            let worldspace = cell
                .worldspace()
                .and_then(|handle| world.form_data(handle))
                .map_or(0, |form| form.id().raw());

            (editor, worldspace)
        });
        let inventory = inventory_counts(session);
        let tags: Vec<String> = session
            .character()
            .tags()
            .iter()
            .map(|skill| format!("{skill:?}"))
            .collect();
        let tags = quote_join(&tags);
        let traits: Vec<String> = session
            .character()
            .traits()
            .iter()
            .map(|form| format!("0x{:08x}", form.raw()))
            .collect();
        let traits = quote_join(&traits);
        let position = pose.map_or((0.0, 0.0, 0.0), |pose| {
            (
                pose.transform.position.x,
                pose.transform.position.y,
                pose.transform.position.z,
            )
        });

        self.lines.push(format!(
            "{{\"event\":\"final\",\"cell\":\"0x{cell_id:08x}\",\"cell_editor\":{},\"worldspace\":\"0x{worldspace:08x}\",\"stage_vcg01\":{},\"stage_vmq01\":{},\"hour\":{:.3},\"hud\":{},\"hardcore\":{},\"name\":{},\"female\":{},\"tags\":[{tags}],\"traits\":[{traits}],\"position\":[{:.2},{:.2},{:.2}],\"inventory\":{inventory}}}",
            quote(&cell_editor),
            session.opening_quest_stage("VCG01").unwrap_or(-1),
            session.opening_quest_stage("VMQ01").unwrap_or(-1),
            session.game_hour().hours(),
            session.auto_display_objectives(),
            session.character().hardcore(),
            quote(session.character().name()),
            matches!(session.character().sex(), Sex::Female),
            position.0,
            position.1,
            position.2,
        ));
    }

    /// Returns the trace as newline-terminated JSON lines.
    pub(super) fn render(&self) -> String {
        let mut rendered = self.lines.join("\n");

        rendered.push('\n');

        rendered
    }
}

/// Formats the opening quest stage for the trace, or `-1` before it starts.
fn stage_number(session: &Session) -> i32 {
    session.opening_quest_stage("VCG01").unwrap_or(-1)
}

/// Packs the disabled-control flags into a stable bit mask.
fn controls_mask(controls: DisabledControls) -> u32 {
    u32::from(controls.movement)
        | (u32::from(controls.pipboy) << 1)
        | (u32::from(controls.fighting) << 2)
        | (u32::from(controls.pov) << 3)
        | (u32::from(controls.looking) << 4)
        | (u32::from(controls.rollover) << 5)
        | (u32::from(controls.sneaking) << 6)
}

/// Counts the deterministic starting inventory stacks by item form.
fn inventory_counts(session: &mut Session) -> String {
    let stacks = session.inventory(FormId::from_raw(0x0000_0014));
    let count = |item: u32| super::checks::item_count(&stacks, item);

    format!(
        "{{\"pipboy\":{},\"pipboy_glove\":{},\"vault_suit\":{},\"courier_note\":{},\"stimpak\":{},\"caps\":{},\"lockpick\":{}}}",
        count(0x0001_5038),
        count(0x0002_5b83),
        count(0x0010_4184),
        count(0x0010_5bcd),
        count(0x0001_5169),
        count(0x0000_000f),
        count(0x0000_000a),
    )
}

/// Quotes one JSON string with stable escaping for control characters.
fn quote(value: &str) -> String {
    let mut out = String::from("\"");

    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            value if (value as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", value as u32));
            }
            value => out.push(value),
        }
    }

    out.push('"');

    out
}

/// Quotes and comma-joins a list of strings.
fn quote_join(items: &[String]) -> String {
    items
        .iter()
        .map(|text| quote(text))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_trace_strings_and_reports_control_bits() {
        assert_eq!(quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(
            controls_mask(DisabledControls {
                movement: true,
                looking: true,
                ..DisabledControls::default()
            }),
            0b1_0001
        );
    }

    #[test]
    fn opening_fixture_covers_start_saves_stages_and_goodsprings_final_state() {
        let fixture = include_str!("../../../tests/fixtures/opening-goodsprings.trace.jsonl");

        assert!(fixture.starts_with("{\"event\":\"start\""));
        assert!(
            fixture
                .lines()
                .any(|line| line.contains("\"checkpoint\":\"autosave\""))
        );
        assert!(
            fixture
                .lines()
                .any(|line| line.contains("\"checkpoint\":\"creation\""))
        );
        assert!(
            fixture
                .lines()
                .any(|line| line.contains("\"checkpoint\":\"exit\""))
        );

        for stage in [55, 60, 80, 110, 200] {
            assert!(
                fixture
                    .lines()
                    .any(|line| line
                        .starts_with(&format!("{{\"event\":\"stage\",\"stage\":{stage},"))),
                "missing stage {stage}"
            );
        }

        assert!(
            fixture
                .lines()
                .any(|line| line.contains("\"cell_editor\":\"Goodsprings\""))
        );
    }
}
