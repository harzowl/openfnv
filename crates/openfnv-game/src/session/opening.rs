//! Opening scene trigger volumes, activations and staged conversation starts.

use openfnv_core::{FormId, Position};
use openfnv_world::World;

use super::Session;
use super::dialogue::PendingDialogue;

/// Player reference form used by script dialogue and activation events.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

// Trigger and interaction radii in game units. Activator bounds are not
// decoded yet, so opening triggers use fixed radii around their placed
// references until the real trigger bounds are read.
// TODO(#529): replace these stand-in trigger radii with decoded activator bounds.

/// Interaction radius around the couch trigger reference.
const COUCH_RADIUS: f32 = 190.0;

/// Interaction radius around the Vig-o-matic tester reference.
const VIGOR_RADIUS: f32 = 220.0;

/// Interaction radius around the house exit trigger reference.
const EXIT_RADIUS: f32 = 320.0;

/// Resolved opening actor, furniture and interaction references.
#[derive(Debug, Clone, Copy)]
struct OpeningActors {
    /// Doc Mitchell's placed actor reference.
    doc: Option<FormId>,

    /// Couch furniture reference used after the SPECIAL test.
    couch: Option<FormId>,

    /// Chair furniture reference used during the outro.
    chair: Option<FormId>,

    /// Vig-o-matic test device reference.
    vigor_tester: Option<FormId>,

    /// Interior door leading into Goodsprings.
    door: Option<FormId>,
}

/// Resolved opening trigger volumes.
#[derive(Debug, Clone, Copy)]
struct OpeningTriggers {
    /// Trigger volume around the couch.
    couch_trigger: Option<FormId>,

    /// Trigger volume around the chair.
    chair_trigger: Option<FormId>,

    /// Trigger volume around the Vig-o-matic tester.
    vigor_trigger: Option<FormId>,

    /// Trigger volume at the house exit.
    exit_trigger: Option<FormId>,
}

/// Resolved opening scene references used by triggers and interactions.
#[derive(Debug, Clone, Copy)]
struct OpeningRefs {
    /// Actor, furniture and interaction references.
    actors: OpeningActors,

    /// Opening trigger volumes.
    triggers: OpeningTriggers,
}

impl Session {
    /// Runs one reference event block with script side effects applied.
    pub(crate) fn run_reference_block(
        &mut self,
        reference: FormId,
        block_id: i16,
        action: Option<FormId>,
    ) -> bool {
        let found = self.run_reference_block_raw(reference, block_id, action);
        self.apply_script_results();

        found
    }

    /// Runs one reference event block without draining the resulting actions.
    pub(crate) fn run_reference_block_raw(
        &mut self,
        reference: FormId,
        block_id: i16,
        action: Option<FormId>,
    ) -> bool {
        let Some(view) = self.script_view() else {
            return false;
        };
        let mut guard = super::lock_world(&self.world_state.world);

        self.script
            .run_reference_event_with_action(&mut guard, &view, reference, block_id, action)
    }

    /// Returns the opening reference form IDs resolved from the loaded cell.
    fn opening_refs(&self) -> OpeningRefs {
        self.with_world(|world| OpeningRefs {
            actors: OpeningActors {
                doc: world.reference_by_editor_id("DocMitchellREF"),
                couch: world.reference_by_editor_id("DocMitchellCouchREF"),
                chair: world.reference_by_editor_id("DocMitchellChairREF"),
                vigor_tester: world.reference_by_editor_id("VCG01VigorTesterREF"),
                door: world.reference_by_editor_id("GSDocMitchellHouseIntDoorREF"),
            },
            triggers: OpeningTriggers {
                couch_trigger: reference_by_base_editor(world, "VCG01DocMitchellCouchTrigger"),
                chair_trigger: reference_by_base_editor(world, "VCG01DocMitchellChairTrigger"),
                vigor_trigger: reference_by_base_editor(world, "VCG01VigorTesterTrigger"),
                exit_trigger: reference_by_base_editor(world, "GSDocMitchellExitTrigger"),
            },
        })
    }

    /// Returns the player feet position from the current script view.
    fn player_feet(&self) -> Option<Position> {
        self.script_view().map(|view| view.feet)
    }

    /// Checks opening trigger volumes and dispatches enter/trigger events.
    pub(crate) fn update_opening_triggers(&mut self) {
        let refs = self.opening_refs();
        let Some(player) = self.player_feet() else {
            return;
        };

        self.update_couch_and_chair(&refs, player);
        self.update_proximity_trigger(refs.triggers.vigor_trigger, player, VIGOR_RADIUS);
        self.update_proximity_trigger(refs.triggers.exit_trigger, player, EXIT_RADIUS);
        self.maybe_start_outro_conversation(&refs);
    }

    /// Runs the couch and chair trigger scripts and updates their furniture state.
    fn update_couch_and_chair(&mut self, refs: &OpeningRefs, player: Position) {
        let stage = self.opening_quest_stage("VCG01").unwrap_or(0);

        if stage >= 80
            && let (Some(doc), Some(chair)) = (refs.actors.doc, refs.actors.chair)
        {
            self.with_script_world(|script, _world, _view| {
                script.set_furniture_ref(doc, Some(chair));
            });

            if let Some(chair_trigger) = refs.triggers.chair_trigger {
                self.run_reference_block(chair_trigger, 24, refs.actors.doc);
            }
        }

        let Some(couch_trigger) = refs.triggers.couch_trigger else {
            return;
        };
        let Some(trigger_pos) = self.reference_position(couch_trigger) else {
            return;
        };
        let inside = planar_distance(player, trigger_pos) <= COUCH_RADIUS;

        if inside {
            if let Some(couch) = refs.actors.couch {
                self.with_script_world(|script, _world, _view| {
                    script.set_furniture_ref(PLAYER_REFERENCE, Some(couch));
                });
            }

            self.run_reference_block(couch_trigger, 24, Some(PLAYER_REFERENCE));
        } else {
            let had_furniture = self
                .script
                .current_furniture_ref(PLAYER_REFERENCE)
                .is_some();

            if had_furniture {
                self.with_script_world(|script, _world, _view| {
                    script.set_furniture_ref(PLAYER_REFERENCE, None);
                });
            }
        }
    }

    /// Fires OnTriggerEnter and OnTriggerLeave for one proximity trigger volume.
    fn update_proximity_trigger(&mut self, trigger: Option<FormId>, player: Position, radius: f32) {
        let Some(trigger) = trigger else {
            return;
        };
        let Some(position) = self.reference_position(trigger) else {
            return;
        };
        let inside = planar_distance(player, position) <= radius;
        let was_inside = self.persistence.opening_triggers.contains(&trigger);

        if inside && !was_inside {
            self.persistence.opening_triggers.insert(trigger);
            self.run_reference_block(trigger, 26, Some(PLAYER_REFERENCE));
        } else if !inside && was_inside {
            self.persistence.opening_triggers.remove(&trigger);
            self.run_reference_block(trigger, 27, Some(PLAYER_REFERENCE));
        }
    }

    /// Starts the farewell conversation once the exit trigger reaches stage 115.
    fn maybe_start_outro_conversation(&mut self, refs: &OpeningRefs) {
        if self.flags.exit_conversation_started {
            return;
        }

        if self.opening_quest_stage("VCG01") != Some(115) {
            return;
        }

        if self.dialogue.active.is_some() || !self.dialogue.topics.is_empty() {
            return;
        }

        let Some(doc) = refs.actors.doc else {
            return;
        };

        self.flags.exit_conversation_started = true;
        self.enqueue_dialogue_request(PendingDialogue::StartConversation {
            speaker: doc,
            target: Some(PLAYER_REFERENCE),
            topic: None,
        });
        self.drain_script_actions();
    }

    /// Resolves a quest form by editor ID.
    fn opening_quest_form(&self, editor_id: &str) -> Option<FormId> {
        self.with_world(|world| {
            world.quests().find_map(|entry| {
                (entry.quest.editor_id.as_deref() == Some(editor_id))
                    .then(|| world.form_data(entry.handle).map(|form| form.id()))
                    .flatten()
            })
        })
    }

    /// Returns one quest stage by editor ID.
    #[must_use]
    pub fn opening_quest_stage(&self, editor_id: &str) -> Option<i32> {
        let quest = self.opening_quest_form(editor_id)?;

        self.script.quest_stage(quest)
    }

    /// Returns a reference's effective world position from script overrides or records.
    fn reference_position(&self, reference: FormId) -> Option<Position> {
        self.with_world(|world| {
            if let Some(transform) = self.script.reference_transform_override(reference) {
                return Some(transform.position);
            }

            world
                .reference_transform(reference)
                .map(|transform| transform.position)
        })
    }

    /// Activates the best opening interaction target under the player's reach.
    pub(crate) fn activate_opening_reference(&mut self) -> bool {
        let refs = self.opening_refs();
        let Some(player) = self.player_feet() else {
            return false;
        };

        let candidates = [
            (refs.actors.vigor_tester, 220.0),
            (refs.actors.doc, 220.0),
            (refs.actors.door, 320.0),
        ];
        let mut best: Option<(FormId, f32)> = None;

        for (candidate, radius) in candidates {
            let Some(reference) = candidate else {
                continue;
            };
            let Some(position) = self.reference_position(reference) else {
                continue;
            };
            let distance = planar_distance(player, position);

            if distance > radius {
                continue;
            }

            if best.is_none_or(|(_, best_distance)| distance < best_distance) {
                best = Some((reference, distance));
            }
        }

        let Some((reference, _)) = best else {
            return false;
        };

        self.run_reference_block(reference, 2, Some(PLAYER_REFERENCE))
    }

    /// Handles an Activate command queued by a script.
    pub(crate) fn activate_script_reference(
        &mut self,
        reference: FormId,
        activator: FormId,
    ) -> bool {
        let teleport = self.with_world(|world| {
            if let Some(handle) = world
                .form(reference)
                .and_then(|form| world.reference_by_form(form))
            {
                world
                    .reference(handle)
                    .and_then(|entry| entry.data().teleport)
            } else {
                None
            }
        });

        if let Some(teleport) = teleport {
            return self.teleport(teleport);
        }

        self.run_reference_block_raw(reference, 2, Some(activator))
    }
}

/// Finds the first loaded reference whose base static editor ID matches.
fn reference_by_base_editor(world: &World, editor_id: &str) -> Option<FormId> {
    world.references().find_map(|entry| {
        let reference = entry.reference;
        let base = reference.base();
        let static_data = world.static_data(base)?;

        if static_data.editor_id.as_deref() != Some(editor_id) {
            return None;
        }

        world.form_data(reference.form()).map(|form| form.id())
    })
}

/// Returns the horizontal distance between two positions.
fn planar_distance(left: Position, right: Position) -> f32 {
    let dx = left.x - right.x;
    let dy = left.y - right.y;

    (dx * dx + dy * dy).sqrt()
}

impl Session {
    /// Returns the world position of a named opening reference for tests and triggers.
    #[must_use]
    pub fn opening_reference_position(&self, editor_id: &str) -> Option<Position> {
        let form = self.with_world(|world| {
            world.reference_by_editor_id(editor_id).or_else(|| {
                let base_editor = match editor_id {
                    "VCG01DocMitchellCouchTriggerREF?" => Some("VCG01DocMitchellCouchTrigger"),
                    _ => None,
                };

                base_editor.and_then(|name| reference_by_base_editor(world, name))
            })
        })?;

        self.reference_position(form)
    }
}

impl Session {
    /// Returns one quest local variable by editor ID and compiler variable ID.
    #[must_use]
    pub fn opening_quest_variable(&self, editor_id: &str, id: u16) -> Option<f64> {
        let quest = self.opening_quest_form(editor_id)?;

        Some(self.script.quest_variable(quest, id))
    }
}

impl Session {
    /// Returns one dialogue topic form by editor ID for opening scripts and tests.
    #[must_use]
    pub fn opening_dialogue_topic(&self, editor_id: &str) -> Option<FormId> {
        self.with_world(|world| world.dialogue_topic_form_by_editor_id(editor_id))
    }

    /// Counts loaded responses under one dialogue topic.
    #[must_use]
    pub fn opening_dialogue_info_count(&self, topic: FormId) -> usize {
        self.with_world(|world| world.dialogue_topic_infos(topic).len())
    }
}

impl Session {
    /// Returns whether the opening HUD shows active quest objectives.
    #[must_use]
    pub fn auto_display_objectives(&self) -> bool {
        self.script.auto_display_objectives()
    }

    /// Returns the currently displayed, incomplete quest objective texts.
    #[must_use]
    pub fn displayed_objectives(&self) -> Vec<String> {
        self.with_world(|world| {
            let mut rows = Vec::new();

            for entry in world.quests() {
                let Some(quest_id) = world.form_data(entry.handle).map(|form| form.id()) else {
                    continue;
                };

                for objective in &entry.quest.objectives {
                    let displayed = self.script.objective_displayed(quest_id, objective.index);
                    let completed = self.script.objective_completed(quest_id, objective.index);

                    if displayed
                        && !completed
                        && let Some(text) = objective.text.as_ref()
                    {
                        rows.push(text.trim().to_string());
                    }
                }
            }

            rows
        })
    }
}
