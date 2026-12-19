fn system_app() -> bevy::prelude::App {
    use bevy::prelude::{App, Time};

    let mut app = App::new();
    app.init_resource::<Time>();
    app.init_resource::<crate::SessionHost>();
    app.init_resource::<crate::render::SkyLookFrame>();

    app
}

#[test]
fn sun_billboard_system_initializes_without_query_conflicts() {
    use bevy::prelude::Update;

    let mut app = system_app();
    app.init_resource::<crate::sky::dome::SkyDomeState>();
    app.init_resource::<crate::sky::celestial::occlusion::SunOcclusionState>();
    app.add_systems(Update, crate::sky::celestial::update_sun_billboards);
    app.update();
}

#[test]
fn precipitation_system_initializes_without_query_conflicts() {
    use bevy::prelude::Update;

    let mut app = system_app();
    app.init_resource::<crate::settings::RenderSettings>();
    app.init_resource::<crate::precipitation::PrecipitationState>();
    app.init_resource::<bevy::asset::Assets<bevy::mesh::Mesh>>();
    app.init_resource::<bevy::asset::Assets<crate::precipitation::PrecipitationMaterial>>();
    app.init_resource::<bevy::asset::Assets<bevy::image::Image>>();
    app.add_systems(Update, crate::precipitation::update_precipitation);
    app.update();
}
