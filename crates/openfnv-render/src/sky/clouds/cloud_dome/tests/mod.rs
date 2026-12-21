use super::*;

fn layer(texture: Option<&str>, texture_blend: Option<f32>) -> CloudLayer {
    CloudLayer {
        texture: texture.map(str::to_string),
        texture_blend,
        ..CloudLayer::default()
    }
}

#[test]
fn cloud_textures_crossfade_and_commit() {
    let initial = desired_cloud_textures(
        Some("sky\\nif.dds"),
        Some("sky\\nif.dds"),
        &layer(Some("sky\\a.dds"), None),
    );
    assert_eq!(initial.base.as_deref(), Some("sky\\a.dds"));
    assert_eq!(initial.transition, None);

    let fading = desired_cloud_textures(
        Some("sky\\a.dds"),
        Some("sky\\nif.dds"),
        &layer(Some("sky\\b.dds"), Some(0.25)),
    );
    assert_eq!(fading.base.as_deref(), Some("sky\\a.dds"));
    assert_eq!(fading.transition.as_deref(), Some("sky\\b.dds"));
    assert!((fading.blend - 0.25).abs() < 1e-6);

    let blank = desired_cloud_textures(
        Some("sky\\a.dds"),
        Some("sky\\nif.dds"),
        &layer(None, Some(0.5)),
    );
    assert_eq!(blank.base.as_deref(), Some("sky\\a.dds"));
    assert_eq!(blank.transition, None);
    assert_eq!(blank.blend, 0.0);

    let done = desired_cloud_textures(
        Some("sky\\a.dds"),
        Some("sky\\nif.dds"),
        &layer(Some("sky\\b.dds"), None),
    );
    assert_eq!(done.base.as_deref(), Some("sky\\b.dds"));
    assert_eq!(done.transition, None);
    assert_eq!(done.blend, 0.0);

    let untextured =
        desired_cloud_textures(Some("sky\\b.dds"), Some("sky\\nif.dds"), &layer(None, None));
    assert_eq!(untextured.base.as_deref(), Some("sky\\b.dds"));
}

fn cloud(base: Option<&str>, default: Option<&str>) -> CloudDome {
    CloudDome {
        entity: CloudEntity::new(Entity::PLACEHOLDER),
        material: Handle::default(),
        default_texture: default.map(str::to_string),
        base_texture: base.map(str::to_string),
        scroll: CloudScroll::default(),
    }
}

fn resolve_missing(incoming: &CloudLayer) -> (LoadedCloudTextures, CloudDome) {
    let mut layer_cloud = cloud(Some("sky\\old.dds"), Some("sky\\old.dds"));
    let handle = Handle::default();
    let mut load = |path: &str| (path == "sky\\old.dds").then(|| handle.clone());
    let resolved = resolve_cloud_textures(&mut load, &mut layer_cloud, incoming);

    (resolved, layer_cloud)
}

#[test]
fn missing_weather_texture_keeps_current_base() {
    let (resolved, layer_cloud) = resolve_missing(&layer(Some("sky\\missing.dds"), None));

    assert!(resolved.base.is_some());
    assert_eq!(resolved.transition, None);
    assert_eq!(resolved.blend, 0.0);
    assert_eq!(layer_cloud.base_texture.as_deref(), Some("sky\\old.dds"));
}

#[test]
fn missing_transition_texture_keeps_base_without_blend() {
    let (resolved, _) = resolve_missing(&layer(Some("sky\\missing.dds"), Some(0.5)));

    assert!(resolved.base.is_some());
    assert_eq!(resolved.transition, None);
    assert_eq!(resolved.blend, 0.0);
}

#[test]
fn clouds_hide_in_interiors() {
    assert!(cloud_layer_visible(false, true));
    assert!(!cloud_layer_visible(true, true));
    assert!(!cloud_layer_visible(false, false));
}

#[test]
fn textureless_layer_has_no_base() {
    let mut layer_cloud = cloud(None, None);
    let mut load = |_path: &str| -> Option<Handle<Image>> { None };
    let resolved = resolve_cloud_textures(&mut load, &mut layer_cloud, &layer(None, None));

    assert_eq!(resolved.base, None);
    assert_eq!(resolved.transition, None);
    assert_eq!(resolved.blend, 0.0);
}
