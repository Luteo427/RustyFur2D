use super::*;
use std::collections::HashMap;
use winit::dpi::{LogicalSize, PhysicalSize};

struct NativePanel {
    title: &'static str,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    state: egui_winit::State,
    size: PhysicalSize<u32>,
}
#[derive(Default)]
pub(super) struct NativePanels {
    windows: HashMap<WindowId, NativePanel>,
    cursor: Option<(WindowId, [f32; 2])>,
    drag: Option<TabDrag>,
    pending: Option<TabDrop>,
}
struct TabDrag {
    tab: &'static str,
    origin: WindowId,
    screen: [f32; 2],
}
struct TabDrop {
    tab: &'static str,
    host: Option<&'static str>,
    position: [f32; 2],
}

fn contains_pointer(window: &Window, screen: [f32; 2]) -> Option<[f32; 2]> {
    let origin = window.inner_position().ok()?;
    let size = window.inner_size();
    let local = [screen[0] - origin.x as f32, screen[1] - origin.y as f32];
    if !(0.0..size.width as f32).contains(&local[0])
        || !(0.0..size.height as f32).contains(&local[1])
    {
        return None;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            Foundation::POINT,
            UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT},
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // Both Win32 calls take coordinates or system-owned handles by value.
        let top = unsafe {
            GetAncestor(
                WindowFromPoint(POINT {
                    x: screen[0] as i32,
                    y: screen[1] as i32,
                }),
                GA_ROOT,
            )
        };
        if top as isize != handle.hwnd.get() {
            return None;
        }
    }
    Some(local)
}

impl NativePanels {
    pub(super) fn track_drag(
        &mut self,
        main: &Window,
        id: WindowId,
        event: &WindowEvent,
        game: &impl Game,
        zoom: f32,
    ) {
        let (window, host) = if id == main.id() {
            (main, "")
        } else if let Some(p) = self.windows.get(&id) {
            (p.window.as_ref(), p.title)
        } else {
            return;
        };
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Some((id, [position.x as f32, position.y as f32]))
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.physical_key == PhysicalKey::Code(KeyCode::Escape) =>
            {
                self.drag = None
            }
            WindowEvent::Focused(false) | WindowEvent::CloseRequested
                if self.drag.as_ref().is_some_and(|d| d.origin == id) =>
            {
                self.drag = None
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Left,
                state,
                ..
            } => {
                let Some((_, local)) = self.cursor.filter(|(w, _)| *w == id) else {
                    self.drag = None;
                    return;
                };
                let Ok(pos) = window.inner_position() else {
                    self.drag = None;
                    return;
                };
                let screen = [local[0] + pos.x as f32, local[1] + pos.y as f32];
                if *state == ElementState::Pressed {
                    let tab = game.tab_at(host, local);
                    log::trace!("Tab press {host:?} at {local:?}: {tab:?}");
                    self.drag = tab.map(|tab| TabDrag {
                        tab,
                        origin: id,
                        screen,
                    });
                } else if let Some(drag) = self.drag.take() {
                    if (screen[0] - drag.screen[0]).hypot(screen[1] - drag.screen[1])
                        < 6.0 * window.scale_factor() as f32
                    {
                        return;
                    }
                    let target = self
                        .windows
                        .values()
                        .map(|p| (p.window.as_ref(), p.title))
                        .chain(std::iter::once((main, "")))
                        .find_map(|(w, title)| {
                            contains_pointer(w, screen).map(|local| {
                                (
                                    w.id(),
                                    title,
                                    local.map(|v| v / (w.scale_factor() as f32 * zoom)),
                                )
                            })
                        });
                    log::trace!("Drop {} at {screen:?} on {target:?}", drag.tab);
                    if target.is_some_and(|(id, _, _)| id == drag.origin) {
                        return;
                    }
                    let (host, position) =
                        target.map_or((None, screen), |(_, host, local)| (Some(host), local));
                    self.pending = Some(TabDrop {
                        tab: drag.tab,
                        host,
                        position,
                    });
                }
            }
            _ => {}
        }
    }

    pub(super) fn request_redraw(&self) {
        if let Some(panel) = self
            .windows
            .values()
            .find(|panel| panel.window.inner_size().width > 0)
        {
            panel.window.request_redraw();
        }
    }
    pub(super) fn game_focused(&self, game: &impl Game) -> bool {
        self.windows
            .values()
            .any(|p| game.active_native_tab(p.title) == Some("Game") && p.window.has_focus())
    }

    pub(super) fn event(
        &mut self,
        id: WindowId,
        event: &WindowEvent,
        game: &mut impl Game,
        input: &mut Input,
    ) -> bool {
        let Some(panel) = self.windows.get_mut(&id) else {
            return false;
        };
        let consumed = panel.state.on_window_event(&panel.window, event).consumed;
        if game.active_native_tab(panel.title) == Some("Game") {
            input.pointer_event(event, consumed);
            if Input::is_pointer_event(event) && !game.paused() { game.input_changed(input); }
        }
        match event {
            WindowEvent::CloseRequested => game.dock_native_panel(panel.title),
            WindowEvent::Focused(false) => { input.clear(); if !game.paused() { game.input_changed(input); } },
            WindowEvent::DroppedFile(path) => game.dropped_file(path),
            WindowEvent::KeyboardInput { event, .. }
                if game.active_native_tab(panel.title) == Some("Game") =>
            {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if !consumed || event.state == ElementState::Released {
                        input.key_with_text(key, event.state, event.logical_key.to_text());
                        if !game.paused() { game.input_changed(input); }
                    }
                }
            }
            _ => {}
        }
        true
    }
    pub(super) fn draw(
        &mut self,
        events: &ActiveEventLoop,
        game: &mut impl Game,
        renderer: &mut Renderer,
        ctx: &egui::Context,
    ) -> Result<()> {
        let titles = game.native_panel_titles();
        self.windows
            .retain(|_, panel| titles.contains(&panel.title));
        for title in titles {
            if self.windows.values().any(|p| p.title == title) {
                continue;
            }
            let create = || -> Result<NativePanel> {
                let mut attrs = Window::default_attributes()
                    .with_title(title)
                    .with_inner_size(LogicalSize::new(720, 480));
                if let Some(saved) = game.native_panel_geometry(title) {
                    let [x, y] = saved.position;
                    if events.available_monitors().any(|monitor| {
                        let origin = monitor.position();
                        let size = monitor.size();
                        (i64::from(origin.x)..i64::from(origin.x) + i64::from(size.width))
                            .contains(&(i64::from(x) + 24))
                            && (i64::from(origin.y)..i64::from(origin.y) + i64::from(size.height))
                                .contains(&(i64::from(y) + 16))
                    }) {
                        attrs = attrs
                            .with_position(winit::dpi::PhysicalPosition::new(x, y))
                            .with_inner_size(PhysicalSize::new(
                                saved.size[0].clamp(80, 16384),
                                saved.size[1].clamp(60, 16384),
                            ));
                    }
                }
                let window = Arc::new(events.create_window(attrs)?);
                let surface = renderer.create_panel_surface(window.clone())?;
                let size = window.inner_size();
                renderer.configure_panel(&surface, size);
                let state = egui_winit::State::new(
                    ctx.clone(),
                    egui::ViewportId::from_hash_of(title),
                    window.as_ref(),
                    Some(window.scale_factor() as f32),
                    window.theme(),
                    None,
                );
                Ok(NativePanel {
                    title,
                    window,
                    surface,
                    state,
                    size,
                })
            };
            match create() {
                Ok(panel) => {
                    self.windows.insert(panel.window.id(), panel);
                }
                Err(error) => {
                    log::error!("Opening {title}: {error:#}");
                    game.dock_native_panel(title);
                }
            }
        }
        for panel in self.windows.values_mut() {
            let size = panel.window.inner_size();
            if size.width == 0 || size.height == 0 {
                continue;
            }
            if panel.window.is_minimized() != Some(true) {
                if let Ok(pos) = panel.window.outer_position() {
                    game.remember_native_panel_geometry(
                        panel.title,
                        PanelGeometry {
                            position: [pos.x, pos.y],
                            size: [size.width, size.height],
                        },
                    );
                }
            }
            if size != panel.size {
                renderer.configure_panel(&panel.surface, size);
                panel.size = size;
            }
            let raw = panel.state.take_egui_input(&panel.window);
            let mut output = ctx.run(raw, |ctx| game.native_panel_ui(panel.title, ctx));
            panel
                .state
                .handle_platform_output(&panel.window, std::mem::take(&mut output.platform_output));
            renderer.draw_panel(&panel.surface, size, ctx, output)?;
        }
        if let Some(drop) = self.pending.take() {
            game.transfer_tab(drop.tab, drop.host, drop.position);
            if drop.host.is_none() {
                if let Some(panel) = self.windows.values().find(|p| p.title == drop.tab) {
                    panel
                        .window
                        .set_outer_position(winit::dpi::PhysicalPosition::new(
                            drop.position[0] as i32,
                            drop.position[1] as i32,
                        ));
                }
            }
        }
        Ok(())
    }
}
