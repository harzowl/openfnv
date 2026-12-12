use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use bevy::app::AppExit;
use bevy::prelude::{IntoScheduleConfigs, PreStartup, Update};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::dds::DdsImage;
use openfnv_formats::nif::NifFile;
use tracing::info;

use crate::bootstrap;
use crate::config::{ConfigSource, RuntimeConfig};
use crate::startup::{hide_loading_screen_when_ready, spawn_loading_screen};

/// Checks the resolved directories and prints what it found.
pub fn doctor(config: RuntimeConfig, full: bool) -> Result<ExitCode> {
    if full {
        println!("data dir: configured ({})", source_name(config.data_source));
        println!(
            "game data dir: configured ({})",
            source_name(config.game_data_source)
        );
    } else {
        println!(
            "data dir: {} ({})",
            config.data_dir.display(),
            source_name(config.data_source)
        );
        println!(
            "game data dir: {} ({})",
            config.game_data_dir.display(),
            source_name(config.game_data_source)
        );
    }

    if !config.game_data_dir.is_dir() {
        eprintln!("not a directory: {}", config.game_data_dir.display());
        return Ok(ExitCode::FAILURE);
    }

    let plugins = count_plugins(&config.game_data_dir)?;
    println!("plugins: {plugins}");

    let archives = count_archives(&config.game_data_dir)?;
    println!("archives: {archives}");

    if full {
        println!(
            "plugin set hash: {}",
            crate::archive::plugin_set_hash(&config.game_data_dir)?
        );
        println!(
            "archive order: {}",
            crate::archive::archive_order(&config.game_data_dir)?.join(", ")
        );
        println!("os: {} {}", std::env::consts::OS, std::env::consts::ARCH);

        match crate::gpu::description() {
            Ok(gpu) => println!("gpu: {gpu}"),
            Err(error) => println!("gpu: unavailable ({error})"),
        }

        print_language(&config)?;
        println!("settings source: {}", source_name(config.settings_source));
        println!("settings hash: {}", config.settings.hash());

        crate::output::warnings(&config.settings_warnings);
    }

    Ok(ExitCode::SUCCESS)
}

/// Prints or checks the resolved settings.
pub fn settings(config: RuntimeConfig, command: crate::cli::SettingsCommand) -> Result<ExitCode> {
    match command {
        crate::cli::SettingsCommand::Check => {
            println!("settings source: {}", source_name(config.settings_source));

            match &config.settings_path {
                Some(path) => println!("settings file: {}", path.display()),
                None => println!("settings file: none"),
            }

            println!("display.width = {}", config.settings.display.width);
            println!("display.height = {}", config.settings.display.height);
            println!(
                "display.fullscreen = {}",
                config.settings.display.fullscreen
            );
            println!("display.vsync = {}", config.settings.display.vsync);
            println!("display.adapter = {}", config.settings.display.adapter);
            println!("audio.master = {}", config.settings.audio.master);
            println!("audio.music = {}", config.settings.audio.music);
            println!("audio.effects = {}", config.settings.audio.effects);
            println!("audio.voice = {}", config.settings.audio.voice);
            println!(
                "gameplay.difficulty = {}",
                config.settings.gameplay.difficulty
            );
            println!(
                "gameplay.fps_clamp = {}",
                config.settings.gameplay.fps_clamp
            );
            println!(
                "gameplay.time_multiplier = {}",
                config.settings.gameplay.time_multiplier
            );
            println!(
                "input.mouse_sensitivity = {}",
                config.settings.input.mouse_sensitivity
            );
            println!("input.invert_y = {}", config.settings.input.invert_y);
            println!("settings hash: {}", config.settings.hash());

            crate::output::warnings(&config.settings_warnings);
        }
    }

    Ok(ExitCode::SUCCESS)
}

/// Prints the language token and inventory.
fn print_language(config: &RuntimeConfig) -> Result<()> {
    let data = bootstrap::open(
        &config.game_data_dir,
        config.settings.archives.loose_override,
    )?;
    let inventory = crate::language::inventory(&data.source, &config.game_data_dir)?;
    println!(
        "language: {} ({})",
        config.settings.language,
        crate::language::codepage(&config.settings.language)
    );
    println!(
        "language inventory: strings={} fonts={} voice={} lip={} localized_plugins={} lang_plugins={}",
        inventory.strings,
        inventory.fonts,
        inventory.voice,
        inventory.lip,
        inventory.localized_plugins,
        inventory.language_plugins
    );

    Ok(())
}

/// Audits the retail plugins, archives and settings sources.
pub fn data_audit(config: RuntimeConfig) -> Result<ExitCode> {
    let report = bootstrap::audit(&config.game_data_dir)?;

    println!("plugins: {}", report.plugins.len());
    println!("archives: {}", report.archives);
    println!("signatures: {}", report.signatures);
    println!("gmst records: {}", report.gmst_records);
    println!("combat records: {}", report.content.combat);
    println!("item records: {}", report.content.items);
    println!("quest records: {}", report.content.quests);
    println!("script records: {}", report.content.scripts);
    println!("audio records: {}", report.content.audio);
    println!("menu xml: {}", report.content.menu_xml);
    println!("voice files: {}", report.content.voice_files);
    println!("lip files: {}", report.content.lip_files);
    println!("settings hash: {}", config.settings.hash());
    println!(
        "archive order: {}",
        crate::archive::archive_order(&config.game_data_dir)?.join(", ")
    );
    print_language(&config)?;
    println!();

    for plugin in &report.plugins {
        println!(
            "{}\trecords={}\tsignatures={}\tlocalized={}\tgmst={}\tcombat={}\titems={}\tquests={}\tscripts={}\taudio={}",
            plugin.name,
            plugin.records,
            plugin.signatures,
            plugin.localized,
            plugin.gmst_records,
            plugin.content.combat,
            plugin.content.items,
            plugin.content.quests,
            plugin.content.scripts,
            plugin.content.audio
        );
    }

    for failure in &report.failures {
        eprintln!("failed: {failure}");
    }

    if report.is_ok() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

/// Inspects a sampled NIF, DDS and collision set.
pub fn asset(config: RuntimeConfig, command: crate::cli::AssetCommand) -> Result<ExitCode> {
    match command {
        crate::cli::AssetCommand::Inspect { sample } => {
            if !sample {
                eprintln!("asset inspect requires --sample");
                return Ok(ExitCode::FAILURE);
            }

            let data = bootstrap::open(
                &config.game_data_dir,
                config.settings.archives.loose_override,
            )?;
            inspect_nif(&data.source)?;
            inspect_dds(&data.source)?;
        }
    }

    Ok(ExitCode::SUCCESS)
}

fn inspect_nif(source: &AssetSource) -> Result<()> {
    let meshes = AssetPath::parse("meshes").context("meshes root")?;
    let paths: Vec<_> = source
        .list_recursive(&meshes)?
        .into_iter()
        .filter(|path| path.as_str().ends_with(".nif"))
        .take(500)
        .collect();
    let mut sample = None;

    for path in paths {
        let bytes = source
            .open(&path)?
            .with_context(|| format!("read {}", path.as_str()))?;
        let nif = NifFile::parse(bytes.to_vec())?;
        let bodies = nif.collision()?.bodies.len();
        let entry = (
            path.as_str().to_owned(),
            nif.scene().nodes.len(),
            nif.scene().shapes.len(),
            bodies,
        );

        if sample.is_none() {
            sample = Some(entry.clone());
        }

        if bodies > 0 {
            sample = Some(entry);
            break;
        }
    }

    if let Some((name, nodes, shapes, bodies)) = sample {
        println!("nif {name}: nodes={nodes} shapes={shapes} collision_shapes={bodies}");
    } else {
        println!("nif: none");
    }

    Ok(())
}

fn inspect_dds(source: &AssetSource) -> Result<()> {
    let textures = AssetPath::parse("textures").context("textures root")?;
    let Some(path) = source
        .list_recursive(&textures)?
        .into_iter()
        .find(|path| path.as_str().ends_with(".dds"))
    else {
        println!("dds: none");
        return Ok(());
    };
    let bytes = source
        .open(&path)?
        .with_context(|| format!("read {}", path.as_str()))?;
    let image = DdsImage::parse(&bytes)?;
    let first = image.levels.first().context("DDS has no levels")?;
    println!(
        "dds {}: {}x{} levels={}",
        path.as_str(),
        first.width,
        first.height,
        image.levels.len()
    );

    let second = source.open(&path)?.context("cache miss")?;

    if bytes.as_ref() != second.as_ref() {
        bail!("cache returned different bytes");
    }

    Ok(())
}

/// Builds the windowed app and runs it until the window closes.
pub fn run(config: RuntimeConfig) -> Result<ExitCode> {
    info!(
        data = %config.data_dir.display(),
        game_data = %config.game_data_dir.display(),
        game_data_source = source_name(config.game_data_source),
        "starting"
    );

    let data = bootstrap::open(
        &config.game_data_dir,
        config.settings.archives.loose_override,
    )?;
    let mut app = bevy::app::App::new();
    app.add_plugins((
        openfnv_engine::EnginePlugin,
        openfnv_game::GamePlugin,
        crate::input::PlayerInputPlugin,
        crate::save::SavePlugin,
        openfnv_engine::RenderShellPlugin,
        openfnv_engine::PhysicsPlugin,
    ));
    app.insert_resource(openfnv_engine::OpenFnvDataDirectory {
        path: config.data_dir,
    })
    .insert_resource(openfnv_engine::GameDataDirectory {
        path: config.game_data_dir,
    })
    .insert_resource(openfnv_game::CellTarget {
        worldspace: config.target.worldspace,
        cell: config.target.cell,
    })
    .insert_resource(openfnv_game::Difficulty::from_setting(
        config.settings.gameplay.difficulty,
    ))
    .insert_resource(openfnv_game::PluginLoadOrder {
        order: Arc::clone(&data.load_order),
    })
    .insert_resource(openfnv_game::CellRingSettings {
        radius: config.settings.world.ring_radius,
    })
    .insert_resource(openfnv_game::DebugResetSettings {
        force_never_reset: config.debug_never_reset,
    })
    .insert_resource(openfnv_engine::AssetSourceResource {
        source: Arc::clone(&data.source),
    })
    .init_resource::<crate::startup::LoadingSettle>()
    .add_systems(
        PreStartup,
        spawn_loading_screen.before(openfnv_game::InitialLoad),
    )
    .add_systems(Update, hide_loading_screen_when_ready);

    Ok(exit_code(app.run()))
}

fn exit_code(exit: AppExit) -> ExitCode {
    match exit {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

fn count_plugins(dir: &Path) -> Result<usize> {
    count_files(dir, |extension| {
        extension.eq_ignore_ascii_case("esm") || extension.eq_ignore_ascii_case("esp")
    })
}

fn count_archives(dir: &Path) -> Result<usize> {
    count_files(dir, |extension| extension.eq_ignore_ascii_case("bsa"))
}

fn count_files(dir: &Path, matches_extension: impl Fn(&str) -> bool) -> Result<usize> {
    let mut count = 0;

    for entry in std::fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let path = entry?.path();
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();

        if matches_extension(extension) {
            count += 1;
        }
    }

    Ok(count)
}

const fn source_name(source: ConfigSource) -> &'static str {
    match source {
        ConfigSource::Flag => "flag",
        ConfigSource::Environment => "environment",
        ConfigSource::File => "config file",
        ConfigSource::Default => "default",
    }
}
