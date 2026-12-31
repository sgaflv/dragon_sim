//! Texture quality. The models carry BC7 textures with mipmaps (made by `tools/compress_textures`), full size first; with
//! `--textures low` the full-size copy is left out before anything goes to the graphics card: a quarter of the memory.

use bevy::asset::AssetEventSystems;
use bevy::prelude::*;

/// Textures that are not larger than this are kept whole also at low quality.
const SMALL: u32 = 512;

#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub enum TextureQuality {
    #[default]
    High,
    Low,
}
impl TextureQuality {
    /// The value of `--textures`.
    pub fn parse(arg: Option<String>) -> Self {
        match arg.as_deref() {
            Some("high") => Self::High,
            Some("low") => Self::Low,
            _ => {
                eprintln!("--textures needs high or low");
                std::process::exit(2);
            }
        }
    }
}

pub struct TexturesPlugin(pub TextureQuality);
impl Plugin for TexturesPlugin {
    fn build(&self, app: &mut App) {
        // after the events of this frame's new pictures, before the renderer takes them over
        app.insert_resource(self.0).add_systems(PostUpdate, new_textures.after(AssetEventSystems));
    }
}

fn new_textures(quality: Res<TextureQuality>, mut events: MessageReader<AssetEvent<Image>>, mut images: ResMut<Assets<Image>>) {
    let new: Vec<_> = events.read().filter_map(|e| if let AssetEvent::Added { id } = e { Some(*id) } else { None }).collect();
    if new.is_empty() {
        return;
    }
    for id in new {
        if *quality == TextureQuality::Low
            && let Some(image) = images.get_mut_untracked(id)
        {
            drop_largest(image);
        }
    }
    let bytes: usize = images.iter().filter_map(|(_, i)| i.data.as_ref()).map(Vec::len).sum();
    info!("textures in use: {} MB ({:?} quality)", bytes >> 20, *quality);
}

/// Leaves out the full-size copy of a compressed picture.
fn drop_largest(image: &mut Image) {
    let d = &mut image.texture_descriptor;
    let (w, h) = (d.size.width, d.size.height);
    if !d.format.is_compressed() || d.mip_level_count < 2 || d.size.depth_or_array_layers != 1 || w.max(h) <= SMALL || !(w / 2).is_multiple_of(4) || !(h / 2).is_multiple_of(4) {
        return;
    }
    let ((bw, bh), Some(block)) = (d.format.block_dimensions(), d.format.block_copy_size(None)) else { return };
    let full = (w.div_ceil(bw) * h.div_ceil(bh) * block) as usize;
    let Some(data) = image.data.as_mut().filter(|b| b.len() > full) else { return };
    data.drain(..full);
    data.shrink_to_fit();
    d.size.width = w / 2;
    d.size.height = h / 2;
    d.mip_level_count -= 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    #[test]
    fn low_quality_leaves_out_the_full_size() {
        let size = |w: u32, h: u32| (w.div_ceil(4) * h.div_ceil(4) * 16) as usize;
        let mut image = Image::new_uninit(Extent3d { width: 1024, height: 2048, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Bc7RgbaUnorm, RenderAssetUsages::default());
        image.texture_descriptor.mip_level_count = 2;
        let mut data = vec![1; size(1024, 2048)];
        data.extend(vec![2; size(512, 1024)]);
        image.data = Some(data);
        drop_largest(&mut image);
        assert_eq!((image.width(), image.height(), image.texture_descriptor.mip_level_count), (512, 1024, 1));
        assert!(image.data.as_ref().is_some_and(|d| d.len() == size(512, 1024) && d.iter().all(|b| *b == 2)));
        drop_largest(&mut image); // no smaller copy is left: stays
        assert_eq!(image.width(), 512);
    }

    /// Whoever exports a model from Blender has to run `cargo run --release -p compress_textures` afterwards.
    #[test]
    fn all_models_are_compressed() {
        for dir in std::fs::read_dir("assets/models").unwrap().flatten().filter(|d| d.path().is_dir()) {
            for f in std::fs::read_dir(dir.path()).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "glb")) {
                let b = std::fs::read(f.path()).unwrap();
                let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
                assert!(!String::from_utf8_lossy(&b[20..20 + n]).contains("image/png"), "{} still has PNG textures: run compress_textures", f.path().display());
            }
        }
    }
}
