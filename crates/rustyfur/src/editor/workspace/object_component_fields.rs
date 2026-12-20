use super::*;
use crate::canvas::{UiControl2D, UiRange2D};
use crate::object_components::ObjectComponent;

pub(super) fn fields(
    ui: &mut egui::Ui,
    components: &mut [ObjectComponent],
    input_maps: &crate::project_data::InputMaps,
) {
    for component in components {
        let is_canvas_image = matches!(component, ObjectComponent::Image(_));
        let is_hinge = matches!(component, ObjectComponent::HingeJoint2D(_));
        let angular_motor = is_hinge || matches!(component,ObjectComponent::WheelJoint2D(_));
        egui::CollapsingHeader::new(component.kind().metadata().1).show(ui, |ui| match component {
            ObjectComponent::RectTransform(config) => {
                pair(ui, "Anchor", &mut config.anchor, 0.0..=1.0);
                let mut stretch = config.anchor_max.is_some();
                if ui.checkbox(&mut stretch, "Stretch anchors").changed() {
                    config.anchor_max = stretch.then_some(config.anchor);
                }
                if let Some(end) = &mut config.anchor_max {
                    pair(ui, "Anchor max", end, 0.0..=1.0);
                    *end = end.max(config.anchor);
                }
                pair(ui, "Pivot", &mut config.pivot, 0.0..=1.0);
                pair(ui, "Offset", &mut config.offset, -16384.0..=16384.0);
                pair(ui, "Size delta", &mut config.size, -16384.0..=16384.0);
            }
            ObjectComponent::PositionAsUV1(config)
            | ObjectComponent::PanelRenderer(config)
            | ObjectComponent::EventSystem(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
            }
            ObjectComponent::UIDocument(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.layout)
                        .hint_text("UI layout path relative to Assets"),
                );
            }
            ObjectComponent::PanelInputConfiguration(config)
            | ObjectComponent::StandaloneInputModule(config) => {
                ui.checkbox(&mut config.pointer, "Pointer");
                ui.checkbox(&mut config.keyboard, "Keyboard");
            }
            ObjectComponent::EventTrigger(config)
            | ObjectComponent::Physics2DRaycaster(config)
            | ObjectComponent::PanelEventHandler(config)
            | ObjectComponent::PanelRaycaster(config)
            | ObjectComponent::TouchSimulation(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.event)
                        .hint_text("Event ID or panel prefix"),
                );
            }
            ObjectComponent::InputSystemUIInputModule(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.submit).hint_text("Submit action"));
                ui.add(egui::TextEdit::singleline(&mut config.cancel).hint_text("Cancel action"));
            }
            ObjectComponent::PlayerInput(config) => {
                let mut enabled = config.component_enabled;
                if ui.checkbox(&mut enabled, "Component enabled").changed() { config.set_component_enabled(enabled); }
                let mut active = config.enabled;
                if ui.checkbox(&mut active, "Input active").changed() {
                    if active { config.activate_input(); } else { config.deactivate_input(); }
                }
                ui.add(
                    egui::DragValue::new(&mut config.player)
                        .range(1..=8)
                        .prefix("Player "),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut config.action_prefix)
                        .hint_text("Action prefix"),
                );
                egui::ComboBox::from_label("Input map")
                    .selected_text(if config.input_map.is_empty() {
                        "Active project map"
                    } else {
                        config.input_map.as_str()
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut config.input_map,
                            String::new(),
                            "Active project map",
                        );
                        for name in input_maps.maps.keys() {
                            ui.selectable_value(&mut config.input_map, name.clone(), name);
                        }
                    });
                if !input_maps.control_schemes.is_empty() || config.control_scheme.is_some() {
                    egui::ComboBox::from_label("Control scheme")
                        .selected_text(config.control_scheme.as_deref().unwrap_or("Single device"))
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(config.control_scheme.is_none(), "Single device")
                                .clicked()
                            {
                                config.control_scheme = None;
                                config.paired_devices.clear();
                            }
                            for scheme in &input_maps.control_schemes {
                                if ui
                                    .selectable_label(
                                        config.control_scheme.as_ref() == Some(&scheme.name),
                                        &scheme.name,
                                    )
                                    .clicked()
                                {
                                    let devices = config.paired_devices.clone();
                                    let _ =
                                        config.switch_named_control_scheme(input_maps, &scheme.name, &devices);
                                }
                            }
                        });
                }
                if config.control_scheme.is_some() {
                    use crate::input::InputDevice2D;
                    let builtin = [
                        InputDevice2D::Keyboard,
                        InputDevice2D::Mouse,
                        InputDevice2D::Touchscreen,
                    ]
                    .into_iter()
                    .chain((1..=4).map(InputDevice2D::Gamepad));
                    for device in builtin {
                        let mut paired = config.paired_devices.contains(&device);
                        if ui.checkbox(&mut paired, format!("{device:?}")).changed() {
                            if paired {
                                config.paired_devices.push(device);
                            } else {
                                config.paired_devices.retain(|d| *d != device);
                            }
                        }
                    }
                } else {
                    egui::ComboBox::from_label("Input device")
                        .selected_text(if config.gamepad == 0 {
                            "Keyboard".into()
                        } else {
                            format!("Gamepad {}", config.gamepad)
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut config.gamepad, 0, "Keyboard");
                            for slot in 1..=4 {
                                ui.selectable_value(&mut config.gamepad, slot, format!("Gamepad {slot}"));
                            }
                        });
                }
                slider(ui, &mut config.speed, 0.0..=1000.0, "Speed", false);
            }
            ObjectComponent::PlayerInputManager(config) => {
                ui.add(
                    egui::DragValue::new(&mut config.maximum)
                        .range(1..=8)
                        .prefix("Max players "),
                );
            }
            ObjectComponent::MultiplayerEventSystem(config) => {
                ui.add(
                    egui::DragValue::new(&mut config.player)
                        .range(1..=8)
                        .prefix("Player "),
                );
            }
            ObjectComponent::OnScreenButton(config) => {
                ui.text_edit_singleline(&mut config.label);
                key_field(ui, "Key", &mut config.key);
            }
            ObjectComponent::OnScreenStick(config) => {
                key_field(ui, "Up", &mut config.up);
                key_field(ui, "Down", &mut config.down);
                key_field(ui, "Left", &mut config.left);
                key_field(ui, "Right", &mut config.right);
                slider(ui, &mut config.dead_zone, 0.0..=0.9, "Dead zone", false);
            }
            ObjectComponent::VirtualMouseInput(config) => {
                ui.label("Arrow keys move the virtual pointer.");
                key_field(ui, "Click key", &mut config.click);
                slider(ui, &mut config.speed, 1.0..=10000.0, "Speed", true);
            }
            ObjectComponent::NetworkManager(config) => {
                use crate::network::NetworkMode;
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut config.mode, NetworkMode::Local, "Local");
                    ui.selectable_value(&mut config.mode, NetworkMode::Host, "Host");
                    ui.selectable_value(&mut config.mode, NetworkMode::Client, "Client");
                });
                slider(
                    ui,
                    &mut config.update_rate,
                    1.0..=120.0,
                    "Updates / second",
                    false,
                );
            }
            ObjectComponent::NetworkObject(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.id)
                        .char_limit(32)
                        .hint_text("Shared ID, empty uses object name"),
                );
                ui.checkbox(&mut config.spawn_on_clients, "Spawn on clients");
                ui.checkbox(
                    &mut config.replicate_variables,
                    "Replicate numeric variables",
                );
            }
            ObjectComponent::NetworkTransform(config)
            | ObjectComponent::NetworkAnimator(config)
            | ObjectComponent::NetworkRigidbody2D(config)
            | ObjectComponent::SinglePlayerTransport(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
            }
            ObjectComponent::AnticipatedNetworkTransform(config) => {
                slider(
                    ui,
                    &mut config.seconds,
                    0.0..=1.0,
                    "Prediction seconds",
                    false,
                );
                slider(ui, &mut config.smoothing, 0.0..=1000.0, "Smoothing", false);
            }
            ObjectComponent::UnityTransport(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.authentication_env)
                        .char_limit(64)
                        .hint_text("Shared-secret environment variable (optional)"),
                );
                let id = ui.id().with("endpoint");
                let mut text = ui
                    .data_mut(|data| data.get_temp::<String>(id))
                    .unwrap_or_else(|| config.endpoint.clone());
                ui.add(egui::TextEdit::singleline(&mut text).hint_text("IP address and port"));
                if ui
                    .add_enabled(
                        text.parse::<std::net::SocketAddr>().is_ok(),
                        egui::Button::new("Apply Endpoint"),
                    )
                    .clicked()
                {
                    config.endpoint = text.clone();
                }
                ui.data_mut(|data| data.insert_temp(id, text));
                ui.label(&config.endpoint);
            }
            ObjectComponent::ScriptMachine(config) => super::logic_fields::scripts(ui, config),
            ObjectComponent::StateMachine(config) => super::logic_fields::states(ui, config),
            ObjectComponent::Variables(config) | ObjectComponent::SceneVariables(config) => {
                super::logic_fields::variables(ui, config)
            }
            ObjectComponent::StudioBankLoader(config) => {
                super::logic_fields::audio_bank(ui, config)
            }
            ObjectComponent::StudioEventEmitter(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.event).hint_text("Bank event name"));
                ui.add(
                    egui::TextEdit::singleline(&mut config.volume_parameter)
                        .hint_text("Optional volume parameter"),
                );
                ui.checkbox(&mut config.play_on_awake, "Play on Awake");
            }
            ObjectComponent::StudioGlobalParameterTrigger(config)
            | ObjectComponent::StudioParameterTrigger(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.name).hint_text("Parameter name"));
                ui.add(
                    egui::TextEdit::singleline(&mut config.target).hint_text("Local emitter name"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut config.action)
                        .hint_text("Input action, empty for startup"),
                );
                slider(ui, &mut config.value, 0.0..=1.0, "Value", false);
            }
            ObjectComponent::StudioListener(config) => {
                slider(ui, &mut config.volume, 0.0..=1.0, "Volume", false);
                ui.add(egui::DragValue::new(&mut config.priority).prefix("Priority "));
            }
            ObjectComponent::VideoPlayer(config) => {
                let id = ui.id().with("video_asset");
                let mut path = ui
                    .data_mut(|data| data.get_temp::<String>(id))
                    .unwrap_or_else(|| config.clip.clone());
                ui.add(
                    egui::TextEdit::singleline(&mut path)
                        .hint_text("Video file relative to Assets"),
                );
                if ui
                    .add_enabled(
                        path.is_empty()
                            || (crate::assets::valid_asset_path(&path)
                                && crate::video::VideoPlayer2D::is_video(Path::new(&path))),
                        egui::Button::new("Apply Video Path"),
                    )
                    .clicked()
                {
                    config.clip.clone_from(&path);
                }
                ui.data_mut(|data| data.insert_temp(id, path));
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut config.width)
                            .range(16..=1920)
                            .prefix("Width "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut config.height)
                            .range(16..=1080)
                            .prefix("Height "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut config.fps)
                            .range(1..=60)
                            .prefix("FPS "),
                    );
                });
                ui.checkbox(&mut config.autoplay, "Play on Awake");
                ui.checkbox(&mut config.looping, "Loop");
            }
            ObjectComponent::Canvas(config) => {
                ui.add(egui::DragValue::new(&mut config.reference_pixels_per_unit).range(0.01..=100000.).prefix("Reference pixels per unit "));
                ui.checkbox(&mut config.enabled, "Enabled");
                ui.checkbox(&mut config.world_space, "World Space");
                if config.world_space {
                    pair(ui, "World size", &mut config.world_size, 0.1..=1000.0);
                }
            }
            ObjectComponent::CanvasRenderer(config)
            | ObjectComponent::GraphicRaycaster(config)
            | ObjectComponent::ToggleGroup(config)
            | ObjectComponent::ContentSizeFitter(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
            }
            ObjectComponent::CanvasGroup(config) => {
                slider(ui, &mut config.opacity, 0.0..=1.0, "Opacity", false);
                ui.checkbox(&mut config.interactable, "Interactable");
            }
            ObjectComponent::CanvasScaler(config) => {
                pair(
                    ui,
                    "Reference resolution",
                    &mut config.reference_size,
                    1.0..=16384.0,
                );
            }
            ObjectComponent::Image(config) | ObjectComponent::RawImage(config) => {
                if is_canvas_image {
                    use crate::canvas::CanvasImageMode::*;
                    ui.horizontal(|ui| {
                        for mode in [Simple,Sliced,Tiled] { ui.selectable_value(&mut config.mode,mode,format!("{mode:?}")); }
                    });
                    ui.add(egui::DragValue::new(&mut config.pixels_per_unit).range(0.01..=100000.).prefix("Sprite pixels per unit "));
                    if config.mode != Simple {
                        for (v,label) in config.borders.iter_mut().zip(["Left border ", "Right border ", "Bottom border ", "Top border "]) {
                            ui.add(egui::DragValue::new(v).range(0.0..=16384.).prefix(label).suffix(" px"));
                        }
                    }
                }
                ui.add(
                    egui::TextEdit::singleline(&mut config.path).hint_text("Path inside Assets"),
                );
                ui.color_edit_button_rgba_unmultiplied(&mut config.tint);
                ui.horizontal_wrapped(|ui| {
                    for (index, coordinate) in config.uv.iter_mut().enumerate() {
                        ui.add(
                            egui::DragValue::new(coordinate)
                                .range(0.0..=1.0)
                                .speed(0.01)
                                .prefix(["U0 ", "V0 ", "U1 ", "V1 "][index]),
                        );
                    }
                });
            }
            ObjectComponent::Mask(config) | ObjectComponent::RectMask2D(config) => {
                ui.add(
                    egui::DragValue::new(&mut config.padding)
                        .range(0.0..=10000.0)
                        .prefix("Padding "),
                );
            }
            ObjectComponent::Button(config)
            | ObjectComponent::Toggle(config)
            | ObjectComponent::TMP_InputField(config) => {
                control_fields(ui, config);
            }
            ObjectComponent::Slider(config) | ObjectComponent::Scrollbar(config) => {
                range_fields(ui, config);
            }
            ObjectComponent::ScrollRect(config) => {
                ui.checkbox(&mut config.horizontal, "Horizontal");
                ui.checkbox(&mut config.vertical, "Vertical");
            }
            ObjectComponent::TextMeshProUGUI(config) => {
                ui.text_edit_multiline(&mut config.text);
                slider(ui, &mut config.font_size, 1.0..=512.0, "Font size", true);
                ui.color_edit_button_rgba_unmultiplied(&mut config.color);
            }
            ObjectComponent::TMP_Dropdown(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.event_id).hint_text("Event ID"));
                let mut text = config.options.join("\n");
                if ui.text_edit_multiline(&mut text).changed() {
                    let options: Vec<_> = text.split('\n').map(str::to_owned).collect();
                    config.replace_labels(options);
                }
                ui.collapsing("Option images", |ui| {
                    for (i,label) in config.options.iter().enumerate() {
                        let mut path = config.images.get(&i).map(|v| v.path.clone()).unwrap_or_default();
                        ui.horizontal(|ui| {
                            ui.label(format!("{} {}",i+1,label));
                            if ui.text_edit_singleline(&mut path).changed() {
                                if path.is_empty() { config.images.remove(&i); }
                                else { config.images.entry(i).or_default().path = path; }
                            }
                        });
                    }
                });
            }
            ObjectComponent::Shadow(config) | ObjectComponent::Outline(config) => {
                pair(ui, "Offset", &mut config.offset, -50.0..=50.0);
                ui.color_edit_button_rgba_unmultiplied(&mut config.color);
            }
            ObjectComponent::AspectRatioFitter(config) => {
                slider(ui, &mut config.ratio, 0.01..=100.0, "Aspect ratio", true);
            }
            ObjectComponent::LayoutElement(config) => {
                layout_source_fields(ui, &mut config.enabled, &mut config.priority, &mut config.minimum, &mut config.preferred);
                let mut remove = None;
                for (i, source) in config.additional_sources.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.separator();
                        layout_source_fields(ui, &mut source.enabled, &mut source.priority, &mut source.minimum, &mut source.preferred);
                        if ui.button("Remove size source").clicked() { remove = Some(i); }
                    });
                }
                if let Some(i) = remove { config.additional_sources.remove(i); }
                if ui.button("Add size source").clicked() { config.additional_sources.push(Default::default()); }
            }
            ObjectComponent::HorizontalLayoutGroup(config)
            | ObjectComponent::VerticalLayoutGroup(config) => {
                pair(ui, "Left / top padding", &mut config.padding_start, -16384.0..=16384.0);
                pair(ui, "Right / bottom padding", &mut config.padding_end, -16384.0..=16384.0);
                ui.add(
                    egui::DragValue::new(&mut config.spacing)
                        .range(0.0..=1000.0)
                        .prefix("Spacing "),
                );
            }
            ObjectComponent::GridLayoutGroup(config) => {
                pair(ui, "Left / top padding", &mut config.padding_start, -16384.0..=16384.0);
                pair(ui, "Right / bottom padding", &mut config.padding_end, -16384.0..=16384.0);
                let mut fixed = config.cell_size.is_some();
                if ui.checkbox(&mut fixed, "Fixed cell size").changed() { config.cell_size = fixed.then_some(Vec2::splat(100.)); }
                if let Some(size) = &mut config.cell_size { pair(ui, "Cell size", size, 0.0..=16384.0); }
                ui.add(
                    egui::DragValue::new(&mut config.spacing)
                        .range(0.0..=1000.0)
                        .prefix("Spacing "),
                );
                ui.add(
                    egui::DragValue::new(&mut config.columns)
                        .range(1..=32)
                        .prefix("Columns "),
                );
            }
            ObjectComponent::ParticleSystem(config) => particle_fields(ui, config),
            ObjectComponent::ParticleSystemRenderer(config) => {
                width_and_color(ui, &mut config.size, &mut config.color);
                super::curve_editor::lifetime(
                    ui,
                    "Size over lifetime",
                    &mut config.size_over_lifetime,
                    1.0,
                );
                super::curve_editor::lifetime(
                    ui,
                    "Opacity over lifetime",
                    &mut config.opacity_over_lifetime,
                    0.0,
                );
            }
            ObjectComponent::ParticleSystemForceField(config) => {
                slider(ui, &mut config.radius, 0.01..=10000.0, "Radius", true);
                slider(
                    ui,
                    &mut config.strength,
                    -2000.0..=2000.0,
                    "Repel / attract",
                    false,
                );
            }
            ObjectComponent::LocalizeStringEvent(binding)
            | ObjectComponent::LocalizeStringListEvent(binding)
            | ObjectComponent::LocalizeSpriteEvent(binding)
            | ObjectComponent::LocalizeTextureEvent(binding)
            | ObjectComponent::LocalizeAudioClipEvent(binding)
            | ObjectComponent::LocalizedGameObjectEvent(binding) => {
                ui.add(egui::TextEdit::singleline(&mut binding.key).hint_text("Translation key"));
            }
            ObjectComponent::GameObjectLocalizer(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.locale).hint_text("Locale override"));
            }
            ObjectComponent::CompositeCollider2D(config) => {
                ui.checkbox(&mut config.enabled, "Collect compatible child shapes");
            }
            ObjectComponent::CinemachineBrain(config) => {
                slider(
                    ui,
                    &mut config.blend_seconds,
                    0.0..=10.0,
                    "Blend seconds",
                    false,
                );
            }
            ObjectComponent::CinemachineCamera(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
                ui.add(egui::DragValue::new(&mut config.priority).prefix("Priority "));
                slider(ui, &mut config.height, 0.1..=150.0, "Camera height", true);
            }
            ObjectComponent::CinemachineFollow(config)
            | ObjectComponent::CinemachinePositionComposer(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.target)
                        .hint_text("Unique target object name"),
                );
                slider(ui, &mut config.damping, 0.0..=1000.0, "Damping", false);
                pair(ui, "Offset", &mut config.offset, -1000.0..=1000.0);
            }
            ObjectComponent::CinemachineConfiner2D(config) => {
                pair(ui, "Center offset", &mut config.center, -1000.0..=1000.0);
                pair(ui, "Half size", &mut config.half_size, 0.01..=1000.0);
            }
            ObjectComponent::CinemachineCameraOffset(config) => {
                pair(ui, "Offset", &mut config.offset, -1000.0..=1000.0);
            }
            ObjectComponent::CinemachineTargetGroup(config) => {
                let mut targets = config.targets.join("\n");
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut targets)
                            .hint_text("One object name per line"),
                    )
                    .changed()
                {
                    config.targets = targets.split('\n').map(str::to_owned).collect();
                }
            }
            ObjectComponent::CinemachineGroupFraming(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.target_group)
                        .hint_text("Target group object name"),
                );
                slider(ui, &mut config.padding, 0.0..=1000.0, "Padding", false);
                ui.add(
                    egui::DragValue::new(&mut config.minimum)
                        .range(0.1..=config.maximum)
                        .prefix("Minimum zoom "),
                );
                ui.add(
                    egui::DragValue::new(&mut config.maximum)
                        .range(config.minimum..=150.0)
                        .prefix("Maximum zoom "),
                );
            }
            ObjectComponent::CinemachineImpulseSource(config) => {
                slider(ui, &mut config.amplitude, 0.0..=100.0, "Amplitude", false);
                slider(ui, &mut config.frequency, 0.01..=100.0, "Frequency", true);
                slider(ui, &mut config.duration, 0.01..=30.0, "Duration", true);
            }
            ObjectComponent::CinemachineImpulseListener(config) => {
                slider(ui, &mut config.strength, 0.0..=100.0, "Strength", false);
                slider(ui, &mut config.radius, 0.01..=10000.0, "Radius", true);
            }
            ObjectComponent::CinemachineBasicMultiChannelPerlin(config) => {
                slider(ui, &mut config.amplitude, 0.0..=100.0, "Amplitude", false);
                slider(ui, &mut config.frequency, 0.01..=100.0, "Frequency", true);
            }
            ObjectComponent::CinemachineStateDrivenCamera(config)
            | ObjectComponent::CinemachineSequencerCamera(config)
            | ObjectComponent::CinemachineMixingCamera(config)
            | ObjectComponent::CinemachineClearShot(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.subject)
                        .hint_text("Subject object for state or visibility"),
                );
                let mut remove = None;
                for (index, shot) in config.shots.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut shot.camera)
                                .hint_text("Camera object name"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut shot.state).hint_text("Animator clip"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut shot.value)
                                .range(0.0..=1000.0)
                                .prefix("Seconds / weight "),
                        );
                        if ui.small_button("Remove Shot").clicked() {
                            remove = Some(index);
                        }
                    });
                }
                if let Some(index) = remove {
                    config.shots.remove(index);
                }
                if ui.button("Add Shot").clicked() {
                    config.shots.push(Default::default());
                }
            }
            ObjectComponent::CinemachinePixelPerfect(config) => {
                ui.add(
                    egui::DragValue::new(&mut config.pixels_per_unit)
                        .range(1..=512)
                        .prefix("Pixels per unit "),
                );
            }
            ObjectComponent::SplineContainer(config) => {
                ui.checkbox(&mut config.closed, "Closed");
                ui.collapsing("Edge sprites", |ui| {
                    for (i, uv) in config.edge_sprites.iter_mut().enumerate() {
                        ui.push_id(i, |ui| {
                            ui.label(format!("Sprite {i}"));
                            atlas_bounds(ui, uv);
                        });
                    }
                    if ui.button("Add edge sprite").clicked() {
                        config.edge_sprites.push([0.,0.,1.,1.]);
                    }
                    if !config.edge_sprites.is_empty() && ui.button("Remove last edge sprite").clicked() {
                        config.edge_sprites.pop();
                    }
                });
                let mut remove = None;
                let count = config.point_count();
                for index in 0..count {
                    ui.push_id(index, |ui| {
                        let mut position = config.points[index];
                        pair(ui, "Point", &mut position, f32::MIN..=f32::MAX);
                        if position != config.points[index] {
                            let _ = config.set_position(index, position);
                        }
                        let mut node = config.node(index).unwrap();
                        let before = node;
                        ui.add(egui::DragValue::new(&mut node.depth).prefix("Draw depth "));
                        use crate::spline::TangentMode2D;
                        egui::ComboBox::from_id_salt("tangent")
                            .selected_text(format!("{:?}", node.mode))
                            .show_ui(ui, |ui| {
                                for mode in [
                                    TangentMode2D::Automatic,
                                    TangentMode2D::Linear,
                                    TangentMode2D::Continuous,
                                    TangentMode2D::Broken,
                                ] {
                                    ui.selectable_value(&mut node.mode, mode, format!("{mode:?}"));
                                }
                            });
                        if matches!(node.mode, TangentMode2D::Broken | TangentMode2D::Continuous) {
                            pair(ui, "Left tangent", &mut node.left, -10000.0..=10000.0);
                            pair(ui, "Right tangent", &mut node.right, -10000.0..=10000.0);
                        }
                        ui.checkbox(&mut node.corner, "Corner");
                        ui.add(egui::DragValue::new(&mut node.height).prefix("Edge height ").speed(0.05));
                        ui.add(egui::DragValue::new(&mut node.sprite_index).prefix("Edge sprite "));
                        if node != before {
                            let _ = config.set_node(index, node);
                        }
                        if ui
                            .add_enabled(count > 2, egui::Button::new("Remove").small())
                            .clicked()
                        {
                            remove = Some(index);
                        }
                    });
                }
                if let Some(index) = remove {
                    config.remove_point(index);
                }
                if ui
                    .button("Add Point")
                    .clicked()
                {
                    let position = config.points.last().copied().unwrap_or_default() + Vec2::X;
                    let _ = config.insert_point(count, position);
                }
            }
            ObjectComponent::SplineAnimate(config)
            | ObjectComponent::CinemachineSplineCart(config)
            | ObjectComponent::CinemachineSplineDolly(config) => {
                path_field(ui, &mut config.path);
                slider(
                    ui,
                    &mut config.speed,
                    -1000.0..=1000.0,
                    "Units / second",
                    false,
                );
                ui.add(
                    egui::DragValue::new(&mut config.start)
                        .speed(0.1)
                        .prefix("Start distance "),
                );
                ui.checkbox(&mut config.looping, "Loop");
                ui.checkbox(&mut config.align, "Align to tangent");
            }
            ObjectComponent::SplineInstantiate(config)
            | ObjectComponent::SpriteShapeObjectPlacement(config) => {
                path_field(ui, &mut config.path);
                ui.add(
                    egui::DragValue::new(&mut config.count)
                        .range(1..=256)
                        .prefix("Instances "),
                );
                pair(ui, "Size", &mut config.size, 0.01..=100.0);
                ui.color_edit_button_rgba_unmultiplied(&mut config.color);
            }
            ObjectComponent::SpriteShapeController(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
            }
            ObjectComponent::ShadowCaster2D(config) => {
                ui.checkbox(&mut config.use_polygon, "Use Polygon Collider contour");
                if !config.use_polygon {
                    pair(ui, "Caster size", &mut config.size, 0.01..=1000.0);
                }
                slider(ui, &mut config.opacity, 0.0..=1.0, "Opacity", false);
            }
            ObjectComponent::CompositeShadowCaster2D(config) => {
                slider(
                    ui,
                    &mut config.opacity,
                    0.0..=1.0,
                    "Descendant opacity",
                    false,
                );
            }
            ObjectComponent::UniversalAdditionalCameraData(config) => {
                slider(ui, &mut config.bloom, 0.0..=4.0, "Bloom", false);
                if config.bloom > 0.0 {
                    slider(
                        ui,
                        &mut config.bloom_threshold,
                        0.0..=1.0,
                        "Bloom threshold",
                        false,
                    );
                    slider(
                        ui,
                        &mut config.bloom_radius,
                        1.0..=64.0,
                        "Bloom radius (pixels)",
                        false,
                    );
                }
                ui.checkbox(&mut config.lighting, "Lighting");
                ui.checkbox(&mut config.color_grading, "Color grading");
            }
            ObjectComponent::Volume(config) => {
                ui.checkbox(&mut config.global, "Global");
                slider(ui, &mut config.radius, 0.01..=10000.0, "Radius", true);
                slider(ui, &mut config.exposure, -8.0..=8.0, "Exposure EV", false);
                slider(ui, &mut config.saturation, 0.0..=4.0, "Saturation", false);
                slider(ui, &mut config.weight, 0.0..=1.0, "Weight", false);
            }
            ObjectComponent::SpriteShapeRenderer(config) => {
                width_and_color(ui, &mut config.width, &mut config.color);
                ui.add(egui::DragValue::new(&mut config.shader_user_value).prefix("Shader user value "));
                ui.checkbox(&mut config.filled, "Fill closed shape");
                ui.checkbox(
                    &mut config.generate_collider,
                    "Generate collider from curve",
                );
                atlas_region(ui, "Edge profile UV", &mut config.edge_uv);
                if config.edge_uv.is_some() {
                    slider(
                        ui,
                        &mut config.edge_repeat,
                        0.01..=100.0,
                        "Edge tile length",
                        true,
                    );
                }
                atlas_region(ui, "Fill profile UV", &mut config.fill_uv);
            }
            ObjectComponent::LegacyAnimation(config)=>{
                ui.label("Clip library");
                ui.add(egui::TextEdit::singleline(&mut config.asset).hint_text("Assets-relative .rfanim path"));
                ui.label("Default clip");
                ui.add(egui::TextEdit::singleline(&mut config.default_clip).hint_text("Library start clip"));
                ui.checkbox(&mut config.autoplay,"Play on load");
            }
            ObjectComponent::SpriteSkin(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.asset)
                        .hint_text("Rig file relative to Assets"),
                );
            }
            ObjectComponent::PlayableDirector(config) => {
                ui.checkbox(&mut config.autoplay, "Autoplay");
                ui.checkbox(&mut config.looping, "Loop");
                slider(ui, &mut config.speed, 0.1..=4.0, "Playback speed", false);
                slider(ui, &mut config.duration, 0.1..=3600.0, "Duration", true);
            }
            ObjectComponent::SignalReceiver(config) => {
                ui.add(egui::TextEdit::singleline(&mut config.signal).hint_text("Timeline signal"));
                ui.add(
                    egui::TextEdit::singleline(&mut config.trigger)
                        .hint_text("Optional Animator trigger"),
                );
            }
            ObjectComponent::IKManager2D(config) => {
                ui.checkbox(&mut config.enabled, "Enabled");
            }
            ObjectComponent::CCDSolver2D(config)
            | ObjectComponent::FabrikSolver2D(config)
            | ObjectComponent::LimbSolver2D(config) => {
                ui.add(
                    egui::TextEdit::singleline(&mut config.target).hint_text("Target object name"),
                );
                ui.add(
                    egui::DragValue::new(&mut config.root)
                        .range(0..=usize::from(u16::MAX))
                        .prefix("Root bone "),
                );
                ui.add(
                    egui::DragValue::new(&mut config.tip)
                        .range(0..=usize::from(u16::MAX))
                        .prefix("Tip bone "),
                );
                ui.add(
                    egui::DragValue::new(&mut config.iterations)
                        .range(1..=64)
                        .prefix("Iterations "),
                );
                ui.checkbox(&mut config.flip, "Flip limb bend");
            }
            ObjectComponent::CustomCollider2D(config) => {
                let mut remove = None;
                let can_remove = config.polygons.len() > 1;
                for (index, polygon) in config.polygons.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.label(format!("Polygon {}", index + 1));
                        for (i, point) in polygon.points.iter_mut().enumerate() {
                            ui.push_id(i, |ui| pair(ui, "Point", point, -10000.0..=10000.0));
                        }
                        if ui
                            .add_enabled(can_remove, egui::Button::new("Remove Polygon"))
                            .clicked()
                        {
                            remove = Some(index);
                        }
                    });
                }
                if let Some(index) = remove {
                    config.polygons.remove(index);
                }
                if ui
                    .add_enabled(config.polygons.len() < 64, egui::Button::new("Add Polygon"))
                    .clicked()
                {
                    config
                        .polygons
                        .extend(crate::object_components::CustomCollider2D::default().polygons);
                }
            }
            ObjectComponent::AudioHighPassFilter(config) => {
                slider(ui, &mut config.cutoff_hz, 20.0..=20000.0, "Cutoff Hz", true);
            }
            ObjectComponent::AudioLowPassFilter(config) => {
                slider(ui, &mut config.cutoff_hz, 20.0..=20000.0, "Cutoff Hz", true);
            }
            ObjectComponent::AudioDistortionFilter(config) => {
                slider(ui, &mut config.drive, 1.0..=20.0, "Drive", false);
                slider(ui, &mut config.wet, 0.0..=1.0, "Wet", false);
            }
            ObjectComponent::AudioEchoFilter(config) => {
                slider(ui, &mut config.delay_ms, 10.0..=1500.0, "Delay ms", true);
                slider(ui, &mut config.feedback, 0.0..=0.95, "Feedback", false);
                slider(ui, &mut config.wet, 0.0..=1.0, "Wet", false);
            }
            ObjectComponent::AudioChorusFilter(config) => {
                slider(ui, &mut config.depth_ms, 0.0..=12.0, "Depth ms", false);
                slider(ui, &mut config.rate_hz, 0.1..=8.0, "Rate Hz", false);
                slider(ui, &mut config.wet, 0.0..=1.0, "Wet", false);
            }
            ObjectComponent::AudioReverbFilter(config) => {
                slider(ui, &mut config.wet, 0.0..=1.0, "Wet", false);
            }
            ObjectComponent::AudioReverbZone(config) => {
                slider(ui, &mut config.radius, 0.01..=1000.0, "Radius", true);
                slider(ui, &mut config.wet, 0.0..=1.0, "Wet", false);
            }
            ObjectComponent::AimConstraint(config)
            | ObjectComponent::LookAtConstraint(config)
            | ObjectComponent::RotationConstraint(config) => {
                constraint_target(ui, config);
                slider(ui, &mut config.angle, -180.0..=180.0, "Angle offset", false);
            }
            ObjectComponent::PositionConstraint(config) => {
                constraint_target(ui, config);
                pair(ui, "Position offset", &mut config.offset, -1000.0..=1000.0);
            }
            ObjectComponent::ParentConstraint(config) => {
                constraint_target(ui, config);
                pair(ui, "Position offset", &mut config.offset, -1000.0..=1000.0);
                slider(ui, &mut config.angle, -180.0..=180.0, "Angle offset", false);
            }
            ObjectComponent::ScaleConstraint(config) => {
                constraint_target(ui, config);
                pair(ui, "Scale multiplier", &mut config.scale, 0.01..=100.0);
            }
            ObjectComponent::AreaEffector2D(config) => {
                layer_mask(ui, "Affected layers", &mut config.layer_mask);
                pair(ui, "Area size", &mut config.size, 0.01..=10000.0);
                pair(ui, "Local force", &mut config.force, -2000.0..=2000.0);
            }
            ObjectComponent::PointEffector2D(config) => {
                layer_mask(ui, "Affected layers", &mut config.layer_mask);
                pair(ui, "Area size", &mut config.size, 0.01..=10000.0);
                slider(
                    ui,
                    &mut config.strength,
                    -2000.0..=2000.0,
                    "Repel / attract",
                    false,
                );
            }
            ObjectComponent::BuoyancyEffector2D(config)
            | ObjectComponent::SurfaceEffector2D(config) => {
                layer_mask(ui, "Affected layers", &mut config.layer_mask);
                pair(ui, "Area size", &mut config.size, 0.01..=10000.0);
                slider(
                    ui,
                    &mut config.strength,
                    -2000.0..=2000.0,
                    "Lift / surface speed",
                    false,
                );
                slider(ui, &mut config.damping, 0.0..=100.0, "Damping", false);
            }
            ObjectComponent::DistanceJoint2D(config)
            | ObjectComponent::FixedJoint2D(config)
            | ObjectComponent::FrictionJoint2D(config)
            | ObjectComponent::HingeJoint2D(config)
            | ObjectComponent::RelativeJoint2D(config)
            | ObjectComponent::SliderJoint2D(config)
            | ObjectComponent::SpringJoint2D(config)
            | ObjectComponent::TargetJoint2D(config)
            | ObjectComponent::WheelJoint2D(config) => joint_fields(ui, config, is_hinge, angular_motor),
            ObjectComponent::SpriteMask(mask) => {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut mask.size.x)
                            .range(0.001..=1000.0)
                            .prefix("Width "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut mask.size.y)
                            .range(0.001..=1000.0)
                            .prefix("Height "),
                    );
                });
            }
            ObjectComponent::SortingGroup(group) => {
                ui.add(egui::DragValue::new(&mut group.layer).prefix("Layer "));
                ui.add(egui::DragValue::new(&mut group.order).prefix("Order "));
            }
            ObjectComponent::LineRenderer(line) => {
                width_and_color(ui, &mut line.width, &mut line.color);
                ui.checkbox(&mut line.closed, "Closed");
                let mut remove = None;
                let count = line.points.len();
                for (index, point) in line.points.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut point.x)
                                    .range(-10000.0..=10000.0)
                                    .speed(0.02)
                                    .prefix("X "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut point.y)
                                    .range(-10000.0..=10000.0)
                                    .speed(0.02)
                                    .prefix("Y "),
                            );
                            if ui
                                .add_enabled(count > 2, egui::Button::new("Remove").small())
                                .clicked()
                            {
                                remove = Some(index);
                            }
                        })
                    });
                }
                if let Some(index) = remove {
                    line.points.remove(index);
                }
                if ui
                    .add_enabled(line.points.len() < 256, egui::Button::new("Add Point"))
                    .clicked()
                {
                    let mut next = line.points.last().copied().unwrap_or(Vec2::ZERO);
                    next.x = (next.x + 0.5).min(10000.0);
                    line.points.push(next);
                }
            }
            ObjectComponent::TrailRenderer(trail) => {
                width_and_color(ui, &mut trail.width, &mut trail.color);
                ui.add(
                    egui::DragValue::new(&mut trail.lifetime)
                        .range(0.01..=60.0)
                        .speed(0.02)
                        .prefix("Lifetime ")
                        .suffix(" s"),
                );
                ui.add(
                    egui::DragValue::new(&mut trail.min_distance)
                        .range(0.001..=100.0)
                        .speed(0.01)
                        .prefix("Min vertex distance "),
                );
            }
            ObjectComponent::GridInformation(grid) => {
                let cell = ui
                    .data_mut(|data| data.get_temp::<[i32; 2]>(ui.id().with("cell")))
                    .unwrap_or_default();
                let mut next = cell;
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut next[0]).prefix("Cell X "));
                    ui.add(egui::DragValue::new(&mut next[1]).prefix("Y "));
                });
                ui.data_mut(|data| data.insert_temp(ui.id().with("cell"), next));
                let key_id = ui.id().with("key");
                let mut key = ui
                    .data_mut(|data| data.get_temp::<String>(key_id))
                    .unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut key).hint_text("Metadata key"));
                    let name = key.trim();
                    if ui
                        .add_enabled(!name.is_empty(), egui::Button::new("Add Entry"))
                        .clicked()
                    {
                        grid.0
                            .entry(next)
                            .or_default()
                            .entry(name.to_owned())
                            .or_default();
                        key.clear();
                    }
                });
                ui.data_mut(|data| data.insert_temp(key_id, key));
                if let Some(entries) = grid.0.get_mut(&next) {
                    entries.retain(|key, value| {
                        ui.push_id(key, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(key);
                                ui.text_edit_singleline(value);
                                !ui.small_button("Remove").clicked()
                            })
                            .inner
                        })
                        .inner
                    });
                    if entries.is_empty() {
                        grid.0.remove(&next);
                    }
                }
            }
        });
    }
}

pub(super) fn layer_mask(ui: &mut egui::Ui, label: &str, mask: &mut u32) {
    ui.menu_button(format!("{label} {:08X}", *mask), |ui| {
        ui.columns(4, |columns| {
            for layer in 0..32 {
                let bit = 1 << layer;
                let mut selected = *mask & bit != 0;
                if columns[layer / 8]
                    .checkbox(&mut selected, layer.to_string())
                    .changed()
                {
                    *mask ^= bit;
                }
            }
        });
    });
}

fn atlas_region(ui: &mut egui::Ui, label: &str, region: &mut Option<[f32; 4]>) {
    let mut enabled = region.is_some();
    if ui.checkbox(&mut enabled, label).changed() {
        *region = enabled.then_some([0.0, 0.0, 1.0, 1.0]);
    }
    if let Some(bounds) = region {
        atlas_bounds(ui, bounds);
    }
}

fn atlas_bounds(ui: &mut egui::Ui, bounds: &mut [f32;4]) {
        ui.horizontal_wrapped(|ui| {
            for (index, label) in ["U min", "V min", "U max", "V max"].into_iter().enumerate() {
                let range = if index < 2 {
                    0.0..=bounds[index + 2]
                } else {
                    bounds[index - 2]..=1.0
                };
                ui.add(
                    egui::DragValue::new(&mut bounds[index])
                        .range(range)
                        .speed(0.001)
                        .prefix(format!("{label} ")),
                );
            }
        });
}

fn slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
    logarithmic: bool,
) {
    ui.add(
        egui::Slider::new(value, range)
            .text(label)
            .logarithmic(logarithmic),
    );
}

fn path_field(ui: &mut egui::Ui, value: &mut String) {
    ui.add(egui::TextEdit::singleline(value).hint_text("Spline object name, empty for local"));
}

fn key_field(ui: &mut egui::Ui, name: &str, selected: &mut crate::KeyCode) {
    use crate::KeyCode::*;
    egui::ComboBox::from_label(name)
        .selected_text(format!("{selected:?}"))
        .show_ui(ui, |ui| {
            for key in [
                ArrowUp,
                ArrowDown,
                ArrowLeft,
                ArrowRight,
                Space,
                Enter,
                Tab,
                ShiftLeft,
                ControlLeft,
                KeyA,
                KeyB,
                KeyC,
                KeyD,
                KeyE,
                KeyF,
                KeyG,
                KeyH,
                KeyI,
                KeyJ,
                KeyK,
                KeyL,
                KeyM,
                KeyN,
                KeyO,
                KeyP,
                KeyQ,
                KeyR,
                KeyS,
                KeyT,
                KeyU,
                KeyV,
                KeyW,
                KeyX,
                KeyY,
                KeyZ,
            ] {
                ui.selectable_value(selected, key, format!("{key:?}"));
            }
        });
}

fn constraint_target(ui: &mut egui::Ui, config: &mut crate::motion::TransformConstraint2D) {
    ui.add(egui::TextEdit::singleline(&mut config.target).hint_text("Unique target object name"));
    slider(ui, &mut config.weight, 0.0..=1.0, "Weight", false);
}

fn control_fields(ui: &mut egui::Ui, config: &mut UiControl2D) {
    ui.add(egui::TextEdit::singleline(&mut config.event_id).hint_text("Event ID"));
    ui.add(egui::TextEdit::singleline(&mut config.label).hint_text("Control label"));
}

fn range_fields(ui: &mut egui::Ui, config: &mut UiRange2D) {
    ui.add(egui::TextEdit::singleline(&mut config.event_id).hint_text("Event ID"));
    ui.add(egui::TextEdit::singleline(&mut config.label).hint_text("Control label"));
    ui.add(
        egui::DragValue::new(&mut config.min)
            .range(-10000.0..=config.max - 0.001)
            .prefix("Min "),
    );
    ui.add(
        egui::DragValue::new(&mut config.max)
            .range(config.min + 0.001..=10000.0)
            .prefix("Max "),
    );
    ui.add(
        egui::DragValue::new(&mut config.initial)
            .range(config.min..=config.max)
            .prefix("Initial "),
    );
}

fn layout_source_fields(ui: &mut egui::Ui, enabled: &mut bool, priority: &mut i32, minimum: &mut Vec2, preferred: &mut Vec2) {
    ui.checkbox(enabled, "Enabled");
    ui.add(egui::DragValue::new(priority).prefix("Priority "));
    pair(ui, "Minimum size", minimum, -1.0..=16384.0);
    pair(ui, "Preferred size", preferred, -1.0..=16384.0);
    ui.label("Use -1 to leave an axis unspecified.");
}

fn pair(ui: &mut egui::Ui, caption: &str, value: &mut Vec2, range: std::ops::RangeInclusive<f32>) {
    ui.horizontal(|ui| {
        ui.label(caption);
        ui.add(
            egui::DragValue::new(&mut value.x)
                .range(range.clone())
                .speed(0.02)
                .prefix("X "),
        );
        ui.add(
            egui::DragValue::new(&mut value.y)
                .range(range)
                .speed(0.02)
                .prefix("Y "),
        );
    });
}

fn width_and_color(ui: &mut egui::Ui, width: &mut f32, color: &mut [f32; 4]) {
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(width)
                .range(0.001..=1000.0)
                .speed(0.01)
                .prefix("Width "),
        );
        ui.color_edit_button_rgba_unmultiplied(color);
    });
}

fn joint_fields(ui: &mut egui::Ui, config: &mut crate::motion::Joint2D, is_hinge: bool, angular_motor:bool) {
    ui.add(
        egui::TextEdit::singleline(&mut config.target)
            .hint_text("Connected object name, empty for world"),
    );
    pair(ui, "Local anchor", &mut config.local_anchor, -1000.0..=1000.0);
    pair(ui, "Connected anchor", &mut config.anchor, -1000.0..=1000.0);
    let mut axis = config.axis;
    pair(ui, "Axis", &mut axis, -1.0..=1.0);
    if axis.length_squared() > 1e-6 {
        config.axis = axis;
    }
    slider(
        ui,
        &mut config.distance,
        0.0..=10000.0,
        "Distance / limit",
        false,
    );
    slider(ui, &mut config.stiffness, 0.0..=2000.0, "Stiffness", false);
    slider(ui, &mut config.damping, 0.0..=100.0, "Damping", false);
    slider(
        ui,
        &mut config.motor_speed,
        -1000.0..=1000.0,
        "Motor speed",
        false,
    );
    if angular_motor {
        let mut limited=config.max_motor_torque.is_some();
        if ui.checkbox(&mut limited,"Limit motor torque").changed(){config.max_motor_torque=limited.then_some(100.);}
        if let Some(t)=&mut config.max_motor_torque {
            ui.add(egui::DragValue::new(t).prefix("Maximum torque ").range(0.0..=f32::MAX));
        }
    }
    for (limit, label, prefix) in [
        (&mut config.break_force, "Break under force", "Break force "),
        (&mut config.break_torque, "Break under torque", "Break torque "),
    ] {
        let mut enabled = limit.is_some();
        if ui.checkbox(&mut enabled, label).changed() {
            *limit = enabled.then_some(100.0);
        }
        if let Some(value) = limit {
            ui.add(egui::DragValue::new(value).prefix(prefix).range(0.0..=f32::MAX).speed(1.0));
        }
    }
    if is_hinge {
        let mut enabled = config.angle_limits.is_some();
        ui.checkbox(&mut enabled, "Limit hinge angle");
        if enabled {
            let [min, max] = config.angle_limits.get_or_insert([-45.0, 45.0]);
            slider(ui, min, -180.0..=*max, "Minimum °", false);
            slider(ui, max, *min..=180.0, "Maximum °", false);
        } else {
            config.angle_limits = None;
        }
    }
}

fn particle_fields(ui: &mut egui::Ui, config: &mut crate::particles::ParticleSystem2D) {
    slider(ui, &mut config.rate, 0.0..=2000.0, "Particles / s", false);
    slider(ui, &mut config.lifetime, 0.01..=120.0, "Lifetime", true);
    slider(ui, &mut config.speed, 0.0..=1000.0, "Initial speed", false);
    slider(ui, &mut config.spread, 0.0..=360.0, "Spread", false);
    slider(ui, &mut config.gravity, -1000.0..=1000.0, "Gravity", false);
    ui.add(
        egui::DragValue::new(&mut config.limit)
            .range(1..=4096)
            .prefix("Limit "),
    );
    ui.checkbox(&mut config.collisions, "Collider collisions");
    if config.collisions {
        slider(ui, &mut config.restitution, 0.0..=1.0, "Bounce", false);
        ui.menu_button("Collision layers", |ui| {
            ui.columns(4, |columns| {
                for layer in 0..32 {
                    let bit = 1 << layer;
                    let mut enabled = config.collision_mask & bit != 0;
                    if columns[layer / 8]
                        .checkbox(&mut enabled, layer.to_string())
                        .changed()
                    {
                        config.collision_mask ^= bit;
                    }
                }
            });
        });
    }
}
