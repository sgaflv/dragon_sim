//! How much work the game gives the computer. Without a limit it draws as often as the screen can show, on a fast screen
//! 144 or 240 pictures a second, and both the processor and the graphics card work for each: `--fps` sets the most
//! (60 by itself), and with the window in the background there are fewer still. Low quality, the default, makes each
//! picture cheaper for the graphics card; `--quality high` draws everything as finely as it can.

use std::time::Duration;

use bevy::anti_alias::fxaa::Fxaa;
use bevy::gltf::Gltf;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::platform::time::Instant;
use bevy::post_process::motion_blur::MotionBlur;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::world_serialization::WorldAssetRoot;

pub const FPS: u32 = 60;
/// With the window in the background.
const FPS_BEHIND: u32 = 20;

pub struct LoadPlugin {
    /// the most pictures a second; 0: as many as the screen shows; none: never wait, not even in the background
    pub fps: Option<u32>,
    pub low: bool,
}
/// An entity that gets the body in this model once it is loaded. The body is taken from the loaded file: asked for by
/// itself (`#Scene0`) beside the file, the file is loaded twice, and when the second one arrives Bevy makes the body anew
/// and whoever holds its bones or its player holds dead ones.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct BodyOf(pub Handle<Gltf>);

fn embody(mut commands: Commands, gltfs: Res<Assets<Gltf>>, assets: Res<AssetServer>, waiting: Query<(Entity, &BodyOf), Without<WorldAssetRoot>>) {
    for (e, body) in &waiting {
        if let Some(scene) = gltfs.get(&body.0).filter(|_| assets.is_loaded_with_dependencies(&body.0)).and_then(|g| g.scenes.first()) {
            // unless it is taken away in this very frame
            commands.entity(e).try_insert(WorldAssetRoot(scene.clone()));
        }
    }
}

#[derive(Resource)]
struct Limit(u32);

impl Plugin for LoadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, embody);
        if let Some(fps) = self.fps.filter(|_| cfg!(not(target_arch = "wasm32"))) {
            app.insert_resource(Limit(fps)).add_systems(Last, pace);
        }
        if self.low {
            app.insert_resource(DirectionalLightShadowMap { size: 1024 }).add_systems(PostStartup, cheaper);
        }
    }
}

/// Seconds since 1970, to begin every game differently.
#[cfg(not(target_arch = "wasm32"))]
pub fn clock() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32)
}
#[cfg(target_arch = "wasm32")]
pub fn clock() -> u32 {
    (js_sys::Date::now() / 1000.0) as u32
}

/// When the next picture is due: a period after the last was, or now if that is past. Late ones are not caught up.
fn due(last: Option<Instant>, now: Instant, fps: u32) -> Instant {
    match last {
        Some(l) if fps > 0 => (l + Duration::from_secs(1) / fps).max(now),
        _ => now,
    }
}

/// The most pictures a second now: in the background few, or fewer if so asked.
fn allowed(limit: u32, behind: bool) -> u32 {
    match (behind, limit) {
        (false, n) => n,
        (true, 0) => FPS_BEHIND,
        (true, n) => n.min(FPS_BEHIND),
    }
}

fn pace(limit: Res<Limit>, window: Query<&Window, With<PrimaryWindow>>, mut last: Local<Option<Instant>>) {
    let behind = window.single().is_ok_and(|w| !w.focused);
    let now = Instant::now();
    let next = due(*last, now, allowed(limit.0, behind));
    // the browser says itself when to draw, and must not be held up
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::sleep(next - now);
    *last = Some(next);
}

/// Smooths edges in the finished picture instead of drawing each four times, casts shadows less far, and smears nothing.
fn cheaper(mut commands: Commands, cameras: Query<Entity, With<Camera3d>>, suns: Query<(Entity, &DirectionalLight)>) {
    for c in &cameras {
        commands.entity(c).insert((Msaa::Off, Fxaa::default())).remove::<MotionBlur>();
    }
    for (e, sun) in &suns {
        if sun.shadow_maps_enabled {
            commands.entity(e).insert(CascadeShadowConfigBuilder { num_cascades: 3, maximum_distance: 600.0, first_cascade_far_bound: 45.0, ..default() }.build());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_come_no_faster_than_the_limit_and_late_ones_at_once() {
        let t = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(due(Some(t), t + ms(4), 50), t + ms(20));
        assert_eq!(due(Some(t), t + ms(35), 50), t + ms(35));
        assert_eq!(due(Some(t), t + ms(4), 0), t + ms(4));
        assert_eq!(due(None, t, 50), t);
        assert_eq!([(0, false), (60, false), (0, true), (60, true), (5, true)].map(|(n, b)| allowed(n, b)), [0, 60, 20, 20, 5]);
    }
}
