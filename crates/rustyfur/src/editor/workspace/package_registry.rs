use super::*;
use anyhow::{ensure, Context};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, process::Command, thread::JoinHandle};

#[derive(Default, Serialize, Deserialize)]
struct RegistrySettings {
    index: String,
}

impl crate::project_data::ProjectAsset for RegistrySettings {
    const FILE_NAME: &'static str = "package_registry.rfregistry";
    fn validate(&self) -> Result<()> {
        ensure!(
            self.index.is_empty() || is_https(&self.index),
            "Enter an HTTPS registry URL"
        );
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct RegistryEditor {
    root: PathBuf,
    settings: RegistrySettings,
    name: String,
    request: String,
    pending: Option<JoinHandle<Result<RegistryResult>>>,
    plan: Vec<Package>,
}

enum RegistryResult {
    Planned(Vec<Package>),
    Installed,
}

#[derive(Clone, Deserialize)]
struct Package {
    name: String,
    version: String,
    archive: String,
    #[serde(default)]
    dependencies: BTreeMap<String, String>,
}

impl Editor {
    pub(super) fn online_packages(&mut self, ui: &mut egui::Ui) {
        let root = self.project_asset_root().to_owned();
        let state = &mut self.workspace.project_tools.registry;
        if state.root != root {
            *state = RegistryEditor {
                root: root.clone(),
                settings: crate::project_data::load(&root).unwrap_or_default(),
                ..Default::default()
            };
        }
        let mut report = None;
        let mut refresh = false;
        if state.pending.as_ref().is_some_and(|job| job.is_finished()) {
            let result = state
                .pending
                .take()
                .expect("Completed registry job")
                .join()
                .unwrap_or_else(|_| anyhow::bail!("Package registry worker stopped"));
            match result {
                Ok(RegistryResult::Installed) => {
                    refresh = true;
                    state.plan.clear();
                    report = Some((Ok(()), "Registry packages installed"));
                }
                Ok(RegistryResult::Planned(plan)) => state.plan = plan,
                Err(error) => report = Some((Err(error), "")),
            }
        }
        let busy = state.pending.is_some();
        egui::CollapsingHeader::new("Online Registry").show(ui, |ui| {
            ui.add_enabled_ui(!busy, |ui| {
                let mut updated = ui
                    .add(
                        egui::TextEdit::singleline(&mut state.settings.index)
                            .hint_text("HTTPS registry index URL"),
                    )
                    .changed();
                if ui.button("Save Registry URL").clicked() {
                    report = Some((
                        crate::project_data::save(&root, &state.settings),
                        "Registry URL saved",
                    ));
                }
                ui.horizontal_wrapped(|ui| {
                    updated |= ui
                        .add(egui::TextEdit::singleline(&mut state.name).hint_text("Package name"))
                        .changed();
                    updated |= ui
                        .add(
                            egui::TextEdit::singleline(&mut state.request)
                                .hint_text("Version, e.g. ^1.2"),
                        )
                        .changed();
                    if updated {
                        state.plan.clear();
                    }
                    if ui
                        .add_enabled(
                            is_https(&state.settings.index) && valid_name(&state.name),
                            egui::Button::new("Resolve Packages"),
                        )
                        .clicked()
                    {
                        let index = state.settings.index.clone();
                        let name = state.name.clone();
                        let request = state.request.clone();
                        state.pending = Some(std::thread::spawn(move || {
                            let stage = tempfile::tempdir()?;
                            let path = stage.path().join("registry.ron");
                            download(&index, &path, "4194304")?;
                            let packages: Vec<Package> = ron::from_str(&fs::read_to_string(path)?)?;
                            resolve(&packages, &name, &request).map(RegistryResult::Planned)
                        }));
                    }
                });
                for package in &state.plan {
                    ui.label(format!("{} {}", package.name, package.version));
                }
                if !state.plan.is_empty() && ui.button("Install Resolved Packages").clicked() {
                    let plan = state.plan.clone();
                    let name = state.name.clone();
                    let root = root.clone();
                    state.pending = Some(std::thread::spawn(move || {
                        install(&root, &name, &plan).map(|()| RegistryResult::Installed)
                    }));
                }
            });
            if busy {
                ui.spinner();
            }
        });
        if refresh {
            self.workspace.project_tools.packages = None;
            self.workspace.reload_sprite_images = true;
            let dir = self.workspace.asset_dir.clone().unwrap_or(root);
            if let Err(error) = self.workspace.refresh_assets(&dir) {
                report = Some((Err(error), ""));
            }
        }
        if let Some((result, success)) = report {
            self.report(result, success);
        }
    }
}

fn is_https(value: &str) -> bool {
    value.strip_prefix("https://").is_some_and(|host| {
        !host.is_empty()
            && !value
                .chars()
                .any(|character| character.is_control() || character.is_whitespace())
    })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|value| value.is_ascii_lowercase() || value.is_ascii_digit() || value == b'-')
}

fn resolve(packages: &[Package], name: &str, request: &str) -> Result<Vec<Package>> {
    let request = VersionReq::parse(if request.trim().is_empty() {
        "*"
    } else {
        request.trim()
    })?;
    let mut candidates = BTreeMap::<&str, Vec<(Version, &Package)>>::new();
    for package in packages {
        ensure!(
            valid_name(&package.name) && is_https(&package.archive),
            "Invalid registry package {}",
            package.name
        );
        candidates
            .entry(&package.name)
            .or_default()
            .push((Version::parse(&package.version)?, package));
    }
    for versions in candidates.values_mut() {
        versions.sort_by(|a, b| b.0.cmp(&a.0));
        ensure!(
            !versions.windows(2).any(|pair| pair[0].0 == pair[1].0),
            "Duplicate registry version"
        );
    }
    solve(
        &candidates,
        vec![(name, request)],
        BTreeMap::new(),
        &mut 10_000,
    )
    .map(|plan| plan.into_values().cloned().collect())
    .context("No compatible set of package versions")
}

fn solve<'a>(
    candidates: &BTreeMap<&'a str, Vec<(Version, &'a Package)>>,
    mut pending: Vec<(&'a str, VersionReq)>,
    mut resolved: BTreeMap<&'a str, &'a Package>,
    budget: &mut usize,
) -> Option<BTreeMap<&'a str, &'a Package>> {
    *budget = budget.checked_sub(1)?;
    let Some((name, request)) = pending.pop() else {
        return Some(resolved);
    };
    if let Some(selected) = resolved.get(name) {
        return request
            .matches(&Version::parse(&selected.version).ok()?)
            .then_some(())
            .and_then(|()| solve(candidates, pending, resolved, budget));
    }
    if resolved.len() >= 128 {
        return None;
    }
    for (version, package) in candidates.get(name)? {
        if !request.matches(version) {
            continue;
        }
        let mut pending = pending.clone();
        let dependencies: std::result::Result<Vec<_>, _> = package
            .dependencies
            .iter()
            .map(|(name, range)| Ok((name.as_str(), VersionReq::parse(range)?)))
            .collect::<std::result::Result<_, semver::Error>>();
        pending.extend(dependencies.ok()?);
        resolved.insert(name, package);
        if let Some(result) = solve(candidates, pending, resolved.clone(), budget) {
            return Some(result);
        }
    }
    None
}

fn download(url: &str, output: &Path, size: &str) -> Result<()> {
    ensure!(is_https(url), "Only HTTPS package sources are supported");
    let mut command = Command::new("curl");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let response = command
        .args([
            "--disable",
            "--silent",
            "--show-error",
            "--fail",
            "--proto",
            "=https",
            "--disallow-username-in-url",
            "--max-time",
            "60",
            "--max-filesize",
            size,
            "--output",
        ])
        .arg(output)
        .args(["--url", url])
        .output()
        .context("Starting curl")?;
    ensure!(
        response.status.success(),
        "{}",
        String::from_utf8_lossy(&response.stderr).trim()
    );
    Ok(())
}

fn install(root: &Path, name: &str, plan: &[Package]) -> Result<()> {
    ensure!(valid_name(name), "Invalid package group");
    let directory = root.join("Registry Packages");
    fs::create_dir_all(&directory)?;
    let target = directory.join(name);
    ensure!(
        !target.exists(),
        "A package group named {name} is already installed"
    );
    let stage = tempfile::tempdir_in(&directory)?;
    let download_stage = tempfile::tempdir()?;
    for package in plan {
        let archive = download_stage.path().join(format!("{}.tar", package.name));
        download(&package.archive, &archive, "268435456")?;
        let package_dir = stage.path().join(&package.name);
        fs::create_dir(&package_dir)?;
        for entry in tar::Archive::new(fs::File::open(archive)?).entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let valid = path.components().all(|component| match component {
                std::path::Component::Normal(name) => name.to_str().is_some_and(valid_entry_name),
                _ => false,
            });
            ensure!(
                valid && !path.as_os_str().is_empty(),
                "Invalid path in registry package"
            );
            let target = package_dir.join(path);
            if entry.header().entry_type().is_dir() {
                fs::create_dir_all(target)?;
            } else {
                ensure!(
                    entry.header().entry_type().is_file(),
                    "Unsupported entry in registry package"
                );
                fs::create_dir_all(target.parent().context("Missing package directory")?)?;
                std::io::copy(
                    &mut entry,
                    &mut fs::OpenOptions::new()
                        .create_new(true)
                        .write(true)
                        .open(target)?,
                )?;
            }
        }
        fs::write(
            package_dir.join(super::project_tools::PACKAGE_MARKER),
            format!("{} {}\n", package.name, package.version),
        )?;
    }
    crate::assets::validate_sprite_import(root, stage.path())?;
    fs::rename(stage.path(), target)?;
    Ok(())
}

fn valid_entry_name(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem[3..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, '¹' | '²' | '³'));
    crate::assets::valid_asset_path(name)
        && !reserved
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '<', '>', '"', '|', '?', '*'])
        && !name.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_compatible_versions_and_rejects_impossible_constraints() -> Result<()> {
        let package = |name: &str, version: &str, dependencies: &[(&str, &str)]| Package {
            name: name.into(),
            version: version.into(),
            archive: "https://registry.example/package.tar".into(),
            dependencies: dependencies
                .iter()
                .map(|&(name, range)| (name.into(), range.into()))
                .collect(),
        };
        let index = [
            package("feature", "2.0.0", &[("shared", "^3.0")]),
            package("feature", "1.0.0", &[("shared", "^2.0")]),
            package("shared", "2.5.0", &[]),
        ];
        let result = resolve(&index, "feature", "*")?;
        assert_eq!(
            result
                .iter()
                .map(|package| (package.name.as_str(), package.version.as_str()))
                .collect::<Vec<_>>(),
            [("feature", "1.0.0"), ("shared", "2.5.0")]
        );
        assert!(resolve(&index, "feature", "^2.0").is_err());
        Ok(())
    }
}
