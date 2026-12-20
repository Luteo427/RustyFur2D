use crate::camera_rig::*;
use crate::canvas::*;
use crate::logic2d::*;
use crate::motion::{
    ConstraintKind, Effector2D, EffectorKind, Joint2D, JointKind, MotionRule, TransformConstraint2D,
};
use crate::native_audio_events::*;
use crate::network::*;
use crate::particles::{
    ParticleForceField2D, ParticleRenderer2D, ParticleState2D, ParticleSystem2D,
};
use crate::render_components::{
    CameraRenderSettings2D, ColorVolume2D, CompositeShadow2D, ShadowCaster2D,
};
use crate::rig2d::{IkConfig2D, SkinAsset2D};
use crate::spline::{
    ShapeEnabled, Spline2D, SplineInstances2D, SplineMovement2D, SpriteShapeStyle2D,
};
use crate::video::{VideoPlayback2D, VideoPlayer2D};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

macro_rules! components {
    ($( $kind:ident($config:ty) => ($name:literal, $category:literal, $details:literal) ),+ $(,)?) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        pub enum ObjectComponent {
            $($kind($config)),+
        }

        pub(crate) fn deserialize_scene_components<'de, D>(deserializer: D) -> Result<Vec<ObjectComponent>, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[derive(Deserialize)]
            enum StoredComponent {
                $($kind($config)),+,
                RenderAs2D(#[allow(dead_code)] UiVisibility),
            }

            Ok(Vec::<StoredComponent>::deserialize(deserializer)?
                .into_iter()
                .filter_map(|component| match component {
                    $(StoredComponent::$kind(config) => Some(ObjectComponent::$kind(config))),+,
                    StoredComponent::RenderAs2D(_) => None,
                })
                .collect())
        }

        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub(crate) enum ObjectComponentKind {
            $($kind),+
        }

        impl ObjectComponent {
            pub(crate) fn register_clone_types(registry: &mut crate::runtime_scenes::SceneCloneRegistry) {
                $(registry.register::<$config>();)+
            }
            pub(crate) fn kind(&self) -> ObjectComponentKind {
                match self {
                    $(Self::$kind(_) => ObjectComponentKind::$kind),+
                }
            }
        }

        impl ObjectComponentKind {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$kind),+];

            pub(crate) fn metadata(self) -> (&'static str, &'static str, &'static str, &'static str) {
                match self {
                    $(Self::$kind => (stringify!($kind), $name, $category, $details)),+
                }
            }

            pub(crate) fn create(self) -> ObjectComponent {
                match self {
                    $(Self::$kind => ObjectComponent::$kind(Default::default())),+
                }
            }
        }
    };
}

components! {
    LegacyAnimation(crate::animation::legacy::LegacyAnimationAsset2D) => ("Animation", "Animation", "Plays, layers and fades named clips from a clip library."),
    SpriteMask(SpriteMask2D) => ("Sprite Mask", "Rendering", "Clips descendant sprites to a local rectangle."),
    SortingGroup(SortGroup2D) => ("Sorting Group", "Rendering", "Groups descendant sprite draws under one layer and order."),
    LineRenderer(Line2D) => ("Line Renderer", "Rendering", "Draws a colored polyline from editable local points."),
    TrailRenderer(Trail2D) => ("Trail Renderer", "Rendering", "Draws a fading trail behind a moving object in Play Mode."),
    GridInformation(GridInformation2D) => ("Grid Information", "Tilemap", "Stores string metadata by integer grid cell and key."),
    AudioHighPassFilter(AudioHighPass2D) => ("Audio High Pass Filter", "Audio", "Removes low frequencies from this Audio Source."),
    AudioLowPassFilter(AudioLowPass2D) => ("Audio Low Pass Filter", "Audio", "Removes high frequencies from this Audio Source."),
    AudioDistortionFilter(AudioDistortion2D) => ("Audio Distortion Filter", "Audio", "Applies soft clipping to this Audio Source."),
    AudioEchoFilter(AudioEcho2D) => ("Audio Echo Filter", "Audio", "Adds decaying echoes to this Audio Source."),
    AudioChorusFilter(AudioChorus2D) => ("Audio Chorus Filter", "Audio", "Blends this Audio Source with a modulated delay."),
    AudioReverbFilter(AudioReverb2D) => ("Audio Reverb Filter", "Audio", "Adds short reflections to this Audio Source."),
    AudioReverbZone(AudioReverbZone2D) => ("Audio Reverb Zone", "Audio", "Adds reflections while the active listener is inside the radius."),
    AimConstraint(TransformConstraint2D) => ("Aim Constraint", "Constraints", "Turns the local X axis toward a named object."),
    LookAtConstraint(TransformConstraint2D) => ("Look At Constraint", "Constraints", "Turns the local Y axis toward a named object."),
    ParentConstraint(TransformConstraint2D) => ("Parent Constraint", "Constraints", "Follows a named object's position and rotation."),
    PositionConstraint(TransformConstraint2D) => ("Position Constraint", "Constraints", "Follows a named object's position."),
    RotationConstraint(TransformConstraint2D) => ("Rotation Constraint", "Constraints", "Follows a named object's rotation."),
    ScaleConstraint(TransformConstraint2D) => ("Scale Constraint", "Constraints", "Follows a named object's scale."),
    AreaEffector2D(Effector2D) => ("Area Effector 2D", "Physics 2D", "Pushes dynamic bodies inside a local rectangle."),
    PointEffector2D(Effector2D) => ("Point Effector 2D", "Physics 2D", "Attracts or repels bodies around the effector center."),
    BuoyancyEffector2D(Effector2D) => ("Buoyancy Effector 2D", "Physics 2D", "Applies upward force and drag in a local region."),
    SurfaceEffector2D(Effector2D) => ("Surface Effector 2D", "Physics 2D", "Drives bodies along the local X axis near the surface."),
    DistanceJoint2D(Joint2D) => ("Distance Joint 2D", "Joints 2D", "Maintains distance from an anchor."),
    FixedJoint2D(Joint2D) => ("Fixed Joint 2D", "Joints 2D", "Holds a dynamic body at an anchor."),
    FrictionJoint2D(Joint2D) => ("Friction Joint 2D", "Joints 2D", "Damps relative translation between two bodies."),
    HingeJoint2D(Joint2D) => ("Hinge Joint 2D", "Joints 2D", "Pins the body to an anchor while leaving its rotation free."),
    RelativeJoint2D(Joint2D) => ("Relative Joint 2D", "Joints 2D", "Maintains an offset along the authored axis."),
    SliderJoint2D(Joint2D) => ("Slider Joint 2D", "Joints 2D", "Confines motion to an axis, with limits and optional drive."),
    SpringJoint2D(Joint2D) => ("Spring Joint 2D", "Joints 2D", "Applies a damped spring toward the rest distance."),
    TargetJoint2D(Joint2D) => ("Target Joint 2D", "Joints 2D", "Pulls the body toward a world or connected target."),
    WheelJoint2D(Joint2D) => ("Wheel Joint 2D", "Joints 2D", "Adds linear suspension and lateral drive."),
    RectTransform(RectTransform2D) => ("Rect Transform", "UI (Canvas)", "Anchors a UI rectangle to its parent."),
    Canvas(Canvas2D) => ("Canvas", "UI (Canvas)", "Renders descendant UI in screen or world space."),
    CanvasGroup(CanvasGroup2D) => ("Canvas Group", "UI (Canvas)", "Controls inherited opacity and interaction."),
    CanvasRenderer(UiVisibility) => ("Canvas Renderer", "UI (Canvas)", "Enables this object's UI graphics."),
    CanvasScaler(CanvasScaler2D) => ("Canvas Scaler", "UI (Canvas)", "Scales layout and font units against a reference size."),
    GraphicRaycaster(UiVisibility) => ("Graphic Raycaster", "UI (Canvas)", "Enables input for descendant graphics."),
    Image(CanvasImage2D) => ("Image", "UI (Canvas)", "Draws an asset image or tinted rectangle."),
    RawImage(CanvasImage2D) => ("Raw Image", "UI (Canvas)", "Draws a texture with adjustable UV bounds."),
    Mask(UiMask2D) => ("Mask", "UI (Canvas)", "Clips descendant UI to the graphic rectangle."),
    RectMask2D(UiMask2D) => ("Rect Mask 2D", "UI (Canvas)", "Clips descendant UI to a padded rectangle."),
    Button(UiControl2D) => ("Button", "UI (Canvas)", "Emits a click with an editable event ID."),
    Toggle(UiControl2D) => ("Toggle", "UI (Canvas)", "Toggles a boolean and emits its new value."),
    ToggleGroup(UiVisibility) => ("Toggle Group", "UI (Canvas)", "Enforces one selected descendant toggle."),
    Slider(UiRange2D) => ("Slider", "UI (Canvas)", "Edits a numeric value within a range."),
    Scrollbar(UiRange2D) => ("Scrollbar", "UI (Canvas)", "Controls the position of a parent scroll view."),
    ScrollRect(UiScroll2D) => ("Scroll Rect", "UI (Canvas)", "Lets users scroll overflowing descendant UI."),
    TextMeshProUGUI(CanvasText2D) => ("Text (UI)", "UI (Canvas)", "Draws sized and tinted game UI text."),
    TMP_InputField(UiControl2D) => ("Text Input", "UI (Canvas)", "Edits text and emits changes."),
    TMP_Dropdown(UiDropdown2D) => ("Dropdown", "UI (Canvas)", "Chooses a value from authored options."),
    Shadow(UiShadow2D) => ("Shadow", "UI (Canvas)", "Draws an offset shadow behind UI graphics."),
    Outline(UiShadow2D) => ("Outline", "UI (Canvas)", "Draws an outline around UI graphics."),
    AspectRatioFitter(UiAspect2D) => ("Aspect Ratio Fitter", "UI (Canvas)", "Fits the rectangle to an authored aspect ratio."),
    ContentSizeFitter(UiVisibility) => ("Content Size Fitter", "UI (Canvas)", "Sizes the UI rectangle to fit its contents."),
    LayoutElement(UiLayoutElement2D) => ("Layout Element", "UI (Canvas)", "Sets the preferred size used by layout groups."),
    HorizontalLayoutGroup(UiLayout2D) => ("Horizontal Layout Group", "UI (Canvas)", "Places children from left to right."),
    VerticalLayoutGroup(UiLayout2D) => ("Vertical Layout Group", "UI (Canvas)", "Places children from top to bottom."),
    GridLayoutGroup(UiLayout2D) => ("Grid Layout Group", "UI (Canvas)", "Places children in rows with an authored column count."),
    ParticleSystem(ParticleSystem2D) => ("Particle System", "Effects", "Emits, moves and expires 2D particles during Play Mode."),
    ParticleSystemRenderer(ParticleRenderer2D) => ("Particle System Renderer", "Effects", "Draws an emitter's live particles."),
    ParticleSystemForceField(ParticleForceField2D) => ("Particle System Force Field", "Effects", "Attracts or repels particles inside a radius."),
    LocalizeStringEvent(TranslationBinding) => ("Localize String Event", "Localization", "Sets UI text from a translation key."),
    LocalizeStringListEvent(TranslationBinding) => ("Localize String List Event", "Localization", "Sets dropdown options from translated lines."),
    LocalizeSpriteEvent(TranslationBinding) => ("Localize Sprite Event", "Localization", "Selects a sprite PNG using a translation key."),
    LocalizeTextureEvent(TranslationBinding) => ("Localize Texture Event", "Localization", "Selects a UI texture using a translation key."),
    LocalizeAudioClipEvent(TranslationBinding) => ("Localize Audio Clip Event", "Localization", "Selects an audio clip using a translation key."),
    LocalizedGameObjectEvent(TranslationBinding) => ("Localized GameObject Event", "Localization", "Controls active state using a localized true or false value."),
    GameObjectLocalizer(LocaleOverride) => ("GameObject Localizer", "Localization", "Overrides the locale for this object and its descendants."),
    CustomCollider2D(CustomCollider2D) => ("Custom Collider 2D", "Physics 2D", "Accepts individual closed polygon shapes in local coordinates."),
    CompositeCollider2D(CompositeCollider2D) => ("Composite Collider 2D", "Physics 2D", "Collects compatible child shapes under one collider owner."),
    CinemachineBrain(CameraBrain2D) => ("Camera Brain", "Cameras", "Blends between the chosen 2D cameras."),
    CinemachineCamera(VirtualCamera2D) => ("Virtual Camera", "Cameras", "Registers an orthographic camera with a priority."),
    CinemachineFollow(CameraFollow2D) => ("Camera Follow", "Cameras", "Follows a scene object with damping."),
    CinemachinePositionComposer(CameraFollow2D) => ("Camera Position Composer", "Cameras", "Frames a named target with offset and damping."),
    CinemachineConfiner2D(CameraBounds2D) => ("Camera Confiner 2D", "Cameras", "Keeps the camera view within a rectangle."),
    CinemachineCameraOffset(CameraOffset2D) => ("Camera Offset", "Cameras", "Offsets the composed camera in world units."),
    CinemachineTargetGroup(CameraTargets2D) => ("Camera Target Group", "Cameras", "Collects named targets into a group."),
    CinemachineGroupFraming(CameraFraming2D) => ("Camera Group Framing", "Cameras", "Adjusts camera center and zoom to fit a target group."),
    CinemachineImpulseSource(CameraImpulse2D) => ("Camera Impulse Source", "Cameras", "Emits a time-limited shake for nearby camera listeners."),
    CinemachineImpulseListener(CameraImpulseListener2D) => ("Camera Impulse Listener", "Cameras", "Applies nearby camera impulses to the view."),
    CinemachineBasicMultiChannelPerlin(CameraNoise2D) => ("Camera Procedural Noise", "Cameras", "Adds animated offsets to both camera axes."),
    CinemachineStateDrivenCamera(CameraShots2D) => ("State Driven Camera", "Cameras", "Selects a camera from the current clip on the subject Animator."),
    CinemachineSequencerCamera(CameraShots2D) => ("Camera Sequencer", "Cameras", "Plays a timed sequence of camera shots."),
    CinemachineMixingCamera(CameraShots2D) => ("Mixing Camera", "Cameras", "Blends authored camera positions and zoom by weight."),
    CinemachineClearShot(CameraShots2D) => ("Clear Shot Camera", "Cameras", "Chooses the closest shot with an unobstructed view past 2D boxes."),
    CinemachinePixelPerfect(CameraPixels2D) => ("Virtual Camera Pixel Perfect", "Cameras", "Snaps an orthographic camera to integer pixel zoom."),
    SplineContainer(Spline2D) => ("Spline Container", "Splines", "Stores a smooth open or closed 2D curve."),
    SplineAnimate(SplineMovement2D) => ("Spline Animate", "Splines", "Moves an object by distance along a named spline."),
    SplineInstantiate(SplineInstances2D) => ("Spline Instantiate", "Splines", "Spawns equally spaced sprites along the path."),
    CinemachineSplineDolly(SplineMovement2D) => ("Camera Spline Dolly", "Splines", "Moves the selected camera along a spline."),
    CinemachineSplineCart(SplineMovement2D) => ("Camera Spline Cart", "Splines", "Moves an object that can carry a camera or follow target."),
    SpriteShapeController(UiVisibility) => ("Sprite Shape Controller", "Splines", "Enables the Sprite Shape attached to this spline."),
    SpriteShapeRenderer(SpriteShapeStyle2D) => ("Sprite Shape Renderer", "Splines", "Draws the curve outline and optionally fills a closed shape."),
    SpriteShapeObjectPlacement(SplineInstances2D) => ("Sprite Shape Object Placement", "Splines", "Distributes sprite instances along the contour."),
    SpriteSkin(SkinAsset2D) => ("Sprite Skin", "2D Animation", "Applies a saved rig and vertex weights to the gameplay sprite."),
    IKManager2D(UiVisibility) => ("IK Manager 2D", "2D Animation", "Enables inverse kinematics for this sprite's rig."),
    CCDSolver2D(IkConfig2D) => ("CCD Solver 2D", "2D Animation", "Rotates each bone iteratively toward a target."),
    FabrikSolver2D(IkConfig2D) => ("FABRIK Solver 2D", "2D Animation", "Solves a chain with forward and backward reaching."),
    LimbSolver2D(IkConfig2D) => ("Limb Solver 2D", "2D Animation", "Solves a two-segment limb analytically."),
    PlayableDirector(PlayableDirector2D) => ("Playable Director", "Animation", "Controls the active scene Timeline's startup, speed and repetition."),
    SignalReceiver(SignalReceiver2D) => ("Signal Receiver", "Animation", "Receives a named Timeline signal and can fire an Animator trigger."),
    ShadowCaster2D(ShadowCaster2D) => ("Shadow Caster 2D", "Rendering", "Blocks light using a rectangle or the Polygon Collider outline."),
    CompositeShadowCaster2D(CompositeShadow2D) => ("Composite Shadow Caster 2D", "Rendering", "Controls the shadows of descendant casters as a group."),
    UniversalAdditionalCameraData(CameraRenderSettings2D) => ("Additional Camera Data", "Cameras", "Configures lighting, color grading and bloom for this camera."),
    Volume(ColorVolume2D) => ("Volume", "Rendering", "Applies exposure and saturation to a global or local area."),
    PositionAsUV1(UiVisibility) => ("Position As UV1", "UI (Canvas)", "Publishes the rectangle's local vertices as a second UV channel."),
    UIDocument(UiDocument2D) => ("UI Document", "UI Toolkit", "Mounts a saved RustyFur2D UI layout into this canvas."),
    PanelRenderer(UiVisibility) => ("Panel Renderer", "UI Toolkit", "Shows or hides the mounted document without changing layout data."),
    PanelInputConfiguration(UiInputPolicy) => ("Panel Input Configuration", "UI Toolkit", "Selects which inputs can reach this panel."),
    EventSystem(UiVisibility) => ("Event System", "UI Toolkit", "Enables or disables interaction across the scene UI."),
    EventTrigger(UiEventRoute) => ("Event Trigger", "UI Toolkit", "Emits a named gameplay event when the rect is clicked."),
    Physics2DRaycaster(UiEventRoute) => ("Physics 2D Raycaster", "UI Toolkit", "Reports world collider hits from Game view clicks."),
    InputSystemUIInputModule(UiActionModule) => ("Input Actions UI Module", "UI Toolkit", "Routes named input actions to submit and cancel events."),
    StandaloneInputModule(UiInputPolicy) => ("Standalone Input Module", "UI Toolkit", "Configures the scene's direct mouse and keyboard input."),
    PanelEventHandler(UiEventRoute) => ("Panel Event Handler", "UI Toolkit", "Prefixes events from this panel and its children."),
    PanelRaycaster(UiEventRoute) => ("Panel Raycaster", "UI Toolkit", "Reports pointer hits in the panel rectangle."),
    PlayerInput(UiPlayer2D) => ("Player Input", "Input", "Maps named actions to movement for a dynamic body."),
    PlayerInputManager(PlayerLimit2D) => ("Player Input Manager", "Input", "Limits active player input slots."),
    OnScreenButton(OnScreenButton2D) => ("On-Screen Button", "Input", "Holds a virtual keyboard binding while pressed."),
    OnScreenStick(OnScreenStick2D) => ("On-Screen Stick", "Input", "Converts pointer direction into virtual movement bindings."),
    TouchSimulation(UiEventRoute) => ("Touch Simulation", "Input", "Emits normalized touch events from pointer dragging."),
    VirtualMouseInput(VirtualMouse2D) => ("Virtual Mouse Input", "Input", "Moves a virtual mouse with keyboard directions."),
    MultiplayerEventSystem(UiPlayerSlot) => ("Multiplayer Event System", "Input", "Routes panel events with a local player identifier."),
    NetworkManager(NetworkManager2D) => ("Network Manager", "Networking", "Starts a local, host, or client session."),
    NetworkObject(NetworkObject2D) => ("Network Object", "Networking", "Provides an ID shared by the host and client scenes."),
    NetworkTransform(UiVisibility) => ("Network Transform", "Networking", "Replicates position, rotation and scale from the host."),
    AnticipatedNetworkTransform(AnticipatedTransform2D) => ("Anticipated Network Transform", "Networking", "Smooths and extrapolates replicated movement."),
    NetworkAnimator(UiVisibility) => ("Network Animator", "Networking", "Replicates the active Animator clip."),
    NetworkRigidbody2D(UiVisibility) => ("Network Rigidbody 2D", "Networking", "Replicates velocity and defers local physics to the host."),
    UnityTransport(NetworkTransport2D) => ("Network TCP Transport", "Networking", "Configures the RustyFur2D TCP endpoint."),
    SinglePlayerTransport(UiVisibility) => ("Single Player Transport", "Networking", "Runs this scene locally without opening sockets."),
    ScriptMachine(ScriptMachine2D) => ("Script Machine", "Visual Scripting", "Executes authored actions on startup, update or input."),
    StateMachine(StateMachine2D) => ("State Machine", "Visual Scripting", "Transitions between authored states using numeric variables."),
    Variables(VariableTable2D) => ("Variables", "Visual Scripting", "Stores numeric variables scoped to the object."),
    SceneVariables(VariableTable2D) => ("Scene Variables", "Visual Scripting", "Stores numeric variables shared across the scene."),
    StudioBankLoader(AudioBank2D) => ("Audio Event Bank", "Audio Events", "Registers native named audio events for the scene."),
    StudioEventEmitter(AudioEventEmitter2D) => ("Audio Event Emitter", "Audio Events", "Plays a named event and binds an optional volume parameter."),
    StudioGlobalParameterTrigger(AudioParameter2D) => ("Global Audio Parameter Trigger", "Audio Events", "Sets a scene-wide parameter on startup or input."),
    StudioListener(crate::audio::AudioListener2D) => ("Audio Event Listener", "Audio Events", "Adds a native listener for audio events and scene audio."),
    StudioParameterTrigger(AudioParameter2D) => ("Audio Parameter Trigger", "Audio Events", "Sets a parameter on one named emitter."),
    VideoPlayer(VideoPlayer2D) => ("Video Player", "Video", "Streams video frames onto a sprite using FFmpeg."),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayableDirector2D {
    pub autoplay: bool,
    pub looping: bool,
    pub speed: f32,
    pub duration: f32,
}

impl Default for PlayableDirector2D {
    fn default() -> Self {
        Self {
            autoplay: true,
            looping: false,
            speed: 1.0,
            duration: 2.0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignalReceiver2D {
    pub signal: String,
    pub trigger: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomCollider2D {
    pub polygons: Vec<crate::components::PolygonCollider2D>,
}

impl Default for CustomCollider2D {
    fn default() -> Self {
        Self {
            polygons: vec![crate::components::PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: vec![
                    Vec2::new(-0.5, -0.5),
                    Vec2::new(0.5, -0.5),
                    Vec2::new(0.5, 0.5),
                    Vec2::new(-0.5, 0.5),
                ],
            }],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompositeCollider2D {
    pub enabled: bool,
}

impl Default for CompositeCollider2D {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Clone, Default)]
pub struct CompoundCollider2D {
    pub(crate) fixtures:std::collections::BTreeMap<u64,crate::physics::world::Fixture2D>,
    pub polygons: Vec<crate::components::PolygonCollider2D>,
    pub edges: Vec<crate::components::EdgeCollider2D>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TranslationBinding {
    pub key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocaleOverride {
    pub locale: String,
}

macro_rules! audio_component {
    ($name:ident { $($field:ident: $default:expr => $min:expr, $max:expr;)+ }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
        pub struct $name { $(pub $field: f32),+ }

        impl Default for $name {
            fn default() -> Self { Self { $($field: $default),+ } }
        }

        impl $name {
            pub(crate) fn is_valid(self) -> bool {
                $(($min..=$max).contains(&self.$field))&&+
            }
        }
    };
}

audio_component!(AudioHighPass2D { cutoff_hz: 120.0 => 20.0, 20000.0; });
audio_component!(AudioLowPass2D { cutoff_hz: 5000.0 => 20.0, 20000.0; });
audio_component!(AudioDistortion2D { drive: 3.0 => 1.0, 20.0; wet: 0.5 => 0.0, 1.0; });
audio_component!(AudioEcho2D { delay_ms: 220.0 => 10.0, 1500.0; feedback: 0.35 => 0.0, 0.95; wet: 0.4 => 0.0, 1.0; });
audio_component!(AudioChorus2D { depth_ms: 4.0 => 0.0, 12.0; rate_hz: 0.8 => 0.1, 8.0; wet: 0.5 => 0.0, 1.0; });
audio_component!(AudioReverb2D { wet: 0.35 => 0.0, 1.0; });
audio_component!(AudioReverbZone2D { radius: 5.0 => 0.01, 1000.0; wet: 0.6 => 0.0, 1.0; });

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpriteMask2D {
    pub size: Vec2,
}

impl Default for SpriteMask2D {
    fn default() -> Self {
        Self {
            size: Vec2::splat(1.5),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SortGroup2D {
    pub layer: i16,
    pub order: i16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line2D {
    pub points: Vec<Vec2>,
    pub width: f32,
    pub color: [f32; 4],
    pub closed: bool,
}

impl Default for Line2D {
    fn default() -> Self {
        Self {
            points: vec![Vec2::new(-0.5, 0.0), Vec2::new(0.5, 0.0)],
            width: 0.07,
            color: [1.0; 4],
            closed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trail2D {
    pub lifetime: f32,
    pub min_distance: f32,
    pub width: f32,
    pub color: [f32; 4],
}

impl Default for Trail2D {
    fn default() -> Self {
        Self {
            lifetime: 0.8,
            min_distance: 0.04,
            width: 0.12,
            color: [0.4, 0.85, 1.0, 1.0],
        }
    }
}

#[derive(Default)]
pub struct TrailHistory2D {
    pub(crate) points: VecDeque<(Vec3, f32)>,
}

pub fn update_trails(world: &mut hecs::World, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    for (_, (transform, trail, history)) in
        world.query_mut::<(&crate::components::Transform, &Trail2D, &mut TrailHistory2D)>()
    {
        for (_, age) in &mut history.points {
            *age += dt;
        }
        while history
            .points
            .front()
            .is_some_and(|(_, age)| *age >= trail.lifetime)
        {
            history.points.pop_front();
        }
        let point = transform.position;
        if point.is_finite()
            && history.points.back().is_none_or(|(last, _)| {
                last.distance_squared(point) >= trail.min_distance * trail.min_distance
            })
        {
            if history.points.len() >= 256 {
                history.points.pop_front();
            }
            history.points.push_back((point, 0.0));
        }
    }
}

type LegacyGridStrings = BTreeMap<[i32; 2], BTreeMap<String, String>>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridInformation2D(pub LegacyGridStrings, pub crate::tiles::GridInformation);

// Original scenes encode just the string map. With typed properties the same
// component carries a pair (legacy strings, typed properties).
impl Serialize for GridInformation2D {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.1.is_empty() {
            self.0.serialize(serializer)
        } else {
            (&self.0, &self.1).serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for GridInformation2D {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct GridVisitor;
        impl<'de> serde::de::Visitor<'de> for GridVisitor {
            type Value = GridInformation2D;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a grid string map or a pair of string and typed properties")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let strings = LegacyGridStrings::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(GridInformation2D(strings, Default::default()))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                let (strings, typed) = Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq))?;
                Ok(GridInformation2D(strings, typed))
            }
        }
        deserializer.deserialize_any(GridVisitor)
    }
}

impl GridInformation2D {
    pub fn get(&self, cell: [i32; 2], key: &str) -> Option<&str> {
        self.0.get(&cell)?.get(key).map(String::as_str)
    }
}

#[derive(Default, PartialEq)]
pub(crate) struct SpriteRenderContext {
    pub groups: Vec<hecs::Entity>,
    pub masks: Vec<hecs::Entity>,
}

impl ObjectComponent {
    pub(crate) fn motion_rule(&self) -> Option<MotionRule> {
        use ObjectComponent::*;
        let rule = match self {
            AimConstraint(config) => MotionRule::Constraint(ConstraintKind::Aim, config.clone()),
            LookAtConstraint(config) => {
                MotionRule::Constraint(ConstraintKind::LookAt, config.clone())
            }
            ParentConstraint(config) => {
                MotionRule::Constraint(ConstraintKind::Parent, config.clone())
            }
            PositionConstraint(config) => {
                MotionRule::Constraint(ConstraintKind::Position, config.clone())
            }
            RotationConstraint(config) => {
                MotionRule::Constraint(ConstraintKind::Rotation, config.clone())
            }
            ScaleConstraint(config) => {
                MotionRule::Constraint(ConstraintKind::Scale, config.clone())
            }
            AreaEffector2D(config) => MotionRule::Effector(EffectorKind::Area, *config),
            PointEffector2D(config) => MotionRule::Effector(EffectorKind::Point, *config),
            BuoyancyEffector2D(config) => MotionRule::Effector(EffectorKind::Buoyancy, *config),
            SurfaceEffector2D(config) => MotionRule::Effector(EffectorKind::Surface, *config),
            DistanceJoint2D(config) => MotionRule::Joint(JointKind::Distance, config.clone()),
            FixedJoint2D(config) => MotionRule::Joint(JointKind::Fixed, config.clone()),
            FrictionJoint2D(config) => MotionRule::Joint(JointKind::Friction, config.clone()),
            HingeJoint2D(config) => MotionRule::Joint(JointKind::Hinge, config.clone()),
            RelativeJoint2D(config) => MotionRule::Joint(JointKind::Relative, config.clone()),
            SliderJoint2D(config) => MotionRule::Joint(JointKind::Slider, config.clone()),
            SpringJoint2D(config) => MotionRule::Joint(JointKind::Spring, config.clone()),
            TargetJoint2D(config) => MotionRule::Joint(JointKind::Target, config.clone()),
            WheelJoint2D(config) => MotionRule::Joint(JointKind::Wheel, config.clone()),
            _ => return None,
        };
        Some(rule)
    }

    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        let width = |value| (0.001..=1000.0).contains(&value);
        let color = |rgba: &[f32; 4]| rgba.iter().all(|value| (0.0..=1.0).contains(value));
        let valid = match self {
            Self::SpriteMask(mask) => width(mask.size.x) && width(mask.size.y),
            Self::SortingGroup(_) => true,
            Self::LineRenderer(line) => {
                width(line.width)
                    && color(&line.color)
                    && (2..=256).contains(&line.points.len())
                    && line
                        .points
                        .iter()
                        .all(|point| point.is_finite() && point.abs().max_element() <= 10000.0)
            }
            Self::TrailRenderer(trail) => {
                width(trail.width)
                    && color(&trail.color)
                    && (0.01..=60.0).contains(&trail.lifetime)
                    && (0.001..=100.0).contains(&trail.min_distance)
            }
            Self::GridInformation(grid) => grid
                .0
                .values()
                .all(|entries| entries.keys().all(|key| !key.trim().is_empty())),
            Self::AudioHighPassFilter(config) => config.is_valid(),
            Self::AudioLowPassFilter(config) => config.is_valid(),
            Self::AudioDistortionFilter(config) => config.is_valid(),
            Self::AudioEchoFilter(config) => config.is_valid(),
            Self::AudioChorusFilter(config) => config.is_valid(),
            Self::AudioReverbFilter(config) => config.is_valid(),
            Self::AudioReverbZone(config) => config.is_valid(),
            Self::RectTransform(config) => {
                config.size.is_finite()
                    && config.anchor_max.is_none_or(|end| end.is_finite()
                        && end.cmpge(config.anchor).all() && end.max_element() <= 1.)
                    && config.offset.is_finite()
                    && config.anchor.is_finite()
                    && config.pivot.is_finite()
                    && config.anchor.min_element() >= 0.0
                    && config.anchor.max_element() <= 1.0
                    && config.pivot.min_element() >= 0.0
                    && config.pivot.max_element() <= 1.0
            }
            Self::CanvasGroup(config) => (0.0..=1.0).contains(&config.opacity),
            Self::Canvas(config) => size_valid(config.world_size) && config.reference_pixels_per_unit.is_finite() && config.reference_pixels_per_unit > 0.,
            Self::CanvasScaler(config) => size_valid(config.reference_size),
            Self::Image(config) | Self::RawImage(config) => {
                rgba_valid(config.tint)
                    && config.pixels_per_unit.is_finite() && config.pixels_per_unit > 0.
                    && config.borders.iter().all(|v| v.is_finite() && *v >= 0.)
                    && config.uv.into_iter().all(|v| (0.0..=1.0).contains(&v))
                    && (config.path.is_empty() || crate::assets::valid_asset_path(&config.path))
            }
            Self::Mask(config) | Self::RectMask2D(config) => {
                (0.0..=10000.0).contains(&config.padding)
            }
            Self::Slider(config) | Self::Scrollbar(config) => {
                config.min.is_finite()
                    && config.max.is_finite()
                    && config.min < config.max
                    && (config.min..=config.max).contains(&config.initial)
            }
            Self::TextMeshProUGUI(config) => {
                (1.0..=512.0).contains(&config.font_size) && rgba_valid(config.color)
            }
            Self::TMP_Dropdown(config) => config.images.iter().all(|(index,image)| *index < config.options.len() && rgba_valid(image.tint) && image.uv.into_iter().all(|v| (0.0..=1.0).contains(&v)) && (image.path.is_empty() || crate::assets::valid_asset_path(&image.path))),
            Self::Shadow(config) | Self::Outline(config) => {
                config.offset.is_finite() && rgba_valid(config.color)
            }
            Self::AspectRatioFitter(config) => (0.01..=100.0).contains(&config.ratio),
            Self::LayoutElement(config) => config.sources().all(|source| source.valid()),
            Self::HorizontalLayoutGroup(config)
            | Self::VerticalLayoutGroup(config)
            | Self::GridLayoutGroup(config) => {
                (0.0..=1000.0).contains(&config.spacing) && (1..=32).contains(&config.columns)
                    && config.cell_size.is_none_or(|size| size.is_finite() && size.min_element() >= 0. && size.max_element() <= 16384.)
                    && [config.padding_start, config.padding_end].iter().all(|p| p.is_finite() && p.abs().max_element() <= 16384.)
            }
            Self::ParticleSystem(config) => config.valid(),
            Self::ParticleSystemRenderer(config) => {
                width(config.size) && color(&config.color) && config.valid_curves()
            }
            Self::ParticleSystemForceField(config) => {
                (0.01..=10000.0).contains(&config.radius)
                    && (-2000.0..=2000.0).contains(&config.strength)
            }
            Self::CustomCollider2D(config) => {
                (1..=64).contains(&config.polygons.len())
                    && config
                        .polygons
                        .iter()
                        .all(|polygon| polygon.validate().is_ok())
            }
            Self::CinemachineBrain(config) => (0.0..=10.0).contains(&config.blend_seconds),
            Self::CinemachineCamera(config) => (0.1..=150.0).contains(&config.height),
            Self::CinemachineFollow(config) | Self::CinemachinePositionComposer(config) => {
                config.offset.is_finite() && (0.0..=1000.0).contains(&config.damping)
            }
            Self::CinemachineConfiner2D(config) => {
                config.half_size.is_finite()
                    && config.half_size.min_element() > 0.0
                    && config.center.is_finite()
            }
            Self::CinemachineCameraOffset(config) => config.offset.is_finite(),
            Self::CinemachineGroupFraming(config) => {
                (0.0..=1000.0).contains(&config.padding)
                    && (0.1..=150.0).contains(&config.minimum)
                    && (config.minimum..=150.0).contains(&config.maximum)
            }
            Self::CinemachineImpulseSource(config) => {
                (0.0..=100.0).contains(&config.amplitude)
                    && (0.01..=100.0).contains(&config.frequency)
                    && (0.01..=30.0).contains(&config.duration)
            }
            Self::CinemachineImpulseListener(config) => {
                (0.0..=100.0).contains(&config.strength)
                    && (0.01..=10000.0).contains(&config.radius)
            }
            Self::CinemachineBasicMultiChannelPerlin(config) => {
                (0.0..=100.0).contains(&config.amplitude)
                    && (0.01..=100.0).contains(&config.frequency)
            }
            Self::CinemachineStateDrivenCamera(config)
            | Self::CinemachineSequencerCamera(config)
            | Self::CinemachineMixingCamera(config)
            | Self::CinemachineClearShot(config) => config
                .shots
                .iter()
                .all(|shot| (0.0..=1000.0).contains(&shot.value)),
            Self::CinemachinePixelPerfect(config) => (1..=512).contains(&config.pixels_per_unit),
            Self::SplineContainer(config) => config.valid(),
            Self::SplineAnimate(config)
            | Self::CinemachineSplineDolly(config)
            | Self::CinemachineSplineCart(config) => config.valid(),
            Self::SplineInstantiate(config) | Self::SpriteShapeObjectPlacement(config) => {
                (1..=256).contains(&config.count)
                    && config.size.is_finite()
                    && config.size.min_element() > 0.0
                    && rgba_valid(config.color)
                    && rgba_valid(config.uv)
            }
            Self::SpriteShapeRenderer(config) => config.valid(),
            Self::LegacyAnimation(config)=>config.asset.is_empty() || crate::assets::valid_asset_path(&config.asset) && std::path::Path::new(&config.asset).extension().is_some_and(|ext|ext.eq_ignore_ascii_case(crate::animation::Animator2D::EXTENSION)),
            Self::SpriteSkin(config) => crate::assets::valid_asset_path(&config.asset),
            Self::PlayableDirector(config) => {
                (0.1..=4.0).contains(&config.speed) && (0.1..=3600.0).contains(&config.duration)
            }
            Self::ShadowCaster2D(config) => {
                config.size.is_finite()
                    && config.size.min_element() > 0.0
                    && (0.0..=1.0).contains(&config.opacity)
            }
            Self::CompositeShadowCaster2D(config) => (0.0..=1.0).contains(&config.opacity),
            Self::UniversalAdditionalCameraData(config) => config.valid(),
            Self::Volume(config) => {
                (0.01..=10000.0).contains(&config.radius)
                    && (-8.0..=8.0).contains(&config.exposure)
                    && (0.0..=4.0).contains(&config.saturation)
                    && (0.0..=1.0).contains(&config.weight)
            }
            Self::UIDocument(config) => crate::assets::valid_asset_path(&config.layout),
            Self::PlayerInput(config) => {
                (1..=8).contains(&config.player)
                    && config.gamepad <= 4
                    && (0.0..=1000.0).contains(&config.speed)
            }
            Self::PlayerInputManager(config) => (1..=8).contains(&config.maximum),
            Self::MultiplayerEventSystem(config) => (1..=8).contains(&config.player),
            Self::OnScreenStick(config) => (0.0..=0.9).contains(&config.dead_zone),
            Self::VirtualMouseInput(config) => (1.0..=10000.0).contains(&config.speed),
            Self::NetworkManager(config) => (1.0..=120.0).contains(&config.update_rate),
            Self::NetworkObject(config) => config.id.len() <= 128,
            Self::UnityTransport(config) => {
                config.endpoint.parse::<std::net::SocketAddr>().is_ok()
                    && config.authentication_env.len() <= 64
                    && config
                        .authentication_env
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            }
            Self::AnticipatedNetworkTransform(config) => {
                (0.0..=1.0).contains(&config.seconds) && (0.0..=1000.0).contains(&config.smoothing)
            }
            Self::ScriptMachine(config) => valid_rules(config),
            Self::StateMachine(config) => valid_states(config),
            Self::Variables(config) | Self::SceneVariables(config) => valid_table(config),
            Self::StudioBankLoader(config) => config.0.iter().all(|event| {
                (event.clip.is_empty() || crate::assets::valid_asset_path(&event.clip))
                    && (0.0..=1.0).contains(&event.volume)
            }),
            Self::StudioListener(config) => config.validate().is_ok(),
            Self::VideoPlayer(config) => config.valid(),
            Self::StudioGlobalParameterTrigger(config) | Self::StudioParameterTrigger(config) => {
                (0.0..=1.0).contains(&config.value)
            }
            Self::CCDSolver2D(config)
            | Self::FabrikSolver2D(config)
            | Self::LimbSolver2D(config) => {
                u16::try_from(config.root).is_ok() && u16::try_from(config.tip).is_ok() && (1..=64).contains(&config.iterations)
            }
            _ => self.motion_rule().is_none_or(|rule| match rule {
                MotionRule::Constraint(_, config) => config.valid(),
                MotionRule::Effector(_, config) => config.valid(),
                MotionRule::Joint(_, config) | MotionRule::ManagedJoint(_,_,config, _) => config.valid(),
            }),
        };
        anyhow::ensure!(valid, "Invalid {} settings", self.kind().metadata().1);
        Ok(())
    }

    pub(crate) fn spawn(&self, world: &mut hecs::World, entity: hecs::Entity) {
        let result = match self {
            Self::LegacyAnimation(_)=>world.insert_one(entity,crate::animation::legacy::LegacyAnimation2D::default()),
            Self::SpriteMask(component) => world.insert_one(entity, *component),
            Self::SortingGroup(component) => world.insert_one(entity, *component),
            Self::LineRenderer(component) => world.insert_one(entity, component.clone()),
            Self::TrailRenderer(component) => {
                world.insert(entity, (*component, TrailHistory2D::default()))
            }
            Self::GridInformation(component) => world.insert_one(entity, component.clone()),
            Self::AudioHighPassFilter(component) => world.insert_one(entity, *component),
            Self::AudioLowPassFilter(component) => world.insert_one(entity, *component),
            Self::AudioDistortionFilter(component) => world.insert_one(entity, *component),
            Self::AudioEchoFilter(component) => world.insert_one(entity, *component),
            Self::AudioChorusFilter(component) => world.insert_one(entity, *component),
            Self::AudioReverbFilter(component) => world.insert_one(entity, *component),
            Self::AudioReverbZone(component) => world.insert_one(entity, *component),
            Self::ParticleSystem(component) => {
                world.insert(entity, (*component, ParticleState2D::default()))
            }
            Self::ParticleSystemRenderer(component) => world.insert_one(entity, component.clone()),
            Self::ParticleSystemForceField(component) => world.insert_one(entity, *component),
            Self::CustomCollider2D(component) => world.insert_one(
                entity,
                CompoundCollider2D {
                    fixtures:Default::default(),
                    polygons: component.polygons.clone(),
                    edges: Vec::new(),
                },
            ),
            Self::CinemachineImpulseSource(component) => {
                world.insert(entity, (component.clone(), CameraImpulseState::default()))
            }
            Self::SplineContainer(component) => world.insert_one(entity, component.clone()),
            Self::SpriteShapeController(component) => {
                world.insert_one(entity, ShapeEnabled(component.enabled))
            }
            Self::SpriteShapeRenderer(component) => world.insert_one(entity, *component),
            Self::ShadowCaster2D(component) => world.insert_one(entity, *component),
            Self::CompositeShadowCaster2D(component) => world.insert_one(entity, *component),
            Self::Volume(component) => world.insert_one(entity, *component),
            Self::PlayerInput(component) => world.insert_one(entity, component.clone()),
            Self::PlayerInputManager(component) => world.insert_one(entity, *component),
            Self::NetworkManager(component) => world.insert_one(entity, *component),
            Self::NetworkObject(component) => world.insert_one(entity, component.clone()),
            Self::NetworkTransform(config) if config.enabled => {
                world.insert_one(entity, ReplicateTransform2D)
            }
            Self::NetworkAnimator(config) if config.enabled => {
                world.insert_one(entity, ReplicateAnimator2D)
            }
            Self::NetworkRigidbody2D(config) if config.enabled => {
                world.insert_one(entity, ReplicateBody2D)
            }
            Self::AnticipatedNetworkTransform(component) => world.insert_one(entity, *component),
            Self::UnityTransport(component) => world.insert_one(entity, component.clone()),
            Self::SinglePlayerTransport(config) if config.enabled => {
                world.insert_one(entity, LocalTransport2D)
            }
            Self::ScriptMachine(config) => {
                world.insert(entity, (config.clone(), ScriptStarted::default()))
            }
            Self::StateMachine(config) => {
                world.insert(entity, (config.clone(), StateMachineRuntime::default()))
            }
            Self::Variables(config) => world.insert_one(entity, ObjectVariables2D(config.clone())),
            Self::SceneVariables(config) => {
                world.insert_one(entity, SharedVariables2D(config.clone()))
            }
            Self::StudioGlobalParameterTrigger(config) => {
                world.insert_one(entity, GlobalParameter2D(config.clone()))
            }
            Self::StudioParameterTrigger(config) => {
                world.insert_one(entity, LocalParameter2D(config.clone()))
            }
            Self::StudioListener(config) => world.insert_one(entity, *config),
            Self::VideoPlayer(config) => world.insert(
                entity,
                (config.clone(), VideoPlayback2D::new(config.autoplay)),
            ),
            _ => return,
        };
        result.expect("New entity exists");
    }
}
