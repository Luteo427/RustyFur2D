mod sandbox;
use anyhow::Result;
use rustyfur::{
    app::App,
    assets::{Assets, TextureAsset},
    audio::AudioMixer2D,
    scene::Scene,
};
use sandbox::{asset_path, Sandbox};

#[derive(Default)]
struct LaunchOptions {
    project: Option<std::path::PathBuf>,
    player: Option<bool>,
    validate: bool,
}

impl LaunchOptions {
    fn parse(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<Self> {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            if arg == "--project" {
                let path = args
                    .next()
                    .filter(|path| !path.is_empty() && !path.to_string_lossy().starts_with("--"))
                    .ok_or_else(|| anyhow::anyhow!("--project requires a project folder"))?;
                options.project = Some(path.into());
            } else if arg == "--editor" {
                options.player = Some(false);
            } else if arg == "--game" {
                options.player = Some(true);
            } else if arg == "--validate" {
                options.validate = true;
            } else {
                anyhow::bail!("Unknown option {:?}", arg);
            }
        }
        Ok(options)
    }

    fn standalone(&self, bundled: bool) -> bool {
        self.player.unwrap_or(bundled && self.project.is_none())
    }
}

fn main() -> Result<()> {
    let options = LaunchOptions::parse(std::env::args_os().skip(1))?;
    let standalone = options.standalone(
        std::env::current_exe()?
            .parent()
            .is_some_and(|dir| dir.join("assets/playground.ron").is_file()),
    );
    let validate = options.validate;
    let project = options.project;
    let root = project
        .map(|p| p.join("assets"))
        .unwrap_or_else(|| asset_path(""));
    let path = root.join("playground.ron");
    let load = move |progress: &mut dyn FnMut(u32, &'static str)| {
        progress(15, "Loading project scene");
        let scene = Scene::load(&path)?;
        progress(45, "Decoding sprite atlas");
        let atlas = TextureAsset::load(root.join("atlas.png"))?;
        progress(65, "Loading sprites, audio and physics materials");
        let mut assets = Assets::default();
        let mut errors = scene.prepare_assets(&root, &mut assets);
        if validate {
            errors.extend(scene.check_tile_chunks(&root));
            AudioMixer2D::load(&root)?;
            rustyfur::project_data::validate_project_data(&root)?;
        }
        Ok((scene, path, atlas, assets, errors))
    };
    if validate {
        let (scene, path, atlas, assets, errors) = load(&mut |_, _| {})?;
        let mut game = Sandbox::with_scene_path(&scene, standalone, path, assets)?;
        let errors = game.startup_diagnostics(errors);
        anyhow::ensure!(
            errors.is_empty(),
            "Invalid scene assets:\n{}",
            errors.join("\n")
        );
        return game.validate(scene.objects.len(), atlas.width, atlas.height);
    }
    App::run_loading(load, move |(scene, path, atlas, assets, errors)| {
        let mut game = Sandbox::with_scene_path(&scene, standalone, path, assets)?;
        let errors = game.startup_diagnostics(errors);
        if standalone {
            for error in errors {
                eprintln!("Scene asset: {error}");
            }
        }
        game.prepare_editor();
        Ok((game, atlas))
    })
}

#[cfg(test)]
mod launch_tests {
    use super::*;
    #[test]
    fn project_and_player_mode_are_independent_of_argument_order() -> Result<()> {
        for args in [
            ["--game", "--project", "Demo"],
            ["--project", "Demo", "--game"],
        ] {
            let options = LaunchOptions::parse(args.into_iter().map(Into::into))?;
            assert!(options.standalone(false));
            assert_eq!(
                options.project.as_deref(),
                Some(std::path::Path::new("Demo"))
            );
        }
        assert!(
            !LaunchOptions::parse(["--project", "Demo"].into_iter().map(Into::into))?
                .standalone(true)
        );
        assert!(LaunchOptions::parse(["--project", "--game"].into_iter().map(Into::into)).is_err());
        Ok(())
    }
}
