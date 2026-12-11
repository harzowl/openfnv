//! Always-on HUD: health, weapon ammo, actor health and floating damage.

use bevy::prelude::*;

use super::FirstPersonCamera;

/// The always-on game HUD state written by the game rules.
#[derive(Debug, Clone, Default, Resource)]
pub struct HudOverlay {
    /// Current player health.
    pub health: f32,

    /// Maximum player health.
    pub max_health: f32,

    /// Equipped weapon name.
    pub weapon: Option<String>,

    /// Rounds in the equipped weapon magazine.
    pub magazine: u32,

    /// Rounds carried in reserve.
    pub reserve: u32,

    /// Ammo-type abbreviation, when the record has one.
    pub ammo_label: Option<String>,

    /// The hostile actor under the crosshair.
    pub actor: Option<ActorHud>,
}

/// One hostile actor shown above its model.
#[derive(Debug, Clone)]
pub struct ActorHud {
    /// The actor's display name.
    pub name: String,

    /// Current health.
    pub health: f32,

    /// Maximum health.
    pub max_health: f32,

    /// Hit-sphere centre in world space.
    pub world: Vec3,

    /// Hit-sphere radius in world units.
    pub radius: f32,
}

/// Floating world-space damage numbers waiting to be drawn.
#[derive(Debug, Clone, Default, Resource)]
pub struct DamageNumbers {
    /// Hits queued since the last frame.
    pub pending: Vec<DamagePopup>,
}

/// One floating damage number.
#[derive(Debug, Clone, Copy)]
pub struct DamagePopup {
    /// World position where the number starts.
    pub world: Vec3,

    /// Damage dealt.
    pub amount: f32,
}

/// HUD text size.
const HUD_FONT_SIZE: f32 = 16.0;

/// Actor name text size.
const ACTOR_FONT_SIZE: f32 = 14.0;

/// Damage-number text size.
const DAMAGE_FONT_SIZE: f32 = 24.0;

/// Damage-number lifetime in seconds.
const DAMAGE_LIFETIME: f32 = 1.0;

/// Damage-number upward travel in logical pixels.
const DAMAGE_RISE: f32 = 48.0;

/// HUD background colour.
const HUD_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);

/// HUD text colour.
const HUD_TEXT_COLOR: Color = Color::WHITE;

/// Healthy bar colour.
const HEALTH_COLOR: Color = Color::srgb(0.25, 0.75, 0.25);

/// Low-health bar colour.
const LOW_HEALTH_COLOR: Color = Color::srgb(0.85, 0.2, 0.15);

/// Floating damage colour.
const DAMAGE_COLOR: Color = Color::srgb(1.0, 0.15, 0.1);

/// Actor health-bar colour.
const ACTOR_HEALTH_COLOR: Color = Color::srgb(0.8, 0.15, 0.1);

/// Render camera vertical field of view, in degrees.
const CAMERA_FOV_DEGREES: f32 = 75.0;

/// Smallest actor health-bar width in logical pixels.
const ACTOR_BAR_MIN_WIDTH: f32 = 60.0;

/// Largest actor health-bar width in logical pixels.
const ACTOR_BAR_MAX_WIDTH: f32 = 360.0;

/// Marks the health-bar fill.
#[derive(Component)]
pub(super) struct HealthBarFill;

/// Identifies one player HUD text label.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudText {
    /// Current and maximum health.
    Health,

    /// Equipped weapon name.
    Weapon,

    /// Magazine and reserve rounds.
    Ammo,
}

/// Marks the actor panel wrapper.
#[derive(Component)]
pub(super) struct ActorPanel;

/// Marks the actor name label.
#[derive(Component)]
pub(super) struct ActorName;

/// Marks the actor bar fill.
#[derive(Component)]
pub(super) struct ActorBarFill;

/// Marks one active floating damage label.
#[derive(Component)]
pub(super) struct FloatingDamage {
    /// Age in seconds.
    age: f32,

    /// Starting screen position.
    start: Vec2,
}

/// Spawns the bottom-left health bar and bottom-right weapon HUD.
pub(super) fn spawn_hud(mut commands: Commands) {
    commands
        .spawn(health_bar_node())
        .insert(BackgroundColor(HUD_BACKGROUND))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(HEALTH_COLOR),
                HealthBarFill,
            ));
        });

    commands
        .spawn(Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..health_bar_node()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("100/100"),
                TextFont::from_font_size(14.0),
                TextColor(HUD_TEXT_COLOR),
                HudText::Health,
            ));
        });

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.0),
            bottom: Val::Px(34.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((hud_label("10mm Pistol"), HudText::Weapon));
            parent.spawn((hud_label("0 / 0"), HudText::Ammo));
        });
}

/// Builds the shared bottom-left health bar frame.
fn health_bar_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(20.0),
        bottom: Val::Px(84.0),
        width: Val::Px(240.0),
        height: Val::Px(18.0),
        ..default()
    }
}

/// Builds one HUD text label without positioning it.
fn hud_label(text: &str) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(HUD_FONT_SIZE),
        TextColor(HUD_TEXT_COLOR),
    )
}

/// Spawns the hidden actor panel.
pub(super) fn spawn_actor_panel(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(120.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            ActorPanel,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Actor"),
                TextFont::from_font_size(ACTOR_FONT_SIZE),
                TextColor(HUD_TEXT_COLOR),
                ActorName,
            ));
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(HUD_BACKGROUND),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(ACTOR_HEALTH_COLOR),
                        ActorBarFill,
                    ));
                });
        });
}

/// Updates the player health, weapon and ammo HUD.
pub(super) fn sync_hud(
    overlay: Res<HudOverlay>,
    mut health_fill: Query<(&mut Node, &mut BackgroundColor), With<HealthBarFill>>,
    mut texts: Query<(&mut Text, &HudText)>,
) {
    let health = if overlay.max_health > 0.0 {
        (overlay.health / overlay.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };

    for (mut node, mut color) in &mut health_fill {
        node.width = Val::Percent(health * 100.0);
        color.0 = if health <= 0.25 {
            LOW_HEALTH_COLOR
        } else {
            HEALTH_COLOR
        };
    }

    for (mut text, kind) in &mut texts {
        text.0 = match kind {
            HudText::Health => format!("{:.0}/{:.0}", overlay.health, overlay.max_health),
            HudText::Weapon => overlay
                .weapon
                .clone()
                .unwrap_or_else(|| "Unarmed".to_string()),
            HudText::Ammo => ammo_text(&overlay),
        };
    }
}

/// Formats the ammo counter with its optional type abbreviation.
fn ammo_text(overlay: &HudOverlay) -> String {
    let label = overlay.ammo_label.as_deref().unwrap_or("");

    if label.is_empty() {
        format!("{} / {}", overlay.magazine, overlay.reserve)
    } else {
        format!("{label} {} / {}", overlay.magazine, overlay.reserve)
    }
}

/// Places the actor panel above the aimed-at actor.
pub(super) fn sync_actor_panel(
    overlay: Res<HudOverlay>,
    cameras: Query<(&Camera, &GlobalTransform), With<FirstPersonCamera>>,
    mut panels: Query<(&mut Node, &mut Visibility), With<ActorPanel>>,
) {
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };

    for (mut node, mut visibility) in &mut panels {
        let Some(actor) = &overlay.actor else {
            *visibility = Visibility::Hidden;

            continue;
        };

        let Ok(screen) = camera.world_to_viewport(camera_transform, actor.world) else {
            *visibility = Visibility::Hidden;

            continue;
        };

        let distance = (actor.world - camera_transform.translation())
            .length()
            .max(1.0);
        let viewport_height = camera.logical_viewport_size().map_or(720.0, |size| size.y);
        let width = actor_bar_width(actor.radius, distance, viewport_height);

        *visibility = Visibility::Inherited;
        node.left = Val::Px(screen.x - width * 0.5);
        node.top = Val::Px(screen.y - 64.0);
        node.width = Val::Px(width);
    }
}

/// Writes the aimed-at actor's name.
pub(super) fn sync_actor_name(
    overlay: Res<HudOverlay>,
    mut names: Query<&mut Text, With<ActorName>>,
) {
    let Some(actor) = &overlay.actor else {
        return;
    };

    for mut text in &mut names {
        text.0 = actor.name.clone();
    }
}

/// Writes the aimed-at actor's health-bar fill.
pub(super) fn sync_actor_bar(
    overlay: Res<HudOverlay>,
    mut bar_fills: Query<&mut Node, With<ActorBarFill>>,
) {
    let Some(actor) = &overlay.actor else {
        return;
    };

    let health = if actor.max_health > 0.0 {
        (actor.health / actor.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };

    for mut node in &mut bar_fills {
        node.width = Val::Percent(health * 100.0);
    }
}

/// Returns the on-screen width of an actor health bar.
fn actor_bar_width(radius: f32, distance: f32, viewport_height: f32) -> f32 {
    let half_fov = (CAMERA_FOV_DEGREES.to_radians() * 0.5).tan();
    let projected = radius * viewport_height / (distance * half_fov);

    projected.clamp(ACTOR_BAR_MIN_WIDTH, ACTOR_BAR_MAX_WIDTH)
}

/// Converts queued world-space damage into floating screen labels.
pub(super) fn spawn_damage_numbers(
    mut commands: Commands,
    mut numbers: ResMut<DamageNumbers>,
    cameras: Query<(&Camera, &GlobalTransform), With<FirstPersonCamera>>,
) {
    if numbers.pending.is_empty() {
        return;
    }

    let Ok((camera, transform)) = cameras.single() else {
        numbers.pending.clear();

        return;
    };

    for number in numbers.pending.drain(..) {
        let Ok(screen) = camera.world_to_viewport(transform, number.world) else {
            continue;
        };

        commands.spawn((
            Text::new(format!("{:.0}", number.amount)),
            TextFont::from_font_size(DAMAGE_FONT_SIZE),
            TextColor(DAMAGE_COLOR),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(screen.x - 10.0),
                top: Val::Px(screen.y - 32.0),
                ..default()
            },
            FloatingDamage {
                age: 0.0,
                start: screen,
            },
        ));
    }
}

/// Moves and fades active damage labels.
pub(super) fn animate_damage_numbers(
    time: Res<Time>,
    mut commands: Commands,
    mut labels: Query<(Entity, &mut Node, &mut TextColor, &mut FloatingDamage)>,
) {
    for (entity, mut node, mut color, mut damage) in &mut labels {
        damage.age += time.delta_secs();
        node.left = Val::Px(damage.start.x - 10.0);
        node.top = Val::Px(damage.start.y - 32.0 - damage.age * DAMAGE_RISE);

        let alpha = (1.0 - damage.age / DAMAGE_LIFETIME).clamp(0.0, 1.0);
        color.0 = DAMAGE_COLOR.with_alpha(alpha);

        if damage.age >= DAMAGE_LIFETIME {
            commands.entity(entity).despawn();
        }
    }
}
