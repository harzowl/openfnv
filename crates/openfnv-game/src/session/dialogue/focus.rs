//! Retail dialogue focus camera zoom and view turning.

use openfnv_core::{Position, Seconds};
use openfnv_data::Rotation;

use super::{DialogueCameraView, DialogueFocusTarget, Session};

/// Shift applied to the speaker head centre for the camera look point.
/// `fDlgLookAdj` in `[Interface]` of the retail configuration (default -5).
const LOOK_ADJUSTMENT: f32 = -5.0;

/// Decoded framing settings used by the dialogue focus camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DialogueCameraSettings {
    /// Seconds for the menu zoom to complete (`fDialogZoomInSeconds`).
    pub zoom_in: f32,

    /// Focal multiplier for the speaker head radius (`fDlgFocus`).
    pub focus: f32,

    /// Vertical shift added to the head centre (`fDlgLookAdj`).
    pub look_adjustment: f32,

    /// Per-second turn share once the zoom has completed (`fDlgLookMult`).
    pub look_multiplier: f32,

    /// Pitch start threshold in degrees (`fDlgLookDegStart`).
    pub look_start_degrees: f32,

    /// Pitch stop threshold in degrees (`fDlgLookDegStop`).
    pub look_stop_degrees: f32,

    /// Heading start threshold in degrees (`fDlgHeadingDegStart`).
    pub heading_start_degrees: f32,

    /// Heading stop threshold in degrees (`fDlgHeadingDegStop`).
    pub heading_stop_degrees: f32,

    /// World horizontal field of view in degrees (`fDefaultFOV`).
    pub default_fov: f32,
}

impl DialogueCameraSettings {
    /// Retail defaults from the executable's setting initialisers.
    pub(crate) const DEFAULTS: Self = Self {
        zoom_in: 1.5,
        focus: 3.2,
        look_adjustment: LOOK_ADJUSTMENT,
        look_multiplier: 2.0,
        look_start_degrees: 13.0,
        look_stop_degrees: 0.2,
        heading_start_degrees: 13.0,
        heading_stop_degrees: 0.2,
        default_fov: 75.0,
    };
}

/// Per-conversation focus zoom and turning state.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct DialogueFocusState {
    /// Zoom percentage reached on the previous frame.
    last_percent: f32,

    /// Focal field of view chosen from the speaker head bound.
    target_fov: f32,

    /// Whether pitch is currently easing toward the target.
    pitching: bool,

    /// Whether heading is currently easing toward the target.
    turning: bool,

    /// Seconds elapsed since the conversation opened.
    elapsed: f32,

    /// Current zoom percentage in `0..=1`.
    percent: f32,

    /// Current horizontal field of view in degrees.
    fov: f32,
}

impl DialogueFocusState {
    /// Clears the zoom and turn state when no conversation is open.
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Updates zoom progress, field of view and player rotation for one frame.
    pub(crate) fn frame(
        &mut self,
        delta: Seconds,
        settings: &DialogueCameraSettings,
        target: &DialogueFocusTarget,
        eye: Position,
        rotation: &mut Rotation,
    ) {
        if self.fov <= 0.0 {
            self.fov = settings.default_fov;
        }

        let dt = delta.value().max(0.0);
        self.elapsed += dt;
        self.percent = if settings.zoom_in > 0.0 {
            (self.elapsed / settings.zoom_in).min(1.0)
        } else {
            1.0
        };

        let last = self.last_percent;
        let point = Position::new(
            target.center.x,
            target.center.y,
            target.center.z + settings.look_adjustment,
        );
        let dx = point.x - eye.x;
        let dy = point.y - eye.y;
        let dz = point.z - eye.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-3);

        if last == 0.0 {
            let fov = (settings.focus * target.radius / distance).atan() * 100.0;

            self.target_fov = fov.min(settings.default_fov);
        }

        let left = (1.0 - last) * settings.zoom_in;
        let share = if left <= 0.0 {
            1.0
        } else {
            (dt / left).min(1.0)
        };

        self.fov += share * (self.target_fov - self.fov);

        let scale = if settings.default_fov > 0.0 {
            self.fov / settings.default_fov
        } else {
            1.0
        };
        let zooming = last < 1.0;
        let want_pitch = (dz / distance).clamp(-1.0, 1.0).asin();
        let pitch_gap = want_pitch - rotation.pitch;

        if pitch_gap.abs() > settings.look_start_degrees.to_radians() * scale || zooming {
            self.pitching = true;
        }

        if self.pitching {
            rotation.pitch += if zooming {
                pitch_gap * share
            } else {
                pitch_gap * settings.look_multiplier * dt
            };

            if pitch_gap.abs() < settings.look_stop_degrees.to_radians() * scale {
                self.pitching = false;
            }
        }

        let want_yaw = (-dx).atan2(dy);
        let yaw_gap = wrap_angle(want_yaw - rotation.yaw);

        if yaw_gap.abs() > settings.heading_start_degrees.to_radians() * scale || zooming {
            self.turning = true;
        }

        if self.turning {
            rotation.yaw = wrap_angle(
                rotation.yaw
                    + if zooming {
                        yaw_gap * share
                    } else {
                        yaw_gap * settings.look_multiplier * dt
                    },
            );

            if yaw_gap.abs() < settings.heading_stop_degrees.to_radians() * scale {
                self.turning = false;
            }
        }

        self.last_percent = self.percent;
    }
}

impl Session {
    /// Returns the settings used by the active dialogue focus camera.
    pub(crate) fn dialogue_camera_settings(&self) -> DialogueCameraSettings {
        let mut settings = DialogueCameraSettings::DEFAULTS;

        settings.default_fov = self.camera_fov_degrees();

        self.with_world(|world| {
            if let Some(value) = world.game_setting_float("fDialogZoomInSeconds") {
                settings.zoom_in = value;
            }
        });

        settings
    }

    /// Updates the active dialogue focus camera for one frame.
    pub(crate) fn update_dialogue_camera(&mut self, delta: Seconds) {
        let open = self.dialogue.active.is_some() || !self.dialogue.topics.is_empty();

        if !open {
            self.dialogue.focus.reset();
            self.dialogue.focus_target = None;

            return;
        }

        let settings = self.dialogue_camera_settings();
        let Some(target) = self.dialogue.focus_target else {
            return;
        };
        let Some(speaker) = self.dialogue_focus_speaker() else {
            return;
        };

        if target.speaker != speaker {
            return;
        }

        let Some(pose) = self.pose() else {
            return;
        };
        let eye = Position::new(
            pose.transform.position.x,
            pose.transform.position.y,
            pose.transform.position.z + pose.eye_height,
        );

        self.dialogue
            .focus
            .frame(delta, &settings, &target, eye, &mut self.rotation);
    }

    /// Returns the active dialogue focus camera view, when one has a target.
    #[must_use]
    pub fn dialogue_camera(&self) -> Option<DialogueCameraView> {
        if self.dialogue.active.is_none() && self.dialogue.topics.is_empty() {
            return None;
        }

        let target = self.dialogue.focus_target?;
        let speaker = self.dialogue_focus_speaker()?;

        if target.speaker != speaker {
            return None;
        }

        let pose = self.pose()?;
        let eye = Position::new(
            pose.transform.position.x,
            pose.transform.position.y,
            pose.transform.position.z + pose.eye_height,
        );
        let rotation = self.rotation;
        let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
        let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();
        let dir = Position::new(
            -yaw_sine * pitch_cosine * 1000.0,
            yaw_cosine * pitch_cosine * 1000.0,
            pitch_sine * 1000.0,
        );
        let look = Position::new(eye.x + dir.x, eye.y + dir.y, eye.z + dir.z);
        let default_fov = self.camera_fov_degrees();
        let fov_degrees = if self.dialogue.focus.fov > 0.0 {
            self.dialogue.focus.fov
        } else {
            default_fov
        };

        Some(DialogueCameraView {
            eye,
            target: look,
            fov_degrees,
        })
    }
}

/// Wraps an angle into `-pi..=pi`.
fn wrap_angle(angle: f32) -> f32 {
    let pi = std::f32::consts::PI;
    let tau = std::f32::consts::TAU;

    (angle + pi).rem_euclid(tau) - pi
}

#[cfg(test)]
mod tests {
    use openfnv_core::FormId;

    use super::*;

    fn target() -> DialogueFocusTarget {
        DialogueFocusTarget {
            speaker: FormId::from_raw(0x10),
            center: Position::new(0.0, 100.0, 5.0),
            radius: 12.0,
        }
    }

    #[test]
    fn zooms_and_turns_to_the_speaker_head_over_the_zoom_in() {
        let settings = DialogueCameraSettings::DEFAULTS;
        let mut state = DialogueFocusState::default();
        let mut rotation = Rotation::yaw(openfnv_core::Radians::new(0.5));
        let eye = Position::ZERO;

        for _ in 0..15 {
            state.frame(Seconds::new(0.1), &settings, &target(), eye, &mut rotation);
        }

        let want = (0.384f32).atan() * 100.0;

        assert!((state.fov - want).abs() < 1e-3, "{}", state.fov);
        assert!(rotation.yaw.abs() < 1e-4, "{}", rotation.yaw);
        assert!(rotation.pitch.abs() < 1e-4, "{}", rotation.pitch);
    }

    #[test]
    fn caps_the_zoom_at_the_default_field_of_view() {
        let settings = DialogueCameraSettings::DEFAULTS;
        let mut state = DialogueFocusState::default();
        let mut rotation = Rotation::default();
        let mut near = target();
        near.center = Position::new(0.0, 10.0, 5.0);
        near.radius = 40.0;

        state.frame(
            Seconds::new(0.1),
            &settings,
            &near,
            Position::ZERO,
            &mut rotation,
        );

        assert_eq!(state.fov, settings.default_fov);
    }
}
