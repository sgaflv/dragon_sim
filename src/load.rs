//! How much work the game gives the computer. Without a limit it draws as often as the screen can show, on a fast screen
//! 144 or 240 pictures a second, and both the processor and the graphics card work for each: `--fps` sets the most
//! (60 by itself), and with the window in the background there are fewer still. Low quality, the default, makes each
//! picture cheaper for the graphics card; `--quality high` draws everything as finely as it can.

use std::time::{Duration, Instant};

use bevy::anti_alias::fxaa::Fxaa;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::post_process::motion_blur::MotionBlur;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub const FPS: u32 = 60;
/// With the window in the background.
const FPS_BEHIND: u32 = 20;

pub struct LoadPlugin {
    /// the most pictures a second; 0: as many as the screen shows; none: never wait, not even in the background
    pub fps: Option<u32>,
    pub low: bool,
}
#[derive(Resource)]
struct Limit(u32);

impl Plugin for LoadPlugin {
    fn build(&self, app: &mut App) {
        if let Some(fps) = self.fps {
            app.insert_resource(Limit(fps)).add_systems(Last, pace);
        }
        if self.low {
            app.insert_resource(DirectionalLightShadowMap { size: 1024 }).add_systems(PostStartup, cheaper);
        }
    }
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
