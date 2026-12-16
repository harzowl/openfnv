//! Temporary centre crosshair showing whether the aimed reference can be activated.
// TODO(#292): remove with the retail HUD and reticle.

use bevy::prelude::*;
use bevy::ui::{GridPlacement, GridTrack, UiTransform, Val2};

use crate::SessionHost;

/// Crosshair shown when nothing activatable is under the view line.
const DEFAULT_TEXT: &str = "><";

/// Crosshair shown when the view line picks an activatable reference in reach.
const ACTIVATABLE_TEXT: &str = "[><]";

/// Font size of the temporary crosshair in logical pixels.
const CROSSHAIR_FONT_SIZE: f32 = 18.0;

/// One-pixel offsets forming the black outline around the crosshair glyphs.
const CROSSHAIR_OUTLINE_OFFSETS: [Vec2; 8] = [
    Vec2::new(-1.0, 0.0),
    Vec2::new(1.0, 0.0),
    Vec2::new(0.0, -1.0),
    Vec2::new(0.0, 1.0),
    Vec2::new(-0.707, -0.707),
    Vec2::new(0.707, -0.707),
    Vec2::new(-0.707, 0.707),
    Vec2::new(0.707, 0.707),
];

/// The crosshair text entity.
#[derive(Component)]
pub(crate) struct CrosshairText;

/// One black copy of the crosshair glyphs forming its outline.
#[derive(Component)]
pub(crate) struct CrosshairOutline;

/// Query filter matching the white crosshair and every outline copy.
type CrosshairLabels = Or<(With<CrosshairText>, With<CrosshairOutline>)>;

/// Spawns the temporary crosshair at the centre of the viewport.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn(crate::ui::centered_overlay())
        .with_children(|root| {
            root.spawn((
                Node {
                    display: Display::Grid,
                    grid_template_rows: vec![GridTrack::auto()],
                    grid_template_columns: vec![GridTrack::auto()],
                    justify_items: JustifyItems::Center,
                    align_items: AlignItems::Center,
                    ..Node::default()
                },
                Children::spawn((
                    SpawnIter(
                        CROSSHAIR_OUTLINE_OFFSETS
                            .into_iter()
                            .map(|offset| outline_text(DEFAULT_TEXT, offset)),
                    ),
                    Spawn(main_text()),
                )),
            ));
        });
}

/// Builds the white crosshair text drawn above its outline.
fn main_text() -> impl Bundle {
    (
        Text::new(DEFAULT_TEXT),
        crate::ui::font(CROSSHAIR_FONT_SIZE),
        TextColor(Color::WHITE),
        Node {
            grid_row: GridPlacement::start(1),
            grid_column: GridPlacement::start(1),
            ..Node::default()
        },
        CrosshairText,
    )
}

/// Builds one black offset copy of the crosshair glyphs.
fn outline_text(text: &'static str, offset: Vec2) -> impl Bundle {
    (
        Text::new(text),
        crate::ui::font(CROSSHAIR_FONT_SIZE),
        TextColor(Color::BLACK),
        Node {
            grid_row: GridPlacement::start(1),
            grid_column: GridPlacement::start(1),
            ..Node::default()
        },
        UiTransform {
            translation: Val2::px(offset.x, offset.y),
            ..UiTransform::default()
        },
        CrosshairOutline,
    )
}

/// Updates the crosshair text from the session's activation target.
pub(crate) fn update(host: Option<Res<SessionHost>>, mut texts: Query<&mut Text, CrosshairLabels>) {
    let can_activate = host
        .as_ref()
        .and_then(|host| host.session.as_ref())
        .is_some_and(|session| session.activation_target().is_some());
    let label = if can_activate {
        ACTIVATABLE_TEXT
    } else {
        DEFAULT_TEXT
    };

    for mut text in &mut texts {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}
