mod apply;
mod frame;
mod overlay;
mod reload;
mod transitions;

use crate::app::{ClientConfig, ClientError};
use crate::audio::{Audio, Hearing, MusicPlace, listener_at};
use crate::bench::BenchRun;
use crate::debug_overlay::DebugOverlay;
use crate::input::{Action, Binding, Gamepads, InputState};
use crate::launcher::Launcher;
use crate::mesher::BlockTable;
use crate::models::ModelLibrary;
use crate::render::{Gpu, PostProcess, RenderOptions, Renderer, TextureFiltering, WindowSurface};
use crate::screens::Screens;
use crate::settings::RENDER_DISTANCE;
use crate::settings::Settings;
use crate::sign_ink::SignInk;
use crate::sleep::SleepWatcher;
use crate::stage::Stage;
use crate::world::requested_view_distance;
use glam::Vec2;
use std::sync::Arc;
use std::time::{Duration, Instant};
use strata_core::content::Content;
use winit::event::{DeviceEvent, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;
use winit::window::{CursorGrabMode, Window};

const MAX_FRAME_SECONDS: f32 = 0.1;
/// Frames per second while the window is in the background (the world goes on).
const BACKGROUND_FPS: u32 = 5;
/// Pixels of trackpad scrolling counted as one wheel notch.
const PIXELS_PER_NOTCH: f64 = 40.0;

/// Everything that lives while the game window is open.
pub struct Session {
    pub gpu: Gpu,
    pub surface: WindowSurface,
    renderer: Renderer,
    post: PostProcess,
    screens: Screens,
    stage: Stage,
    launcher: Box<dyn Launcher>,
    content: Arc<Content>,
    table: Arc<BlockTable>,
    /// The settings in effect (the screens own the edited copy; changes are diffed).
    applied: Settings,
    bench: Option<BenchRun>,
    input: InputState,
    idle: InputState,
    gamepads: Gamepads,
    cursor_captured: bool,
    focused: bool,
    quit: bool,
    last_frame: Instant,
    sleep: Option<SleepWatcher>,
    /// The system is going to sleep (lid closed): the world stays paused.
    suspended: bool,
    debug: DebugOverlay,
    audio: Audio,
}

impl Session {
    pub fn new(window: Arc<Window>, config: ClientConfig) -> Result<Self, ClientError> {
        let (gpu, surface) = Gpu::open(config.api, Some(Arc::clone(&window)))?;
        let surface = surface.ok_or(crate::render::GpuError::NoBackend)?;
        let surface = WindowSurface::new(&gpu, window, surface, config.settings.graphics.vsync);
        let graphics = &config.settings.graphics;
        let filtering = TextureFiltering::for_settings(graphics);
        let mut renderer =
            Renderer::new(&gpu, surface.format(), &config.content.textures, filtering);
        let applied = config.settings.clone();
        renderer.ambient_occlusion = f32::from(u8::from(applied.graphics.ambient_occlusion));
        renderer.vertical_distance = applied.graphics.vertical_distance;
        renderer.options = RenderOptions::from_settings(&applied);
        renderer.models.library = ModelLibrary::from_content(&config.content);
        renderer.models.ink = SignInk::new(&config.content, Some(config.ui.font.font(1)));
        let table = Arc::new(BlockTable::from_content(&config.content));
        let bench = config.bench.map(|bench| BenchRun::new(bench, &gpu));
        let screens = Screens::new(
            &gpu,
            surface.format(),
            config.ui,
            &config.content,
            config.settings,
            config.settings_path,
        );
        let post = PostProcess::new(&gpu, surface.format());
        let audio = Audio::start(&config.content, &applied.sound, config.music_cache.clone());
        let mut session = Self {
            post,
            gpu,
            surface,
            renderer,
            screens,
            stage: Stage::Empty,
            launcher: config.launcher,
            content: config.content,
            table,
            input: input_for(&applied),
            idle: input_for(&applied),
            applied,
            bench,
            gamepads: Gamepads::connect(),
            cursor_captured: false,
            focused: true,
            quit: false,
            last_frame: Instant::now(),
            sleep: SleepWatcher::start(),
            suspended: false,
            debug: DebugOverlay::default(),
            audio,
        };
        session.screens.available_packs = session.launcher.resource_packs();
        session.refresh_generation();
        match config.start {
            Some(running) => session.enter_world(running)?,
            None => {
                session.enter_title()?;
                if session.launcher.unreported_crash() {
                    session.screens.show_crash();
                }
            }
        }
        Ok(session)
    }

    pub fn handle_window_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::Resized(size) => self.surface.resize(&self.gpu, size.width, size.height),
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                if !focused {
                    self.input.release_all();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state.is_pressed();
                if let (PhysicalKey::Code(code), Some(text), true) =
                    (event.physical_key, &event.text, pressed)
                {
                    self.screens.learn_key(code, text);
                    self.input.add_text(text);
                }
                if let (PhysicalKey::Code(code), false) = (event.physical_key, event.repeat) {
                    self.input.set_binding(Binding::Key(code), pressed);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.input
                    .set_binding(Binding::Mouse(button), state.is_pressed());
            }
            WindowEvent::MouseWheel { delta, .. } => self.input.add_scroll(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => (p.y / PIXELS_PER_NOTCH) as f32,
            }),
            WindowEvent::CursorMoved { position, .. } => {
                self.input.set_cursor((position.x, position.y));
            }
            WindowEvent::Touch(_) => self.input.note_touch(),
            _ => {}
        }
    }

    pub fn handle_device_event(&mut self, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.cursor_captured
        {
            self.input
                .add_mouse_motion(Vec2::new(delta.0 as f32, delta.1 as f32));
        }
    }

    /// When the next frame may start: `None` for "now" (no limit).
    pub fn next_frame_at(&self) -> Option<Instant> {
        let idle = !self.focused && self.applied.game.idle_when_unfocused && self.bench.is_none();
        let fps = match self.applied.graphics.fps_limit {
            _ if idle => BACKGROUND_FPS,
            0 => return None,
            limit => limit,
        };
        Some(self.last_frame + Duration::from_secs_f64(1.0 / f64::from(fps)))
    }

    /// Updates and renders one frame. Returns `false` when the client should quit.
    pub fn draw(&mut self) -> Result<bool, ClientError> {
        let start = Instant::now();
        let frame_seconds = (start - self.last_frame).as_secs_f32();
        self.last_frame = start;
        self.debug.record_frame(frame_seconds);
        self.update(frame_seconds)?;
        let cpu_seconds = self.render();
        if let (Some(bench), Stage::Playing(world)) = (&mut self.bench, &self.stage) {
            if let Some(cpu_seconds) = cpu_seconds {
                let (frame_ms, cpu_ms) = (frame_seconds * 1000.0, cpu_seconds * 1000.0);
                bench.record_frame(&self.gpu, frame_ms, cpu_ms, world.server_tick);
            }
            if bench.is_finished() {
                let path = bench
                    .write_report(&self.gpu, self.surface.size(), self.surface.present_mode())
                    .map_err(ClientError::Report)?;
                tracing::info!(path = %path.display(), "performance report written");
                return Ok(false);
            }
        }
        Ok(!self.quit)
    }

    fn update(&mut self, frame_seconds: f32) -> Result<(), ClientError> {
        if self.focused {
            self.gamepads.poll(&mut self.input);
        }
        self.receive_messages()?;
        self.watch_sleep();
        let mut game = match &mut self.stage {
            Stage::Playing(world) => Some(&mut world.game),
            _ => None,
        };
        if let Some(game) = game.as_deref_mut() {
            let feedback = std::mem::take(&mut game.feedback);
            self.screens.print_feedback(&feedback, &self.content);
        }
        let handled = self
            .screens
            .handle(&self.input, game, &self.content, frame_seconds);
        for action in handled.actions {
            self.perform(action)?;
        }
        self.apply_settings();
        let menu_open = self.screens.is_menu_open();
        let playing = matches!(self.stage, Stage::Playing(_));
        self.set_cursor_captured(playing && !menu_open && self.focused);
        if !handled.used {
            self.handle_system_actions()?;
        }
        self.advance_stage(frame_seconds, menu_open);
        self.input.end_frame();
        Ok(())
    }

    fn advance_stage(&mut self, frame_seconds: f32, menu_open: bool) {
        let pause = self.screens.wants_pause() || self.suspended;
        self.renderer.advance_time(frame_seconds);
        self.renderer.immersion = None;
        let (view, camera, yaw, body, biomes, daylight, place) = match &mut self.stage {
            Stage::Empty => return,
            Stage::Title(title) => {
                title.update(frame_seconds);
                if self.screens.newer_version.is_none() {
                    self.screens.newer_version = self.launcher.newer_version();
                }
                (
                    &mut title.view,
                    title.camera.position,
                    title.camera.yaw,
                    None,
                    &[][..],
                    1.0,
                    MusicPlace::Title,
                )
            }
            Stage::Playing(world) => {
                world.set_paused(pause);
                if let Some(day) = world.game.day.as_mut().filter(|_| !pause) {
                    day.advance(frame_seconds);
                }
                let wanted = settled_columns(requested_view_distance(
                    self.applied.graphics.render_distance,
                ));
                let settled = world.game.view.is_settled(wanted);
                let dt = frame_seconds.min(MAX_FRAME_SECONDS);
                if menu_open || !self.focused || self.bench.is_some() {
                    world.game.cancel_breaking(&world.connection);
                }
                match &mut self.bench {
                    // The bench starts once the initial world is loaded, so loading is not measured.
                    Some(bench) if settled || bench.started() => {
                        bench.advance(frame_seconds, &mut world.game.camera);
                        world.game.follow_camera(&world.connection);
                    }
                    Some(_) => {}
                    // In menus the world goes on (unless paused) but the player stands still.
                    None if menu_open => world.game.update(dt, &self.idle, &world.connection),
                    None => world.game.update(dt, &self.input, &world.connection),
                }
                world.game.sync_inventory(&world.connection);
                world
                    .game
                    .show_breaking(&mut self.renderer, &mut self.audio);
                world.game.play_vitals(&mut self.audio);
                self.renderer.immersion = world
                    .game
                    .view
                    .world
                    .immersion(world.game.camera.position, &self.content);
                self.renderer.held_light = crate::held_light::held_light_at(
                    &world.game,
                    &self.content,
                    self.applied.graphics.held_light,
                );
                let body = world.game.player_body();
                let daylight = world.game.daylight();
                let place = MusicPlace::World(world.game.dimension.clone());
                let game = &mut world.game;
                let camera = &game.camera;
                (
                    &mut game.view,
                    camera.position,
                    camera.yaw,
                    body,
                    &game.biomes[..],
                    daylight,
                    place,
                )
            }
        };
        view.world.entities.advance(f64::from(frame_seconds));
        let entities = &mut self.renderer.models.entities;
        entities.clear();
        let item_distance = self.applied.graphics.item_distance;
        entities.extend(view.world.entity_models(camera, item_distance));
        entities.extend((view.world).shown_items(&self.content, camera, item_distance));
        let sign_distance = self.applied.graphics.sign_distance;
        self.renderer.models.signs =
            (view.world).written_signs(&self.content, camera, sign_distance);
        let particle_seconds = if pause {
            0.0
        } else {
            frame_seconds.min(MAX_FRAME_SECONDS)
        };
        view.particles.update(particle_seconds, camera, &view.world);
        for (pos, old, new) in view.block_changes.drain(..) {
            self.audio.block_changed(pos, old, new);
        }
        let hearing = Hearing {
            listener: listener_at(camera, yaw),
            player: body.as_ref(),
            world: &view.world,
            biomes,
            daylight,
            place,
            paused: pause,
        };
        self.audio.update(particle_seconds, &hearing);
        view.particles
            .write_instances(camera, &view.world, &mut self.renderer.particles.instances);
        view.update(
            &self.gpu,
            &mut self.renderer,
            camera,
            self.applied.graphics.vertical_distance,
        );
        let fog_tint = view.follow_biome_fog(camera, frame_seconds);
        let openness = view.follow_cave_fog(camera, frame_seconds);
        self.renderer.sky = self
            .sky_frame()
            .with_fog_tint(fog_tint)
            .under_ground(openness);
    }

    fn handle_system_actions(&mut self) -> Result<(), ClientError> {
        if self.input.just_pressed(Action::ToggleDebug) {
            self.debug.toggle();
        }
        if self.input.just_pressed(Action::RenderDistanceDown) {
            self.set_render_distance(self.applied.graphics.render_distance.saturating_sub(1));
        }
        if self.input.just_pressed(Action::RenderDistanceUp) {
            self.set_render_distance(self.applied.graphics.render_distance + 1);
        }
        if self.input.just_pressed(Action::ReloadResources) {
            self.reload_resources()?;
        }
        Ok(())
    }

    /// Changes how far the world is loaded, while playing.
    pub fn set_render_distance(&mut self, distance: u32) {
        let distance = distance.clamp(RENDER_DISTANCE.0, RENDER_DISTANCE.1);
        tracing::info!(distance, "render distance");
        self.screens.change_settings(|s| {
            s.graphics.render_distance = distance;
            s.preset = None;
        });
    }

    fn set_cursor_captured(&mut self, captured: bool) {
        if self.cursor_captured == captured {
            return;
        }
        let window = &self.surface.window;
        let grab = if captured {
            window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            window.set_cursor_grab(CursorGrabMode::None)
        };
        if let Err(error) = grab {
            tracing::warn!(%error, "cursor grab unavailable");
        }
        window.set_cursor_visible(!captured);
        self.cursor_captured = captured;
    }
}

/// About 80 % of the columns inside the view circle: enough to call the world loaded.
fn settled_columns(render_distance: u32) -> usize {
    let r = f64::from(render_distance);
    (std::f64::consts::PI * r * r * 0.8) as usize
}

fn input_for(settings: &Settings) -> InputState {
    let mut input = InputState::new(settings.controls.bindings.clone());
    input.configure(
        &settings.controls.bindings,
        settings.controls.dead_zone_fraction(),
    );
    input
}
