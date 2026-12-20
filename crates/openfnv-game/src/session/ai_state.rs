//! Save snapshot conversion for actor AI package and presentation state.

use openfnv_core::FormId;

use super::Session;
use super::ai::{ActorAiState, AiState};

/// Serializable snapshot of one actor's AI presentation state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActorAiSnapshot {
    /// Actor reference owning the state.
    pub(crate) actor: FormId,

    /// Script-assigned package.
    pub(crate) script_package: Option<FormId>,

    /// Selected package.
    pub(crate) package: Option<FormId>,

    /// Selected idle form.
    pub(crate) idle: Option<FormId>,

    /// Reference target selected by `LookAt` until `StopLook`.
    pub(crate) look_target: Option<FormId>,
}

impl Session {
    /// Captures every actor's AI package, idle and look state for saving.
    pub(crate) fn ai_snapshot(&self) -> Vec<ActorAiSnapshot> {
        self.ai
            .actors
            .iter()
            .map(|(actor, state)| ActorAiSnapshot {
                actor: *actor,
                script_package: state.script_package,
                package: state.package,
                idle: state.idle,
                look_target: state.look_target,
            })
            .collect()
    }

    /// Restores actor AI state from a save and recomputes package destinations.
    pub(crate) fn restore_ai_snapshot(&mut self, saved: &[ActorAiSnapshot]) {
        self.ai = AiState::default();

        for entry in saved {
            let package_data = entry.package.and_then(|package| {
                self.with_world(|world| world.package_by_form(package).cloned())
            });
            let (target, target_yaw) = package_data.as_ref().map_or((None, None), |package| {
                self.resolve_package_destination(entry.actor, package)
            });
            self.ai.actors.insert(
                entry.actor,
                ActorAiState {
                    script_package: entry.script_package,
                    package: entry.package,
                    target,
                    target_yaw,
                    idle: entry.idle,
                    look_target: entry.look_target,
                    path: Vec::new(),
                    path_index: 0,
                },
            );
        }
    }
}
