#[path = "script_api.rs"]
mod script_api;
pub use self::script_api::{smooth_damp_xy, Behaviour, ScriptFrame, ScriptPhysicsEvent, ScriptContact2D, ScriptContacts, ScriptColliderKind};
mod physics_events;
use crate::{
    assets::valid_asset_path,
    components::{Transform, Velocity},
    input::Input,
};
use anyhow::{ensure, Context, Result};
use glam::{EulerRot, Quat, Vec2, Vec3};
use hecs::{Entity, World};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread::JoinHandle,
    time::SystemTime,
};

#[derive(Clone)]
pub struct RustScripts(pub Vec<String>);

pub(crate) fn valid_script(path: &str) -> bool {
    valid_asset_path(path) && is_script_source(Path::new(path))
}

pub(crate) fn is_script_source(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
}

#[derive(Clone, Copy)]
enum Phase {
    Start = 0,
    Update = 1,
    Fixed = 2,
    Stop = 3,
    Awake = 4,
    Enable = 5,
    Late = 6,
    Disable = 7,
    Destroy = 8,
    FocusLost = 9,
    FocusGained = 10,
    Paused = 11,
    Resumed = 12,
    Visible = 13,
    Invisible = 14,
    AnimatorMove = 15,
}

type Entry = unsafe extern "C" fn(u32, *mut ScriptFrame) -> u8;

type PhysicsEntry = unsafe extern "C" fn(u32, *mut ScriptFrame, *const ScriptPhysicsEvent) -> u8;

struct Compiled {
    physics: Option<PhysicsEntry>,
    entry: Entry,
    _library: libloading::Library,
    _directory: Option<tempfile::TempDir>,
}

const NATIVE_DIR: &str = "RustyFurNative";
const NATIVE_MANIFEST: &str = "scripts.ron";

type Stamp = (SystemTime, u64);

#[derive(Default)]
struct ScriptFile {
    stamp: Option<Stamp>,
    pending: Option<JoinHandle<Result<Compiled>>>,
    program: Option<Compiled>,
    retired: Vec<Compiled>,
    states: HashMap<Entity, ScriptInstance>,
    missing: bool,
}

#[derive(Default)]
struct ScriptInstance {
    started: bool,
    visible: bool,
    memory: [f32; 8],
    last_frame: Option<ScriptFrame>,
    enabled: bool,
}

#[derive(Default)]
pub struct ScriptSystem {
    focus: Option<bool>,
    pause: Option<bool>,
    files: BTreeMap<String, ScriptFile>,
    root: PathBuf,
    elapsed: f32,
    active: bool,
    packaged: Option<BTreeMap<String, PathBuf>>,
}

impl ScriptSystem {
    pub fn for_player(assets: &Path) -> Result<Self> {
        let dir = assets.parent().unwrap_or(Path::new(".")).join(NATIVE_DIR);
        let manifest = dir.join(NATIVE_MANIFEST);
        if !manifest.try_exists()? {
            return Ok(Self::default());
        }
        let dir = dir.canonicalize()?;
        let entries: BTreeMap<String, String> = ron::from_str(&fs::read_to_string(manifest)?)?;
        let mut packaged = BTreeMap::new();
        for (script, library) in entries {
            ensure!(
                valid_script(&script)
                    && valid_asset_path(&library)
                    && !library.contains('/')
                    && library.ends_with(std::env::consts::DLL_SUFFIX),
                "Invalid native script manifest entry"
            );
            let path = dir.join(library).canonicalize()?;
            ensure!(
                path.starts_with(&dir) && path.is_file(),
                "Native script must be inside the Player package"
            );
            packaged.insert(script, path);
        }
        Ok(Self {
            packaged: Some(packaged),
            ..Self::default()
        })
    }

    pub fn update(&mut self, world: &World, root: &Path, input: &Input, dt: f32) {
        if self.root != root {
            self.stop(world);
            self.files.clear();
            self.root = root.to_owned();
        }
        self.elapsed += dt.max(0.0);
        if !self.active || self.elapsed >= 0.25 {
            self.active = true;
            self.elapsed = 0.0;
            let root = root.canonicalize();
            for (_, binding) in world.query::<&RustScripts>().iter() {
                for relative in &binding.0 {
                    let file = self.files.entry(relative.clone()).or_default();
                    if let Some(packaged) = &self.packaged {
                        file.load_packaged(relative, packaged.get(relative));
                    } else if let (Ok(root), false) = (&root, file.pending.is_some()) {
                        file.refresh(root, relative);
                    }
                }
            }
        }
        for (relative, file) in &mut self.files {
            if file
                .pending
                .as_ref()
                .is_some_and(|pending| pending.is_finished())
            {
                let result = file
                    .pending
                    .take()
                    .expect("Finished script compilation")
                    .join();
                match result {
                    Ok(Ok(compiled)) => {
                        file.stop(world, relative);
                        if let Some(previous) = file.program.replace(compiled) {
                            file.retired.push(previous);
                        }
                        log::info!("Script loaded: {relative}");
                    }
                    Ok(Err(error)) => log::error!("Script {relative}: {error:#}"),
                    Err(_) => log::error!("Script loader stopped: {relative}"),
                }
            }
        }
        self.execute(world, input.movement(), dt, Phase::Update);
    }

    pub fn fixed_update(&mut self, world: &World, input: &Input, dt: f32) {
        self.execute(world, input.movement(), dt, Phase::Fixed);
    }

    pub fn late_update(&mut self, world: &World, input: &Input, dt: f32) {
        self.execute(world, input.movement(), dt, Phase::Late);
    }

    pub fn application_focus(&mut self, world: &World, focused: bool) {
        if self.focus.replace(focused) != Some(focused) {
            self.notify_started(
                world,
                if focused {
                    Phase::FocusGained
                } else {
                    Phase::FocusLost
                },
            );
        }
    }
    pub fn application_pause(&mut self, world: &World, paused: bool) {
        if self.pause.replace(paused) != Some(paused) {
            self.notify_started(
                world,
                if paused {
                    Phase::Paused
                } else {
                    Phase::Resumed
                },
            );
        }
    }
    fn notify_started(&mut self, world: &World, phase: Phase) {
        self.notify_instances(world, |_, _| Some(phase));
    }

    pub fn sprite_visibility(&mut self, world: &World, owners: &std::collections::HashSet<Entity>) {
        self.notify_instances(world, |entity, state| {
            let visible = owners.contains(&entity);
            if visible == state.visible {
                return None;
            }
            state.visible = visible;
            Some(if visible {
                Phase::Visible
            } else {
                Phase::Invisible
            })
        });
    }

    pub fn animator_move(&mut self, world: &World, dt: f32) {
        self.notify_instances_dt(world, dt, |entity, _| {
            (world
                .get::<&crate::animation::AnimationPlayer2D>(entity)
                .is_ok()
                && world.get::<&crate::animation::Animator2D>(entity).is_ok())
            .then_some(Phase::AnimatorMove)
        });
    }

    fn notify_instances(
        &mut self,
        world: &World,
        select: impl FnMut(Entity, &mut ScriptInstance) -> Option<Phase>,
    ) {
        self.notify_instances_dt(world, 0., select);
    }
    fn notify_instances_dt(
        &mut self,
        world: &World,
        dt: f32,
        mut select: impl FnMut(Entity, &mut ScriptInstance) -> Option<Phase>,
    ) {
        for (relative, file) in &mut self.files {
            let Some(entry) = file.program.as_ref().map(|p| p.entry) else {
                continue;
            };
            for (&entity, state) in &mut file.states {
                if state.enabled
                    && world
                        .get::<&crate::network::RemoteAuthority2D>(entity)
                        .is_err()
                    && world
                        .get::<&crate::motion::InactiveSceneObject>(entity)
                        .is_err()
                    && world
                        .get::<&RustScripts>(entity)
                        .is_ok_and(|s| s.0.contains(relative))
                {
                    if let Some(phase) = select(entity, state) {
                        if !run(entry, world, entity, phase, dt, Vec2::ZERO, state) {
                            log::error!("Script {relative}: application callback failed");
                        }
                    }
                }
            }
        }
    }

    pub fn stop(&mut self, world: &World) {
        if !self.active {
            return;
        }
        for (relative, file) in &mut self.files {
            file.stop(world, relative);
            file.retired.clear();
        }
        self.active = false;
    }

    /// Deliver effective hierarchy activation changes without waiting for a frame update.
    pub fn hierarchy_activity_changed(&mut self, world: &World, changed: &[Entity]) {
        if !self.active {
            return;
        }
        for &entity in changed {
            if world
                .get::<&crate::network::RemoteAuthority2D>(entity)
                .is_ok()
            {
                continue;
            }
            let Ok(scripts) = world.get::<&RustScripts>(entity) else {
                continue;
            };
            let active = world
                .get::<&crate::motion::InactiveSceneObject>(entity)
                .is_err();
            for name in &scripts.0 {
                let Some(file) = self.files.get_mut(name) else {
                    continue;
                };
                let Some(entry) = file.program.as_ref().map(|p| p.entry) else {
                    continue;
                };
                let fresh = !file.states.contains_key(&entity);
                if fresh && !active {
                    continue;
                }
                let state = file.states.entry(entity).or_default();
                if active && !state.enabled {
                    state.enabled = (!fresh
                        || run(entry, world, entity, Phase::Awake, 0., Vec2::ZERO, state))
                        && run(entry, world, entity, Phase::Enable, 0., Vec2::ZERO, state);
                } else if !active && state.enabled {
                    run(entry, world, entity, Phase::Disable, 0., Vec2::ZERO, state);
                    state.enabled = false;
                    state.visible = false;
                }
            }
        }
    }

    fn execute(&mut self, world: &World, movement: Vec2, dt: f32, phase: Phase) {
        for (relative, file) in &mut self.files {
            let Some(entry) = file.program.as_ref().map(|p| p.entry) else {
                continue;
            };
            file.states.retain(|&entity, state| {
                let local = world
                    .get::<&crate::network::RemoteAuthority2D>(entity)
                    .is_err();
                let bound = world
                    .get::<&RustScripts>(entity)
                    .is_ok_and(|scripts| scripts.0.contains(relative));
                if !local || !bound {
                    finish_instance(entry, world, entity, state, local);
                    return false;
                }
                if state.enabled
                    && world
                        .get::<&crate::motion::InactiveSceneObject>(entity)
                        .is_ok()
                {
                    run(entry, world, entity, Phase::Disable, 0., movement, state);
                    state.enabled = false;
                    state.visible = false;
                }
                true
            });
        }
        for (entity, binding) in world
            .query::<&RustScripts>()
            .without::<&crate::network::RemoteAuthority2D>()
            .without::<&crate::motion::InactiveSceneObject>()
            .iter()
        {
            for relative in &binding.0 {
                let Some(file) = self.files.get_mut(relative) else {
                    continue;
                };
                let Some(entry) = file.program.as_ref().map(|program| program.entry) else {
                    continue;
                };
                let missing = !file.states.contains_key(&entity);
                let state = file.states.entry(entity).or_default();
                let ready = (!missing
                    || run(entry, world, entity, Phase::Awake, 0., movement, state))
                    && (state.enabled
                        || run(entry, world, entity, Phase::Enable, 0., movement, state))
                    && (state.started
                        || run(entry, world, entity, Phase::Start, 0., movement, state));
                let first_update = !state.started;
                state.started = ready;
                let ready = ready
                    && (!first_update
                        || [
                            self.focus.map(|v| {
                                if v {
                                    Phase::FocusGained
                                } else {
                                    Phase::FocusLost
                                }
                            }),
                            self.pause
                                .map(|v| if v { Phase::Paused } else { Phase::Resumed }),
                        ]
                        .into_iter()
                        .flatten()
                        .all(|phase| run(entry, world, entity, phase, 0., movement, state)));
                state.enabled = ready;
                if !ready || !run(entry, world, entity, phase, dt, movement, state) {
                    log::error!("Script {relative}: callback failed");
                    if let Some(program) = file.program.take() {
                        file.retired.push(program);
                    }
                }
            }
        }
    }
}

impl ScriptFile {
    fn load_packaged(&mut self, relative: &str, path: Option<&PathBuf>) {
        if self.program.is_some() || self.pending.is_some() || self.missing {
            return;
        }
        if let Some(path) = path.cloned() {
            match std::thread::Builder::new()
                .name("rust-script-loader".into())
                .spawn(move || open_library(&path, None))
            {
                Ok(pending) => self.pending = Some(pending),
                Err(error) => log::error!("Loading compiled Script {relative}: {error}"),
            }
        } else {
            log::error!("Script {relative} is missing from the Player package");
        }
        self.missing = true;
    }

    fn refresh(&mut self, root: &Path, relative: &str) {
        let source = (|| -> Result<_> {
            ensure!(valid_script(relative), "Invalid script path");
            let path = root.join(relative).canonicalize()?;
            ensure!(
                path.starts_with(root) && path.is_file(),
                "Script is outside Assets or unavailable"
            );
            let data = path.metadata()?;
            Ok((path, (data.modified()?, data.len())))
        })();
        let (source, stamp) = match source {
            Ok(source) => source,
            Err(error) => {
                if !self.missing {
                    log::error!("Script {relative}: {error:#}");
                }
                self.missing = true;
                self.stamp = None;
                return;
            }
        };
        self.missing = false;
        if self.stamp == Some(stamp) {
            return;
        }
        self.stamp = Some(stamp);
        match std::thread::Builder::new()
            .name("rust-script-loader".into())
            .spawn(move || compile(&source))
        {
            Ok(pending) => self.pending = Some(pending),
            Err(error) => log::error!("Script {relative}: {error}"),
        }
    }

    fn stop(&mut self, world: &World, relative: &str) {
        if let Some(program) = &self.program {
            for (entity, mut state) in self.states.drain() {
                let local = world
                    .get::<&crate::network::RemoteAuthority2D>(entity)
                    .is_err();
                if !finish_instance(program.entry, world, entity, &mut state, local) {
                    log::error!("Script {relative}: stop callback failed");
                }
            }
        } else {
            self.states.clear();
        }
    }
}

fn finish_instance(
    entry: Entry,
    world: &World,
    entity: Entity,
    state: &mut ScriptInstance,
    local: bool,
) -> bool {
    let mut ok = true;
    for phase in [Phase::Disable, Phase::Stop, Phase::Destroy] {
        if matches!(phase, Phase::Disable) && !state.enabled {
            continue;
        }
        if local && world.contains(entity) {
            ok &= run(entry, world, entity, phase, 0., Vec2::ZERO, state);
        } else if let Some(frame) = &mut state.last_frame {
            frame.dt = 0.;
            frame.movement = [0.; 2];
            // A despawned or remotely owned entity may only expose its last local frame.
            ok &= unsafe { entry(phase as u32, frame) } == 1;
        }
    }
    ok
}

fn run(
    entry: Entry,
    world: &World,
    entity: Entity,
    phase: Phase,
    dt: f32,
    movement: Vec2,
    state: &mut ScriptInstance,
) -> bool {
    with_frame(
        world,
        entity,
        dt,
        movement,
        state,
        |frame| unsafe { entry(phase as u32, frame) } == 1,
    )
}

fn with_frame(
    world: &World,
    entity: Entity,
    dt: f32,
    movement: Vec2,
    state: &mut ScriptInstance,
    invoke: impl FnOnce(&mut ScriptFrame) -> bool,
) -> bool {
    let Ok(mut transform) = world.get::<&mut Transform>(entity) else {
        return true;
    };
    let mut velocity = world.get::<&mut Velocity>(entity).ok();
    let initial_angle = transform.rotation.to_euler(EulerRot::XYZ).2;
    let (delta_position, delta_rotation) = world.get::<&crate::animation::AnimationPlayer2D>(entity)
        .map(|p| (p.delta_position().to_array(), p.delta_rotation())).unwrap_or_default();
    let mut frame = ScriptFrame {
        delta_position,
        delta_rotation,
        dt,
        position: transform.position.to_array(),
        rotation_z: initial_angle,
        scale: transform.scale.truncate().extend(1.0).to_array(),
        velocity: velocity
            .as_ref()
            .map_or([0.0; 2], |value| value.0.to_array()),
        movement: movement.to_array(),
        memory: state.memory,
    };
    // Entry was loaded from the wrapper built with the same repr(C) ScriptFrame.
    let succeeded = invoke(&mut frame);
    let position = Vec3::from_array(frame.position);
    let scale = Vec2::from_array([frame.scale[0], frame.scale[1]]).extend(1.0);
    let speed = Vec2::from_array(frame.velocity);
    if !succeeded
        || !position.is_finite()
        || !scale.is_finite()
        || scale.min_element() <= 0.0
        || !speed.is_finite()
        || !frame.rotation_z.is_finite()
        || !frame.memory.iter().all(|value| value.is_finite())
    {
        return false;
    }
    transform.position = position;
    transform.scale = scale;
    if frame.rotation_z != initial_angle {
        transform.rotation = Quat::from_rotation_z(frame.rotation_z);
    }
    if let Some(velocity) = &mut velocity {
        velocity.0 = speed;
    }
    state.memory = frame.memory;
    state.last_frame = Some(frame);
    true
}

fn compile(source: &Path) -> Result<Compiled> {
    let directory = tempfile::Builder::new()
        .prefix("rustyfur-script-")
        .tempdir()?;
    let library_path = directory
        .path()
        .join(format!("script{}", std::env::consts::DLL_SUFFIX));
    compile_library(source, directory.path(), &library_path, "", false)?;
    open_library(&library_path, Some(directory))
}

pub(crate) fn package_scripts<'a>(
    root: &Path,
    package: &Path,
    scenes: impl IntoIterator<Item = &'a crate::scene::Scene>,
    target: &str,
    release: bool,
) -> Result<()> {
    let scripts: BTreeSet<_> = scenes
        .into_iter()
        .flat_map(|scene| scene.objects.iter())
        .flat_map(|object| object.rust_scripts.iter())
        .collect();
    let output = package.join(NATIVE_DIR);
    fs::create_dir(&output)?;
    let mut manifest = BTreeMap::new();
    let root = root.canonicalize()?;
    let suffix = if target.is_empty() {
        std::env::consts::DLL_SUFFIX
    } else if target.contains("windows") {
        ".dll"
    } else if target.contains("darwin") {
        ".dylib"
    } else {
        ".so"
    };
    for (index, relative) in scripts.into_iter().enumerate() {
        ensure!(valid_script(relative), "Invalid script path {relative}");
        let source = root.join(relative).canonicalize()?;
        ensure!(
            source.starts_with(&root) && source.is_file(),
            "Script path outside Assets: {relative}"
        );
        let temp = tempfile::tempdir()?;
        let name = format!("script-{index}{suffix}");
        let library = temp.path().join(&name);
        compile_library(&source, temp.path(), &library, target, release)
            .with_context(|| format!("Building Script {relative}"))?;
        fs::copy(library, output.join(&name))?;
        manifest.insert(relative, name);
    }
    fs::write(
        output.join(NATIVE_MANIFEST),
        ron::ser::to_string(&manifest)?,
    )?;
    Ok(())
}

fn compile_library(
    source: &Path,
    scratch: &Path,
    library_path: &Path,
    target: &str,
    release: bool,
) -> Result<()> {
    let wrapper = scratch.join("entry.rs");
    fs::write(
        &wrapper,
        format!(
            "mod script_api {{\n{}\n}}\n#[path = {:?}] mod user;\n{}",
            include_str!("script_api.rs"),
            source,
            SCRIPT_ENTRY
        ),
    )?;
    let rustc = std::env::var_os("RUSTYFUR_RUSTC").unwrap_or_else(|| "rustc".into());
    let mut command = Command::new(rustc);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    if !target.is_empty() {
        command.args(["--target", target]);
    }
    if release {
        command.args(["-C", "opt-level=3"]);
    }
    let output = command
        .args([
            "--crate-type",
            "cdylib",
            "--edition",
            "2021",
            "-C",
            "panic=unwind",
        ])
        .arg(&wrapper)
        .arg("-o")
        .arg(library_path)
        .output()
        .context("Starting rustc. Put rustc in PATH or set RUSTYFUR_RUSTC")?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

fn open_library(path: &Path, directory: Option<tempfile::TempDir>) -> Result<Compiled> {
    // Load only an absolute output path from the local compiler or the Player package.
    let library = unsafe { libloading::Library::new(path) }?;
    // V2 appends root motion and borrowed contact data. The old layouts are
    // prefixes, so old packages can run here, but older hosts must not load V2.
    let (entry, physics) = unsafe {
        match library.get::<Entry>(b"rustyfur_script_v2\0") {
            Ok(entry) => (*entry, library.get::<PhysicsEntry>(b"rustyfur_physics_v2\0").ok().map(|s| *s)),
            Err(_) => (*library.get::<Entry>(b"rustyfur_script_v1\0")?,
                       library.get::<PhysicsEntry>(b"rustyfur_physics_v1\0").ok().map(|s| *s)),
        }
    };
    Ok(Compiled {
        physics,
        entry,
        _library: library,
        _directory: directory,
    })
}

const SCRIPT_ENTRY: &str = r#"
use script_api::{Behaviour, ScriptFrame};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustyfur_script_v2(phase: u32, frame: *mut ScriptFrame) -> u8 {
    if frame.is_null() { return 0; }
    let frame = unsafe { &mut *frame };
    u8::from(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match phase {
        0 => user::Script::start(frame),
        1 => user::Script::update(frame),
        2 => user::Script::fixed_update(frame),
        3 => user::Script::stop(frame),
        4 => user::Script::awake(frame),
        5 => user::Script::on_enable(frame),
        6 => user::Script::late_update(frame),
        7 => user::Script::on_disable(frame),
        8 => user::Script::on_destroy(frame),
        9 | 10 => user::Script::on_application_focus(frame,phase == 10),
        11 | 12 => user::Script::on_application_pause(frame,phase == 11),
        13 => user::Script::on_became_visible(frame),
        14 => user::Script::on_became_invisible(frame),
        15 => user::Script::on_animator_move(frame),
        _ => (),
    })).is_ok())
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustyfur_physics_v2(phase:u32, frame:*mut ScriptFrame, event:*const script_api::ScriptPhysicsEvent)->u8 {
    if frame.is_null() || event.is_null() { return 0; }
    let (frame,event) = unsafe { (&mut *frame,&*event) };
    u8::from(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match phase {
        0=>user::Script::on_collision_enter_2d(frame,event),
        1=>user::Script::on_collision_stay_2d(frame,event),
        2=>user::Script::on_collision_exit_2d(frame,event),
        3=>user::Script::on_trigger_enter_2d(frame,event),
        4=>user::Script::on_trigger_stay_2d(frame,event),
        5=>user::Script::on_trigger_exit_2d(frame,event),
        6=>user::Script::on_joint_break_2d(frame,event),
        _=>(),
    })).is_ok())
}

"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn rust_script_lifecycle() -> Result<()> {
        let filename = "drive.rs";
        let root = tempfile::tempdir()?;
        let source = root.path().join(filename);
        let code = |value: f32| {
            format!(
                r#"
            use crate::script_api::{{Behaviour, ScriptFrame}};
            pub struct Script;
            impl Behaviour for Script {{
                fn on_collision_enter_2d(frame:&mut ScriptFrame, e:&crate::script_api::ScriptPhysicsEvent) {{
                    if !e.contacts.is_empty() && e.contacts[0].normal[0] < 0. {{ frame.memory[7]+=1.; }}
                }}
                fn on_collision_stay_2d(frame:&mut ScriptFrame, e:&crate::script_api::ScriptPhysicsEvent) {{
                    if e.contacts.len()==2 {{ frame.memory[7]+=2.; }}
                }}
                fn on_collision_exit_2d(frame:&mut ScriptFrame, e:&crate::script_api::ScriptPhysicsEvent) {{
                    if e.contacts.is_empty() {{ frame.memory[7]+=4.; }}
                }}
                fn on_trigger_enter_2d(frame:&mut ScriptFrame, e:&crate::script_api::ScriptPhysicsEvent) {{ if e.other_entity != 0 {{ frame.memory[6]+=1.; }} }}
                fn on_trigger_stay_2d(frame:&mut ScriptFrame, _:&crate::script_api::ScriptPhysicsEvent) {{ frame.memory[6]+=2.; }}
                fn on_trigger_exit_2d(frame:&mut ScriptFrame, _:&crate::script_api::ScriptPhysicsEvent) {{ frame.memory[6]+=4.; }}
                fn awake(frame: &mut ScriptFrame) {{ frame.memory[1] += 1.0; }}
                fn on_enable(frame: &mut ScriptFrame) {{ frame.memory[1] *= 2.0; }}
                fn on_disable(frame: &mut ScriptFrame) {{ frame.memory[1] += 3.0; }}
                fn late_update(frame: &mut ScriptFrame) {{ frame.memory[2] += 1.0; }}
                fn on_destroy(frame: &mut ScriptFrame) {{ frame.memory[3] = 1.0; }}
                fn on_application_focus(frame: &mut ScriptFrame, focused:bool) {{ frame.memory[4] += if focused {{ 2.0 }} else {{ 1.0 }}; }}
                fn on_became_visible(frame: &mut ScriptFrame) {{ frame.memory[5] += 1.0; }}
                fn on_became_invisible(frame: &mut ScriptFrame) {{ frame.memory[5] += 2.0; }}
                fn start(frame: &mut ScriptFrame) {{ frame.memory[0] = {value:?}; }}
                fn update(frame: &mut ScriptFrame) {{
                    frame.position[0] = frame.memory[0];
                    frame.scale = [2.0, 3.0, 4.0];
                }}
                fn on_animator_move(frame: &mut ScriptFrame) {{
                    frame.memory[7] += frame.delta_position[0];
                    frame.rotation_z += frame.delta_rotation;
                }}
                fn fixed_update(frame: &mut ScriptFrame) {{ frame.position[1] += 1.0; }}
                fn stop(frame: &mut ScriptFrame) {{ frame.position[2] += 2.0; }}
            }}
        "#
            )
        };
        fs::write(&source, code(10.0))?;
        let mut world = World::new();
        let object = world.spawn((Transform::default(), RustScripts(vec![filename.into()])));
        let mut scripts = ScriptSystem::default();
        let input = Input::default();
        let until = |scripts: &mut ScriptSystem, x: f32| -> Result<()> {
            let deadline = Instant::now() + Duration::from_secs(20);
            while Instant::now() < deadline {
                scripts.update(&world, root.path(), &input, 0.25);
                if world.get::<&Transform>(object)?.position.x == x {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(10));
            }
            anyhow::bail!("Script did not update position to {x}")
        };
        until(&mut scripts, 10.0)?;
        assert_eq!(
            world.get::<&Transform>(object)?.scale,
            Vec3::new(2.0, 3.0, 1.0)
        );
        scripts.fixed_update(&world, &input, 1.0 / 60.0);
        assert_eq!(world.get::<&Transform>(object)?.position.y, 1.0);
        fs::write(source, code(123.0))?;
        until(&mut scripts, 123.0)?;
        assert_eq!(world.get::<&Transform>(object)?.position.z, 2.0);
        assert_eq!(scripts.files[filename].states[&object].memory[1], 2.);
        scripts.late_update(&world, &input, 0.1);
        assert_eq!(scripts.files[filename].states[&object].memory[2], 1.);
        scripts.application_focus(&world, false);
        scripts.application_focus(&world, false);
        scripts.application_focus(&world, true);
        assert_eq!(scripts.files[filename].states[&object].memory[4], 3.);
        let pose = *world.get::<&Transform>(object)?;
        let shape = crate::components::Collider2D {
            half_extents: Vec2::ONE,
        };
        world.insert(object, (shape, Velocity(Vec2::ZERO)))?;
        let sensor = world.spawn((pose, shape, crate::components::TriggerZone2D));
        let mut triggers = crate::physics::TriggerTracker2D::default();
        for _ in 0..2 {
            triggers.update(&world);
            scripts.physics_events(&world, &Default::default(), &triggers, 0.02);
        }
        world.despawn(sensor)?;
        triggers.update(&world);
        scripts.physics_events(&world, &Default::default(), &triggers, 0.02);
        assert_eq!(scripts.files[filename].states[&object].memory[6], 7.);
        let visible = std::collections::HashSet::from([object]);
        scripts.sprite_visibility(&world, &visible);
        scripts.sprite_visibility(&world, &visible);
        scripts.sprite_visibility(&world, &Default::default());
        assert_eq!(scripts.files[filename].states[&object].memory[5], 3.);
        world.insert_one(object, crate::motion::InactiveSceneObject)?;
        scripts.hierarchy_activity_changed(&world, &[object]);
        assert_eq!(scripts.files[filename].states[&object].memory[1], 5.);
        scripts.fixed_update(&world, &input, 0.1);
        assert_eq!(scripts.files[filename].states[&object].memory[1], 5.);
        world.remove_one::<crate::motion::InactiveSceneObject>(object)?;
        scripts.hierarchy_activity_changed(&world, &[object]);
        assert_eq!(scripts.files[filename].states[&object].memory[1], 10.);
        scripts.fixed_update(&world, &input, 0.1);
        assert_eq!(scripts.files[filename].states[&object].memory[1], 10.);
        let fresh = world.spawn((Transform::default(), RustScripts(vec![filename.into()])));
        scripts.hierarchy_activity_changed(&world, &[fresh]);
        assert!(scripts.files[filename].states[&fresh].enabled);
        assert!(!scripts.files[filename].states[&fresh].started);
        scripts.fixed_update(&world, &input, 0.1);
        assert!(scripts.files[filename].states[&fresh].started);
        {
            use crate::animation::*;
            let mut animator = Animator2D::from_clip(crate::components::Animation::new(vec![[0.; 4]], 1.)?);
            let clip = &mut animator.clips[0];
            clip.clear_curves();
            for (key, value) in [(ClipProperty2D::LocalX, 4.), (ClipProperty2D::LocalAngle, 90.)] {
                let mut curve = AnimationCurve2D::default();
                curve.add_key(CurveKey2D::default());
                curve.add_key(CurveKey2D {seconds: 1., value, ..Default::default()});
                clip.set_curve("", key, Some(curve))?;
            }
            let mut player = AnimationPlayer2D::new(&animator)?;
            player.extract_root_motion = true;
            world.insert(object, (animator, player))?;
            let prior = *world.get::<&Transform>(object)?;
            update_animator(&world, object, 0.5)?;
            scripts.animator_move(&world, 0.5);
            assert_eq!(scripts.files[filename].states[&object].memory[7], 2.);
            let after = *world.get::<&Transform>(object)?;
            assert_eq!(after.position, prior.position);
            assert!((after.rotation.to_euler(EulerRot::XYZ).2 - prior.rotation.to_euler(EulerRot::XYZ).2
                - std::f32::consts::FRAC_PI_4).abs() < 1e-5);
        }
        {
            let position = world.get::<&Transform>(object)?.position;
            *world.get::<&mut Transform>(object)? = Transform::at(position);
            let other = world.spawn((
                Transform::at(position + Vec3::X * 1.5),
                shape, crate::components::Rigidbody2D::default(),
            ));
            let mut tracker = crate::physics::CollisionTracker2D::default();
            for expected in [3., 5.] {
                tracker.update(&world);
                assert_eq!(tracker.component_events().len(), 1);
                scripts.physics_events(&world, &tracker, &Default::default(), 0.02);
                assert_eq!(scripts.files[filename].states[&object].memory[7], expected);
            }
            world.despawn(other)?;
            tracker.update(&world);
            scripts.physics_events(&world, &tracker, &Default::default(), 0.02);
            assert_eq!(scripts.files[filename].states[&object].memory[7], 9.);
        }
        scripts.stop(&world);
        assert_eq!(world.get::<&Transform>(object)?.position.z, 4.0);

        let package = tempfile::tempdir()?;
        let assets = package.path().join("assets");
        fs::create_dir(&assets)?;
        let mut scene: crate::scene::Scene =
            ron::from_str(include_str!("../../../games/sandbox/assets/playground.ron"))?;
        scene.objects[0].rust_scripts.push(filename.into());
        package_scripts(root.path(), package.path(), [&scene], "", false)?;
        let mut packaged = ScriptSystem::for_player(&assets)?;
        let deadline = Instant::now() + Duration::from_secs(10);
        world.get::<&mut Transform>(object)?.position.x = 0.0;
        while Instant::now() < deadline {
            packaged.update(&world, &assets, &input, 0.25);
            if world.get::<&Transform>(object)?.position.x == 123.0 {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!assets.join(filename).exists());
        assert_eq!(world.get::<&Transform>(object)?.position.x, 123.0);
        packaged.stop(&world);
        Ok(())
    }
}
