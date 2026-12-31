//! Turns the PNG textures inside the game models into BC7 with mipmaps (KTX2 inside the GLB), which the graphics card reads as they are:
//! a quarter of the memory, and calm pictures from far away. Pictures that are already converted are left alone.
//!
//!   cargo run --release -p compress_textures                    all models in assets/models
//!   cargo run --release -p compress_textures -- FILE.glb ...    only these
//!   ... -- --check                                              change nothing, fail if a model still has a PNG
//!
//! The full-quality PNGs stay in art/*/textures and in the .blend files; export a model again to start over.
//! `image/ktx2` with BC7 is no official glTF, but Bevy reads it; other programs may not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ctt::encoders::Encoder;
use ctt::{AlphaMode, ColorSpace, Container, ConvertSettings, Format, FormatDesc, ImageRef, Quality, SurfaceRef, TargetFormat, TextureKind, convert_and_encode};
use serde_json::{Value, json};

type Res<T> = Result<T, String>;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.iter().any(|a| a == "--check");
    let mut files: Vec<PathBuf> = args.iter().filter(|a| !a.starts_with("--")).map(PathBuf::from).collect();
    if files.is_empty() {
        files = models(Path::new("assets/models"));
    }
    let mut bad = files.is_empty();
    for f in &files {
        let done = if check { is_done(f).and_then(|d| if d { Ok("ok".into()) } else { Err("still has PNG textures".into()) }) } else { convert(f) };
        match done {
            Ok(s) => println!("{}: {s}", f.display()),
            Err(e) => {
                eprintln!("{}: {e}", f.display());
                bad = true;
            }
        }
    }
    std::process::exit(bad as i32);
}

fn models(dir: &Path) -> Vec<PathBuf> {
    let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut all: Vec<PathBuf> = list(dir).iter().filter(|d| d.is_dir()).flat_map(|d| list(d)).filter(|f| f.extension().is_some_and(|e| e == "glb")).collect();
    all.sort();
    all
}

// ------------------------------------------------------------------------------------------------ the GLB file

struct Glb {
    json: Value,
    bin: Vec<u8>,
}
fn u32_at(b: &[u8], i: usize) -> Res<usize> {
    b.get(i..i + 4).map(|q| u32::from_le_bytes(q.try_into().unwrap()) as usize).ok_or("file cut off".into())
}
impl Glb {
    fn read(path: &Path) -> Res<Glb> {
        let b = std::fs::read(path).map_err(|e| e.to_string())?;
        if b.get(..4) != Some(b"glTF") {
            return Err("not a GLB file".into());
        }
        let n = u32_at(&b, 12)?;
        let json = serde_json::from_slice(b.get(20..20 + n).ok_or("file cut off")?).map_err(|e| e.to_string())?;
        let m = u32_at(&b, 20 + n)?;
        let bin = b.get(28 + n..28 + n + m).ok_or("file cut off")?.to_vec();
        Ok(Glb { json, bin })
    }
    /// Through a second file, so that an interrupted run leaves the old model whole.
    fn write(&self, path: &Path) -> Res<()> {
        let mut j = serde_json::to_vec(&self.json).map_err(|e| e.to_string())?;
        j.resize(j.len().next_multiple_of(4), b' ');
        let mut bin = self.bin.clone();
        bin.resize(bin.len().next_multiple_of(4), 0);
        let mut out = b"glTF".to_vec();
        for v in [2, 28 + j.len() + bin.len(), j.len()] {
            out.extend((v as u32).to_le_bytes());
        }
        out.extend(b"JSON");
        out.extend(&j);
        out.extend((bin.len() as u32).to_le_bytes());
        out.extend(b"BIN\0");
        out.extend(&bin);
        let tmp = path.with_extension("glb.tmp");
        std::fs::write(&tmp, out).and_then(|()| std::fs::rename(&tmp, path)).map_err(|e| e.to_string())
    }
    fn list(&self, key: &str) -> &[Value] {
        self.json[key].as_array().map_or(&[], |a| a)
    }
    fn view(&self, i: usize) -> Res<&[u8]> {
        let v = &self.json["bufferViews"][i];
        let at = num(&v["byteOffset"]).unwrap_or(0);
        self.bin.get(at..at + num(&v["byteLength"]).ok_or("buffer view without length")?).ok_or("buffer view outside the file".into())
    }
    /// The numbers of an accessor, `width` to a row.
    fn numbers(&self, i: usize, width: usize) -> Res<Vec<f32>> {
        let a = &self.json["accessors"][i];
        if a.get("sparse").is_some() {
            return Err("sparse accessors are not supported".into());
        }
        let view = num(&a["bufferView"]).ok_or("accessor without data")?;
        let (data, kind, count) = (self.view(view)?, num(&a["componentType"]).unwrap_or(0), num(&a["count"]).unwrap_or(0));
        let size = match kind {
            5121 => 1,
            5123 => 2,
            5125 | 5126 => 4,
            _ => return Err(format!("component type {kind} is not supported")),
        };
        let unit = if a["normalized"] == true { if size == 1 { 255.0 } else { 65535.0 } } else { 1.0 };
        let stride = num(&self.json["bufferViews"][view]["byteStride"]).unwrap_or(size * width);
        let start = num(&a["byteOffset"]).unwrap_or(0);
        let mut out = Vec::with_capacity(count * width);
        for r in 0..count {
            for c in 0..width {
                let at = start + r * stride + c * size;
                let q = data.get(at..at + size).ok_or("accessor outside its view")?;
                out.push(match kind {
                    5121 => q[0] as f32 / unit,
                    5123 => u16::from_le_bytes([q[0], q[1]]) as f32 / unit,
                    5125 => u32::from_le_bytes(q.try_into().unwrap()) as f32, // exact up to 16 million vertices
                    _ => f32::from_le_bytes(q.try_into().unwrap()),
                });
            }
        }
        Ok(out)
    }
}
fn num(v: &Value) -> Option<usize> {
    v.as_u64().map(|n| n as usize)
}
fn is_done(path: &Path) -> Res<bool> {
    Ok(Glb::read(path)?.list("images").iter().all(|i| i["mimeType"] == "image/ktx2"))
}

// ------------------------------------------------------------------------------------------------ what a picture is for

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    Color,
    Data,
    Normal,
}
/// The five places of a material that name a texture.
const PLACES: [(&str, Use); 5] = [
    ("/pbrMetallicRoughness/baseColorTexture", Use::Color),
    ("/emissiveTexture", Use::Color),
    ("/pbrMetallicRoughness/metallicRoughnessTexture", Use::Data),
    ("/occlusionTexture", Use::Data),
    ("/normalTexture", Use::Normal),
];

/// Textures that name the same picture become one: the engine keeps a copy in memory for every texture.
fn merge_textures(json: &mut Value) {
    let Some(old) = json["textures"].as_array().cloned() else { return };
    let mut new: Vec<Value> = vec![];
    let place: Vec<usize> = old
        .iter()
        .map(|t| {
            let same = new.iter().position(|n| n["source"] == t["source"] && n["sampler"] == t["sampler"]);
            same.unwrap_or_else(|| {
                new.push(t.clone());
                new.len() - 1
            })
        })
        .collect();
    json["textures"] = new.into();
    for m in json["materials"].as_array_mut().into_iter().flatten() {
        for (p, _) in PLACES {
            if let Some(i) = m.pointer_mut(p).and_then(|t| t.get_mut("index"))
                && let Some(k) = num(i)
            {
                *i = place[k].into();
            }
        }
    }
}

/// For every picture: its use, and the texture coordinates of all triangles that show it.
#[allow(clippy::type_complexity)]
fn uses(glb: &Glb) -> Res<BTreeMap<usize, (Use, Vec<[[f32; 2]; 3]>)>> {
    let mut out: BTreeMap<usize, (Use, BTreeSet<(usize, Option<usize>)>)> = BTreeMap::new();
    let mut by_material: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new(); // material -> (picture, set of coordinates)
    for (m, mat) in glb.list("materials").iter().enumerate() {
        for (p, u) in PLACES {
            let Some(t) = mat.pointer(p) else { continue };
            let image = num(&glb.json["textures"][num(&t["index"]).ok_or("texture without index")?]["source"]).ok_or("texture without picture")?;
            let known = out.entry(image).or_insert((u, BTreeSet::new()));
            if known.0 != u {
                return Err(format!("picture {image} is used both as {:?} and {u:?}", known.0));
            }
            by_material.entry(m).or_default().push((image, num(&t["texCoord"]).unwrap_or(0)));
        }
    }
    for q in glb.list("meshes").iter().flat_map(|m| m["primitives"].as_array().into_iter().flatten()) {
        if num(&q["mode"]).unwrap_or(4) != 4 {
            continue;
        }
        for (image, set) in num(&q["material"]).and_then(|m| by_material.get(&m)).into_iter().flatten() {
            if let Some(uv) = num(&q["attributes"][format!("TEXCOORD_{set}")]) {
                out.get_mut(image).unwrap().1.insert((uv, num(&q["indices"])));
            }
        }
    }
    let mut done = BTreeMap::new();
    for (image, (u, sets)) in out {
        let mut tris = vec![];
        for (uv, idx) in sets {
            let uv = glb.numbers(uv, 2)?;
            let idx: Vec<usize> = match idx {
                Some(i) => glb.numbers(i, 1)?.iter().map(|n| *n as usize).collect(),
                None => (0..uv.len() / 2).collect(),
            };
            let at = |i: usize| uv.get(2 * i..2 * i + 2).map(|q| [q[0], q[1]]).ok_or("index outside the vertices");
            for t in idx.chunks_exact(3) {
                tris.push([at(t[0])?, at(t[1])?, at(t[2])?]);
            }
        }
        done.insert(image, (u, tris));
    }
    Ok(done)
}

// ------------------------------------------------------------------------------------------------ smaller copies

/// Which texels the triangles touch, even slightly. Coordinates outside 0..1 wrap around.
fn cover(tris: &[[[f32; 2]; 3]], w: usize, h: usize) -> Vec<bool> {
    let mut m = vec![false; w * h];
    for t in tris {
        let p = t.map(|q| [q[0] * w as f32 - 0.5, q[1] * h as f32 - 0.5]);
        let lo = |k: usize| (p[0][k].min(p[1][k]).min(p[2][k]) - 0.49).ceil() as i64;
        let hi = |k: usize| (p[0][k].max(p[1][k]).max(p[2][k]) + 0.49).floor() as i64;
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        for y in lo(1)..=hi(1).min(lo(1) + h as i64 - 1) {
            for x in lo(0)..=hi(0).min(lo(0) + w as i64 - 1) {
                let inside = (0..3).all(|i| {
                    let (a, b) = (p[i], p[(i + 1) % 3]);
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let side = (dx * (y as f32 - a[1]) - dy * (x as f32 - a[0])) * area.signum();
                    side >= -0.71 * (dx * dx + dy * dy).sqrt()
                });
                if inside {
                    m[y.rem_euclid(h as i64) as usize * w + x.rem_euclid(w as i64) as usize] = true;
                }
            }
        }
    }
    m
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

struct Level {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
    /// Share of each texel that the model shows.
    seen: Vec<f32>,
}

/// The picture, then half of it, a quarter ... down to one texel. What the model does not show (the background between the pieces
/// of a texture) has no say; there the smaller copies take the colour of their surroundings.
fn levels(rgba: &[u8], w: usize, h: usize, kind: Use, seen: &[bool]) -> Vec<Vec<u8>> {
    let decode: Vec<f32> = (0..256).map(|i| i as f32 / 255.0).map(|c| match kind { Use::Color => to_linear(c), Use::Data => c, Use::Normal => c * 2.0 - 1.0 }).collect();
    let nobody = !seen.iter().any(|s| *s);
    let first = Level {
        w,
        h,
        px: rgba.chunks_exact(4).map(|p| [0, 1, 2].map(|k| decode[p[k] as usize])).collect(),
        seen: seen.iter().map(|s| (*s || nobody) as u8 as f32).collect(),
    };
    let mut all = vec![first];
    while all.last().is_some_and(|l| l.w > 1 || l.h > 1) {
        let a = all.last().unwrap();
        let (nw, nh) = ((a.w / 2).max(1), (a.h / 2).max(1));
        let mut b = Level { w: nw, h: nh, px: Vec::with_capacity(nw * nh), seen: Vec::with_capacity(nw * nh) };
        for y in 0..nh {
            for x in 0..nw {
                let (mut sum, mut weight, mut plain) = ([0.0; 3], 0.0, [0.0; 3]);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = (2 * y + dy).min(a.h - 1) * a.w + (2 * x + dx).min(a.w - 1);
                    for k in 0..3 {
                        sum[k] += a.px[i][k] * a.seen[i];
                        plain[k] += a.px[i][k] / 4.0;
                    }
                    weight += a.seen[i];
                }
                let mut p = if weight > 0.0 { sum.map(|s| s / weight) } else { plain };
                if kind == Use::Normal {
                    let len = p.iter().map(|c| c * c).sum::<f32>().sqrt();
                    p = if len > 1e-4 { p.map(|c| c / len) } else { [0.0, 0.0, 1.0] };
                }
                b.px.push(p);
                b.seen.push(weight / 4.0);
            }
        }
        all.push(b);
    }
    for i in (1..all.len() - 1).rev() {
        let (fine, coarse) = all.split_at_mut(i + 1);
        let (a, b) = (&mut fine[i], &coarse[0]);
        for y in 0..a.h {
            for x in 0..a.w {
                if a.seen[y * a.w + x] == 0.0 {
                    a.px[y * a.w + x] = b.px[(y / 2).min(b.h - 1) * b.w + (x / 2).min(b.w - 1)];
                }
            }
        }
    }
    let encode = |c: f32| match kind { Use::Color => to_srgb(c), Use::Data => c, Use::Normal => c * 0.5 + 0.5 };
    let mut out = vec![rgba.to_vec()]; // the full picture stays exactly as it was
    out.extend(all[1..].iter().map(|l| l.px.iter().flat_map(|p| { let q = p.map(|c| (encode(c).clamp(0.0, 1.0) * 255.0 + 0.5) as u8); [q[0], q[1], q[2], 255] }).collect()));
    out
}

// ------------------------------------------------------------------------------------------------ the conversion

fn decode_png(data: &[u8]) -> Res<(Vec<u8>, usize, usize)> {
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; r.output_buffer_size().ok_or("picture too large")?];
    let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let n = info.color_type.samples();
    // no material of the game is transparent: alpha is not kept
    let rgba = buf[..info.buffer_size()].chunks_exact(n).flat_map(|p| if n < 3 { [p[0], p[0], p[0], 255] } else { [p[0], p[1], p[2], 255] }).collect();
    Ok((rgba, info.width as usize, info.height as usize))
}

fn compress(data: &[u8], kind: Use, tris: &[[[f32; 2]; 3]]) -> Res<Vec<u8>> {
    let (rgba, w, h) = decode_png(data)?;
    if w % 4 != 0 || h % 4 != 0 {
        return Err(format!("{w} x {h}: both sides must be divisible by 4"));
    }
    let mips = levels(&rgba, w, h, kind, &cover(tris, w, h));
    let surfaces = mips.iter().enumerate().map(|(i, data)| {
        let (w, h) = ((w >> i).max(1) as u32, (h >> i).max(1) as u32);
        SurfaceRef { data, width: w, height: h, depth: 1, stride: w * 4, slice_stride: 0 }
    });
    let (from, to, color_space) = match kind {
        Use::Color => (Format::R8G8B8A8_SRGB, Format::BC7_SRGB_BLOCK, ColorSpace::Srgb),
        _ => (Format::R8G8B8A8_UNORM, Format::BC7_UNORM_BLOCK, ColorSpace::Linear),
    };
    let image = ImageRef { surfaces: vec![surfaces.collect()], kind: TextureKind::Texture2D, desc: FormatDesc { format: from, color_space, alpha: AlphaMode::Opaque } };
    let settings = ConvertSettings { format: Some(TargetFormat::Compressed { format: to, encoder: Encoder::Auto }), quality: Quality::Basic, ..Default::default() };
    match convert_and_encode(image, settings, Container::ktx2_zstd(15)) {
        Ok(k) => Ok(k),
        Err(e) => Err(e.to_string()),
    }
}

fn convert(path: &Path) -> Res<String> {
    let mut glb = Glb::read(path)?;
    if is_done(path)? {
        return Ok("already converted".into());
    }
    if glb.list("buffers").len() != 1 || glb.list("materials").iter().any(|m| m.get("alphaMode").is_some_and(|a| a != "OPAQUE")) {
        return Err("only models with one buffer and without transparent materials are supported".into());
    }
    let before = glb.list("textures").len();
    merge_textures(&mut glb.json);
    let used = uses(&glb)?;
    let mut jobs = vec![];
    for (i, im) in glb.list("images").iter().enumerate() {
        if im["mimeType"] == "image/png" {
            let (kind, tris) = used.get(&i).ok_or(format!("picture {i} is not used by any material"))?;
            jobs.push((num(&im["bufferView"]).ok_or("picture outside the file")?, *kind, tris));
        }
    }
    // several pictures at a time; a 4096 picture needs about 0.5 GB while it is worked on
    let (next, done) = (Mutex::new(0), Mutex::new(BTreeMap::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(1, 12) {
            s.spawn(|| {
                loop {
                    let i = { let mut n = next.lock().unwrap(); *n += 1; *n - 1 };
                    let Some((view, kind, tris)) = jobs.get(i) else { break };
                    let r = glb.view(*view).and_then(|d| compress(d, *kind, tris));
                    done.lock().unwrap().insert(*view, r);
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    let count = done.len();
    // put the file together again
    let mut bin: Vec<u8> = vec![];
    let mut places = vec![];
    for i in 0..glb.list("bufferViews").len() {
        let new = done.remove(&i).transpose()?;
        let data = new.as_deref().map_or_else(|| glb.view(i), Ok)?;
        bin.resize(bin.len().next_multiple_of(16), 0);
        places.push((bin.len(), data.len()));
        bin.extend(data);
    }
    for (i, (at, len)) in places.into_iter().enumerate() {
        glb.json["bufferViews"][i]["byteOffset"] = at.into();
        glb.json["bufferViews"][i]["byteLength"] = len.into();
    }
    for im in glb.json["images"].as_array_mut().into_iter().flatten() {
        im["mimeType"] = json!("image/ktx2");
    }
    let old = glb.bin.len();
    glb.json["buffers"][0]["byteLength"] = bin.len().into();
    glb.bin = bin;
    let twice = before - glb.list("textures").len();
    glb.write(path)?;
    Ok(format!("{count} pictures, {} MB -> {} MB{}", old >> 20, glb.bin.len() >> 20, if twice > 0 { format!(", {twice} no longer twice in memory") } else { String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_does_not_bleed_into_smaller_copies() {
        // left half shown and white, right half background and black
        let rgba: Vec<u8> = (0..64).flat_map(|i| if i % 8 < 3 { [255; 4] } else { [0, 0, 0, 255] }).collect();
        let seen: Vec<bool> = (0..64).map(|i| i % 8 < 3).collect();
        let l = levels(&rgba, 8, 8, Use::Color, &seen);
        assert_eq!(l.iter().map(|m| m.len() / 4).collect::<Vec<_>>(), [64, 16, 4, 1]);
        assert_eq!(l[0], rgba);
        assert!(l[1..].iter().flatten().all(|v| *v == 255));
    }

    #[test]
    fn normals_stay_one_long_and_colours_mix_in_light() {
        let l = levels(&[255, 128, 128, 255, 128, 128, 255, 255, 255, 128, 128, 255, 128, 128, 255, 255], 2, 2, Use::Normal, &[true; 4]);
        let n = [0, 1, 2].map(|k| l[1][k] as f32 / 127.5 - 1.0);
        assert!((n.iter().map(|c| c * c).sum::<f32>() - 1.0).abs() < 0.02 && (n[0] - n[2]).abs() < 0.02);
        let l = levels(&[255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255], 2, 2, Use::Color, &[true; 4]);
        assert_eq!(l[1][0], 188); // half the light, not half the number
    }

    #[test]
    fn triangles_cover_their_texels() {
        let m = cover(&[[[0.0, 0.0], [0.5, 0.0], [0.0, 0.5]]], 16, 16);
        assert!(m[0] && m[2 * 16 + 2] && !m[10 * 16 + 10] && !m[15 * 16 + 8]);
        let m = cover(&[[[1.0, 0.0], [1.5, 0.0], [1.0, 0.5]]], 16, 16); // wraps around
        assert!(m[2 * 16 + 2] && !m[10 * 16 + 10]);
    }

    #[test]
    fn same_pictures_become_one() {
        let mut j = json!({"textures": [{"source": 0}, {"source": 1}, {"source": 0}], "materials": [{"normalTexture": {"index": 1}, "emissiveTexture": {"index": 2}}]});
        merge_textures(&mut j);
        assert_eq!(j["textures"].as_array().unwrap().len(), 2);
        assert_eq!((&j["materials"][0]["emissiveTexture"]["index"], &j["materials"][0]["normalTexture"]["index"]), (&json!(0), &json!(1)));
    }
}
