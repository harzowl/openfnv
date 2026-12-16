use super::*;

fn timing() -> Timing {
    Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    }
}

fn settings() -> SunSettings {
    SunSettings {
        x_extreme: 800.0,
        y_extreme: -100.0,
        z_extreme: -100.0,
        alpha_transition: 2.0,
        base_size: DEFAULT_SUN_BASE_SIZE,
        glare_size: DEFAULT_SUN_GLARE_SIZE,
        minimum_glare_scale: DEFAULT_MINIMUM_GLARE_SCALE,
        reduce_glare_speed: DEFAULT_REDUCE_GLARE_SPEED,
    }
}

#[test]
fn exterior_sun_follows_the_retail_sky_window() {
    let sun = sun_path(11.0, timing(), &settings());

    assert!((sun.light.x - 0.850_390_4).abs() < 1e-5, "{:?}", sun.light);
    assert!((sun.light.y - 0.372_045_8).abs() < 1e-5, "{:?}", sun.light);
    assert!((sun.light.z - 0.372_045_8).abs() < 1e-5, "{:?}", sun.light);
    assert!(
        (sun.billboard.x - 228.571_43).abs() < 1e-3,
        "{:?}",
        sun.billboard
    );
    assert!(
        (sun.billboard.z - 571.428_6).abs() < 1e-3,
        "{:?}",
        sun.billboard
    );
}

#[test]
fn sun_alpha_fades_around_the_climate_midpoints() {
    let window = SunWindow::new(timing(), 2.0).expect("window");

    assert_eq!(window.disc_alpha(5.0), 0.0);
    assert!((window.disc_alpha(6.5) - 0.25).abs() < 1e-6);
    assert!((window.disc_alpha(7.0) - 0.5).abs() < 1e-6);
    assert!((window.disc_alpha(7.5) - 0.75).abs() < 1e-6);
    assert_eq!(window.disc_alpha(11.0), 1.0);
    assert!((window.disc_alpha(19.0) - 0.5).abs() < 1e-6);
    assert!((window.disc_alpha(18.5) - 0.75).abs() < 1e-6);
    assert_eq!(window.disc_alpha(21.0), 0.0);
}

#[test]
fn default_glare_texture_only_uses_the_non_hdr_replacement_without_hdr() {
    let climate = Climate {
        sun_textures: openfnv_data::SunTextures {
            disc: None,
            glare: Some(SUN_GLARE_TEXTURE.to_string()),
        },
        ..Climate::default()
    };
    let path = glare_texture(&climate).expect("glare path");

    assert_eq!(resolve_glare_texture(&path, true), SUN_GLARE_TEXTURE);
    assert_eq!(
        resolve_glare_texture(&path, false),
        SUN_GLARE_NON_HDR_TEXTURE
    );
    assert_eq!(
        resolve_glare_texture("Sky\\NV_sunglare.dds", false),
        "Sky\\NV_sunglare.dds"
    );
}
