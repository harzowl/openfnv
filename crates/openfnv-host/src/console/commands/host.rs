//! Host implementation of console-only command operations.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, GlobalKind, Item, ItemKind, RecordKind};
use openfnv_obscript::{ConsoleHost, ConsoleOutcome, InventoryStack};
use openfnv_render::RenderSettings;
use openfnv_settings::LegacySettingChange;
use openfnv_world::{GameSettingChange, World};

use crate::{DataDirectory, SessionHost};

/// Header printed before the global-variable fallback listing.
const GLOBAL_HEADER: &str = "--- Global Variables -----------------------------";

/// Borrowed host resources for executing console-only definitions.
pub(super) struct HostConsole<'a> {
    /// Session host receiving state changes.
    host: &'a mut SessionHost,

    /// Data directory for save commands.
    data: Option<&'a DataDirectory>,

    /// Live settings view for original INI-name commands.
    settings: Option<&'a mut RenderSettings>,
}

impl<'a> HostConsole<'a> {
    /// Builds a console host over the borrowed command resources.
    pub(super) fn new(
        host: &'a mut SessionHost,
        data: Option<&'a DataDirectory>,
        settings: Option<&'a mut RenderSettings>,
    ) -> Self {
        Self {
            host,
            data,
            settings,
        }
    }

    /// Returns the loaded worldspace form for a query, when present.
    fn resolve_worldspace(&self, query: &str) -> Option<FormId> {
        let session = self.host.session.as_ref()?;

        session.with_world(|world| {
            let id = world.form_by_query(query)?;
            let handle = world.form(id)?;
            let form = world.form_data(handle)?;

            (form.kind() == RecordKind::Worldspace).then_some(id)
        })
    }
}

impl ConsoleHost for HostConsole<'_> {
    fn center_on_cell(&mut self, name: &str) -> bool {
        self.host
            .session
            .as_mut()
            .is_some_and(|session| session.center_on_cell(name))
    }

    fn center_on_exterior(&mut self, x: i32, y: i32) -> bool {
        self.host
            .session
            .as_mut()
            .is_some_and(|session| session.center_on_exterior(x, y))
    }

    fn center_on_world(&mut self, worldspace: &str, x: i32, y: i32) -> bool {
        let Some(form) = self.resolve_worldspace(worldspace) else {
            return false;
        };

        self.host
            .session
            .as_mut()
            .is_some_and(|session| session.center_on_world(form, x, y))
    }

    fn set_selected_reference(&mut self, reference: Option<FormId>) {
        self.host.set_selected_reference(reference);
    }

    fn selected_reference(&self) -> Option<FormId> {
        self.host.selected_reference()
    }

    fn delete_reference(&mut self, reference: FormId) -> bool {
        let deleted = self.host.session.as_mut().is_some_and(|session| {
            session.with_world_mut(|world| world.delete_reference(reference))
        });

        if deleted && self.host.selected_reference() == Some(reference) {
            self.host.set_selected_reference(None);
        }

        deleted
    }

    fn toggle_flying(&mut self) {
        if let Some(session) = self.host.session.as_mut() {
            let next = !session.is_flying();
            session.set_flying(next);
        }
    }

    fn help_lines(&mut self, query: &str) -> Vec<String> {
        super::help::lines(self.host, query)
    }

    fn show_vars(&mut self, owner: FormId) -> Vec<String> {
        let Some(game) = self.host.session.as_mut() else {
            return Vec::new();
        };
        let locals = game.show_vars(owner);

        if locals.has_scripts() {
            return locals.lines();
        }

        let globals: Vec<(FormId, Option<String>, GlobalKind, f32)> = game.with_world(|world| {
            world
                .global_records()
                .filter_map(|entry| {
                    let form = world.form_data(entry.handle)?.id();

                    Some((
                        form,
                        entry.global.editor_id.clone(),
                        entry.global.kind,
                        entry.global.value,
                    ))
                })
                .collect()
        });
        let mut lines = Vec::new();

        if !globals.is_empty() {
            lines.push(GLOBAL_HEADER.to_string());
        }

        for (form, name, kind, value) in globals {
            let value = game.global_override(form).unwrap_or(value);
            let Some(text) = kind.display_text(value) else {
                continue;
            };

            lines.push(format!("{} = {text}", name.as_deref().unwrap_or_default()));
        }

        lines
    }

    fn toggle_scripts(&mut self) -> Option<bool> {
        self.host
            .session
            .as_mut()
            .map(openfnv_game::Session::toggle_script_processing)
    }

    fn inventory_lines(&mut self, owner: FormId) -> Vec<String> {
        let Some(session) = self.host.session.as_mut() else {
            return Vec::new();
        };
        let stacks = session.inventory(owner);

        if stacks.is_empty() {
            return Vec::new();
        }

        session.with_world(|world| {
            let name = holder_name(world, owner);
            let mut lines = vec![format!(
                "{name} ({:08X}) has {} items:",
                owner.raw(),
                stacks.len()
            )];

            for stack in &stacks {
                lines.extend(item_lines(world, stack));
            }

            lines
        })
    }

    fn save_game(&mut self, name: Option<&str>) -> ConsoleOutcome {
        super::save::run_save(name, self.host, self.data)
    }

    fn load_game(&mut self, name: Option<&str>) -> ConsoleOutcome {
        super::save::run_load(self.host, name, self.data)
    }

    fn set_game_setting(&mut self, name: &str, value: &str) -> ConsoleOutcome {
        let Some(session) = self.host.session.as_mut() else {
            return ConsoleOutcome::done();
        };
        let change = session.with_world_mut(|world| world.assign_game_setting(name, value));

        match change {
            GameSettingChange::Updated { editor_id, value } => ConsoleOutcome::ok(vec![format!(
                "GameSetting {editor_id} >> {}",
                value.display_text()
            )]),
            GameSettingChange::NotFound => {
                ConsoleOutcome::failed(vec![format!("GameSetting {name} >> NOT FOUND")])
            }
            GameSettingChange::Unsupported => {
                ConsoleOutcome::error(format!("Unsupported game setting: {name}"))
            }
        }
    }

    fn set_ini_setting(&mut self, name: &str, value: &str) -> ConsoleOutcome {
        let Some(settings) = self.settings.as_deref_mut() else {
            return ConsoleOutcome::error("Settings unavailable.");
        };

        match settings.settings_mut().set_legacy_value(name, value) {
            LegacySettingChange::Updated { value } => {
                settings_changed(ConsoleOutcome::ok(vec![format!(
                    "INISetting {name} >> {}",
                    value.display_text()
                )]))
            }
            LegacySettingChange::NotFound => {
                ConsoleOutcome::failed(vec![format!("INISetting {name} >> NOT FOUND")])
            }
            LegacySettingChange::Unsupported => {
                ConsoleOutcome::error(format!("Invalid setting value for {name}."))
            }
        }
    }

    fn get_ini_setting(&mut self, name: &str) -> ConsoleOutcome {
        let Some(settings) = self.settings.as_deref() else {
            return ConsoleOutcome::error("Settings unavailable.");
        };

        match settings.settings().legacy_value(name) {
            Some(value) => ConsoleOutcome::ok(vec![format!(
                "INISetting {name} >> {}",
                value.display_text()
            )]),
            None => ConsoleOutcome::failed(vec![format!("INISetting {name} >> NOT FOUND")]),
        }
    }

    fn refresh_ini(&mut self) -> ConsoleOutcome {
        let Some(settings) = self.settings.as_deref_mut() else {
            return ConsoleOutcome::error("Settings unavailable.");
        };

        settings.refresh_settings();

        settings_changed(ConsoleOutcome::done())
    }

    fn save_ini(&mut self) -> ConsoleOutcome {
        let Some(settings) = self.settings.as_deref_mut() else {
            return ConsoleOutcome::error("Settings unavailable.");
        };

        settings.save_settings();

        settings_changed(ConsoleOutcome::done())
    }

    fn toggle_invulnerable(&mut self) -> Option<bool> {
        let session = self.host.session.as_mut()?;

        session
            .edit_actors(|host| host.toggle_invulnerable())
            .and_then(Result::ok)
    }

    fn actor_value_info(&mut self, target: FormId, value: ActorValue) -> ConsoleOutcome {
        let Some(session) = self.host.session.as_mut() else {
            return ConsoleOutcome::done();
        };
        let current = session
            .edit_actors(|host| host.actor_value(target, value))
            .unwrap_or(Err(openfnv_obscript::ScriptError::MissingReference));
        let permanent = session
            .edit_actors(|host| host.permanent_actor_value(target, value))
            .unwrap_or(Err(openfnv_obscript::ScriptError::MissingReference));
        let base = session
            .edit_actors(|host| host.base_actor_value(target, value))
            .unwrap_or(Err(openfnv_obscript::ScriptError::MissingReference));
        let (Ok(current), Ok(permanent), Ok(base)) = (current, permanent, base) else {
            return ConsoleOutcome::error("Unknown reference.");
        };

        ConsoleOutcome::ok(vec![
            format!("{} on {:08X}", value.label(), target.raw()),
            format!("Current Value: {current:.2}"),
            format!("Computed Base: {base:.2}"),
            format!("Permanent: {permanent:.2}"),
            format!("Damage: {:.2}", (permanent - current).max(0.0)),
        ])
    }
}

/// Returns the display name for an inventory holder.
fn holder_name(world: &World, owner: FormId) -> String {
    if owner == FormId::from_raw(0x0000_0014) {
        return "Player".to_string();
    }

    let Some(handle) = world.form(owner) else {
        return "Unknown".to_string();
    };
    let reference = world
        .reference_by_form(handle)
        .and_then(|handle| world.reference(handle));
    let base = reference.map_or(owner, |reference| reference.data().base);

    if let Some(name) = world.item_by_form(base).and_then(item_label) {
        return name;
    }

    reference
        .and_then(|reference| preferred_name(None, reference.data().editor_id.as_deref()))
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Returns a preferred display name between a form's name and editor ID.
fn preferred_name(name: Option<&str>, editor_id: Option<&str>) -> Option<String> {
    nonempty(name)
        .or_else(|| nonempty(editor_id))
        .map(str::to_owned)
}

/// Returns an item's display name or editor ID when present.
fn item_label(item: &Item) -> Option<String> {
    preferred_name(item.name.as_deref(), item.editor_id.as_deref())
}

/// Returns the first non-empty string.
fn nonempty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

/// Formats one inventory stack and its supplemental biped model list lines.
fn item_lines(world: &World, stack: &InventoryStack) -> Vec<String> {
    let Some(item) = world.item_by_form(stack.item) else {
        return Vec::new();
    };
    let mut lines = vec![item_line(item, stack)];

    if let Some(list) = item.biped_model_list {
        append_biped_model_lines(world, list, &mut lines);
    }

    lines
}

/// Formats one item stack line from its loaded item record.
fn item_line(item: &Item, stack: &InventoryStack) -> String {
    let name = nonempty(item.name.as_deref())
        .or_else(|| nonempty(item.editor_id.as_deref()))
        .unwrap_or("Unknown");
    let raw = stack.item.raw();
    let worn = if stack.equipped { " - Worn" } else { "" };

    match item.kind {
        ItemKind::Weapon | ItemKind::Armor => {
            let suffix = if item.kind == ItemKind::Weapon && item.non_playable {
                " [CANNOT EQUIP]"
            } else {
                ""
            };

            conditioned_line(item, name, raw, stack, worn, suffix)
        }
        _ => format!("{} - {name} ({raw:08X}){worn}", stack.count),
    }
}

/// Appends a `BIPL` form list line and each child form line.
fn append_biped_model_lines(world: &World, form: FormId, lines: &mut Vec<String>) {
    let Some(list) = world.form_list_by_form(form) else {
        return;
    };
    let name = nonempty(list.editor_id.as_deref()).unwrap_or("Unknown");
    lines.push(format!("  {name} ({:08X})", form.raw()));

    for child in &list.forms {
        lines.push(format!(
            "    {} ({:08X})",
            form_name(world, *child),
            child.raw()
        ));
    }
}

/// Returns a display name for one form in a biped model list.
fn form_name(world: &World, form: FormId) -> String {
    let named = world
        .item_by_form(form)
        .and_then(item_label)
        .or_else(|| {
            let addon = world.armor_addon_by_form(form)?;

            preferred_name(addon.name.as_deref(), addon.editor_id.as_deref())
        })
        .or_else(|| {
            let list = world.form_list_by_form(form)?;

            preferred_name(None, list.editor_id.as_deref())
        })
        .or_else(|| {
            let actor = world.actor_base_by_form(form)?;

            preferred_name(
                actor.identity.name.as_deref(),
                actor.identity.editor_id.as_deref(),
            )
        })
        .or_else(|| {
            let static_data = world
                .form(form)
                .and_then(|handle| world.static_data(handle))?;

            preferred_name(None, static_data.editor_id.as_deref())
        });

    named.unwrap_or_else(|| "Unknown".to_string())
}

/// Formats a weapon or armor line with condition and trailing flags.
fn conditioned_line(
    item: &Item,
    name: &str,
    raw: u32,
    stack: &InventoryStack,
    worn: &str,
    suffix: &str,
) -> String {
    let ConditionPair { current, percent } = condition_pair(item, stack);

    format!(
        "{} - {name} ({raw:08X}) ({current:.0},{percent:.2}%){worn}{suffix}",
        stack.count
    )
}

/// Item health and condition percentage derived from one inventory stack.
struct ConditionPair {
    /// Remaining item health after applying the stack condition fraction.
    current: f64,

    /// Stack condition expressed as a percentage from zero to one hundred.
    percent: f64,
}

/// Returns current health and condition percentage for an item stack.
fn condition_pair(item: &Item, stack: &InventoryStack) -> ConditionPair {
    let condition = f64::from(stack.condition.max(0.0));

    ConditionPair {
        current: f64::from(item.health) * condition,
        percent: condition * 100.0,
    }
}

/// Marks an outcome as having changed the live settings.
fn settings_changed(mut outcome: ConsoleOutcome) -> ConsoleOutcome {
    outcome.settings_changed = true;

    outcome
}
