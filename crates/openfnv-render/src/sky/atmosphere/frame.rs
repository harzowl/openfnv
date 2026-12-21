//! Per-frame sky look resolution and reuse.

use bevy::prelude::*;
use openfnv_world::{CellHandle, WeatherFrame};

use crate::SessionHost;
use crate::sky::SkyLook;

/// Cell and game-time inputs that select one frame's sky look.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SkyLookCellTime {
    /// Active cell handle.
    cell: CellHandle,

    /// Game hour bits.
    hour_bits: u32,

    /// Elapsed whole days.
    days: u32,
}

impl SkyLookCellTime {
    /// Captures the active cell and quantized game time.
    const fn new(cell: CellHandle, hour_bits: u32, days: u32) -> Self {
        Self {
            cell,
            hour_bits,
            days,
        }
    }
}

/// Cheap key identifying the inputs that determine the active sky look.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SkyLookKey {
    /// Active cell and game-time inputs.
    cell_time: SkyLookCellTime,

    /// Current and previous weather transition state.
    weather: WeatherFrame,
}

/// Sky look resolved once per frame and reused by sky render systems.
#[derive(Resource)]
pub(crate) struct SkyLookFrame {
    /// Inputs that produced the cached look.
    key: Option<SkyLookKey>,

    /// Resolved look for the current session, or `None` when no weather resolves.
    look: Option<SkyLook>,

    /// Neutral fallback shared by systems rather than rebuilt each frame.
    neutral: SkyLook,
}

impl Default for SkyLookFrame {
    fn default() -> Self {
        Self {
            key: None,
            look: None,
            neutral: SkyLook::neutral(),
        }
    }
}

impl SkyLookFrame {
    /// Returns the active resolved look, or `None` when no weather resolves.
    pub(crate) fn look(&self) -> Option<&SkyLook> {
        self.look.as_ref()
    }

    /// Returns the active look or the shared neutral fallback.
    pub(crate) fn look_or_neutral(&self) -> &SkyLook {
        self.look.as_ref().unwrap_or(&self.neutral)
    }

    /// Clears the resolved look when no session is active.
    fn clear(&mut self) {
        self.key = None;
        self.look = None;
    }
}

/// Resolves the active sky look once for the frame and reuses it by input key.
pub(crate) fn resolve_sky_look(host: Option<Res<SessionHost>>, mut frame: ResMut<SkyLookFrame>) {
    let Some(session) = host.as_deref().and_then(|host| host.session.as_ref()) else {
        frame.clear();

        return;
    };
    let key = SkyLookKey {
        cell_time: SkyLookCellTime::new(
            session.cell(),
            session.game_hour().hours().to_bits(),
            session.days_passed(),
        ),
        weather: session.weather_frame(),
    };

    if frame.key == Some(key) {
        return;
    }

    let look = session.with_world(|world| {
        SkyLook::for_cell_frame_at(
            world,
            session.cell(),
            session.game_hour().hours(),
            session.days_passed(),
            session.weather_frame(),
        )
    });
    frame.key = Some(key);
    frame.look = look;
}
