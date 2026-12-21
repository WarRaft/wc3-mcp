//! Textures: `blp_image` shows one (BLP, DDS, TGA; a map's war3map.shd)
//! as a PNG with what it is (`wc3_server::texture`, the editor's own
//! decoder); `blp_write` writes a picture (PNG, JPEG, GIF, TGA, BLP, DDS)
//! as a BLP1 JPEG, the kind the game and World Editor use (`blp-rs`:
//! as ijl15.dll writes it, to the byte).

use serde_json::{Value, json};

pub fn tools() -> Value {
    json!([
        {
            "name": "blp_image",
            "description": "A texture as a picture (PNG) and what it is: BLP (BLP1/BLP2: JPEG, palette, DXT), DDS (DXT1/3/5, BC5, DX10), TGA, a map's war3map.shd; version, encoding, alpha bits, size, its mips. From a file on disk (`path`, or `path` inside `archive`) or as a project's layers find it (`name`: looked up as the game looks a texture up, .dds .tga .blp). The base mip, or the biggest no larger than 1024 on a side unless `mip` is given.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The texture on disk: .blp .dds .tga .shd; with `archive`, its name inside"},
                    "archive": crate::source::archive_schema(),
                    "name": {"type": "string", "description": "Instead of `path`: the texture as the game names it (ReplaceableTextures\\CommandButtons\\BTNFootman), through the project's layers"},
                    "game": crate::source::game_schema(),
                    "roots": crate::source::roots_schema(),
                    "project": crate::source::project_schema(),
                    "mip": {"type": "integer", "minimum": 0, "description": "Which mip: 0 is the biggest"},
                },
            },
        },
        {
            "name": "blp_write",
            "description": "Writes a picture as a BLP1 JPEG (what the game's and World Editor's textures are): from a PNG, JPEG, GIF, TGA, BLP or DDS on disk. Alpha kept when the picture has any (8 bits), none otherwise; a side not a power of two scaled up to one, then the picture made smaller till its longest side is `side` (512 unless said: 1.26a draws no more of a BLP, a bigger one only takes room). Every mip made: the game draws a texture without some of them black, at once or from afar and at a low texture quality.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "from": {"type": "string", "description": "The picture on disk"},
                    "path": {"type": "string", "description": "The .blp to write"},
                    "quality": {"type": "integer", "minimum": 1, "maximum": 100, "description": "The JPEG's quality (default 85, World Editor's)"},
                    "side": {"type": "integer", "minimum": 0, "maximum": 32768, "description": "The longest side, by what it's for (default 512): 64 an icon, 128 one for 2K and 4K screens, 256 a unit, building or doodad, 512 ground, interface or a big model; 0: any, as the picture is"},
                },
                "required": ["from", "path"],
            },
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "blp_image" => image(args),
        "blp_write" => write(args),
        _ => return None,
    })
}

/// The longest side shown unless a mip is asked for.
const SHOWN: u32 = 1024;

fn image(args: &Value) -> Result<Value, String> {
    let (name, bytes) = match (args.get("path").and_then(Value::as_str), args.get("name").and_then(Value::as_str)) {
        (Some(p), _) => (p.to_string(), crate::source::read_bytes(p, args.get("archive").and_then(Value::as_str))?),
        (None, Some(n)) => {
            let lookup = crate::source::lookup(args);
            if lookup.is_empty() {
                return Err(format!("no files to look in: {}", crate::source::layers_named(args)));
            }
            let (game, _) = lookup.open();
            let n = n.replace('/', "\\");
            let (found, b, _) = game.find_resource(&n, wc3_build::resource::Kind::Texture).ok_or(format!("no {n} in the layers (.dds .tga .blp tried)"))?;
            (found, b)
        }
        (None, None) => return Err("`path` or `name` is needed".into()),
    };
    let t = wc3_server::texture::decode_file(&name, &bytes);
    if !t.error.is_empty() {
        return Err(format!("{name}: {}", t.error));
    }
    let good: Vec<(usize, &wc3_server::texture::Mip)> = t.mips.iter().enumerate().filter(|(_, m)| m.error.is_empty() && !m.rgba.is_empty()).collect();
    let (index, mip) = match args.get("mip").and_then(Value::as_u64) {
        Some(i) => {
            let i = i as usize;
            let m = t.mips.get(i).ok_or(format!("{name} has {} mips", t.mips.len()))?;
            if !m.error.is_empty() || m.rgba.is_empty() {
                return Err(format!("{name}: mip {i}: {}", m.error));
            }
            (i, m)
        }
        None => *good.iter().find(|(_, m)| m.width.max(m.height) <= SHOWN).or(good.last()).ok_or(format!("{name}: no picture in it"))?,
    };
    let sizes: Vec<String> = t.mips.iter().map(|m| format!("{}x{}", m.width, m.height)).collect();
    let text = format!(
        "{name}: {} {}, alpha {} bits, {}x{}; mips {}. Shown: mip {index}, {}x{}.",
        t.version, t.encoding, t.alpha_bits, t.width, t.height, sizes.join(" "), mip.width, mip.height
    );
    let png = wc3_editor::png::encode(mip.width, mip.height, &mip.rgba);
    Ok(json!({"mcp_content": [
        {"type": "text", "text": text},
        {"type": "image", "data": wc3_editor::png::base64(&png), "mimeType": "image/png"},
    ]}))
}

fn write(args: &Value) -> Result<Value, String> {
    let from = crate::source::arg_str(args, "from")?;
    let path = crate::source::arg_str(args, "path")?;
    let bytes = std::fs::read(from).map_err(|e| format!("{from}: {e}"))?;
    // The game's kinds by the editor's decoder; the rest by `image`.
    let t = wc3_server::texture::decode(&bytes);
    let (w, h, rgba) = match t.mips.first().filter(|m| t.error.is_empty() && !m.rgba.is_empty()) {
        Some(m) => (m.width, m.height, m.rgba.clone()),
        None => {
            let img = blp::image::load_from_memory(&bytes).map_err(|e| format!("{from}: not a picture this reads: {e}"))?.to_rgba8();
            (img.width(), img.height(), img.into_raw())
        }
    };
    let quality = args.get("quality").and_then(Value::as_u64).unwrap_or(85).clamp(1, 100) as u8;
    let side = args.get("side").and_then(Value::as_u64).map_or(wc3_server::texture::GAME_SIDE, |v| v.min(32768) as u32);
    let (tw, th) = wc3_server::texture::blp_size(w, h, side);
    let picture = blp::image::RgbaImage::from_raw(w, h, rgba).ok_or("a picture of another size than it says")?;
    let picture = if (tw, th) == (w, h) { picture } else { blp::image::imageops::resize(&picture, tw, th, blp::image::imageops::FilterType::Lanczos3) };
    let image = blp::AnyImage::from_rgba(picture.into_raw(), tw, th).map_err(|e| format!("{e:?}"))?;
    let out = image.encode(&blp::EncodeOptions::Blp { quality, mip_options: None, raw: None }).map_err(|e| format!("{path}: {e:?}"))?;
    let back = wc3_server::texture::decode(&out);
    std::fs::write(path, &out).map_err(|e| format!("{path}: {e}"))?;
    Ok(json!({"path": path, "from": [w, h], "size": out.len(), "width": back.width, "height": back.height, "alpha_bits": back.alpha_bits, "mips": back.mips.len()}))
}

#[cfg(test)]
#[path = "blp.test.rs"]
mod tests;
