//! Pictures for agents, as the editor's image viewer does them:
//!
//! - `image_edit`: crop, trim, square, rotate, flip, resize, powers of
//!   two, in order, written in the format its name says (BLP, PNG, TGA,
//!   JPEG: `wc3_server::texture::convert`);
//! - background removal (`rmbg-rs`) with the networks the extension
//!   downloads, kept where it keeps them (`WC3_RMBG_HOME`, else VS Code's
//!   global storage of the extension): `rmbg_models` lists them,
//!   `rmbg_download` downloads ONNX Runtime and a network (hashes
//!   checked), `image_rmbg` cuts a picture out (how strict, a hard edge,
//!   a sticker's outline);
//! - icons (`wc3_server::icons`): `icon_sets` a project's sets, their
//!   parameters and variants; `icon_preview` a picture's variants by a set
//!   as pictures.
//!
//! Each gives back a picture of what it made, to look at.

use std::path::{Path, PathBuf};

use blp::image::{RgbaImage, imageops};
use serde_json::{Value, json};

pub fn tools() -> Value {
    let picture_out = json!({"type": "string", "description": "Where to write it (.blp .png .tga .jpg, its format by the extension); the picture itself when left out"});
    json!([
        {
            "name": "image_edit",
            "description": "Edits a picture as the image viewer's Edit does, the operations in order: crop {x,y,width,height}; trim (the edges all clear, or of the corner's colour, cut off); square (made square, clear around); rotate {turns: 1 clockwise, -1 the other way, 2}; flip {axis: x (left to right) | y (upside down)}; resize {width, height} (one given: the other keeps the shape); pow2 (each side the nearest power of two, as BLP keeps). Reads anything the viewer reads (BLP, DDS, TGA, PNG, JPEG, GIF, WebP, BMP, PSD ...); writes BLP (quality, all mips), PNG, TGA or JPEG by `path`'s extension. Gives back what it wrote, as a picture.",
            "inputSchema": {"type": "object", "properties": {
                "from": {"type": "string", "description": "The picture on disk"},
                "path": picture_out,
                "ops": {"type": "array", "items": {"type": "object", "properties": {"op": {"type": "string", "enum": ["crop", "trim", "square", "rotate", "flip", "resize", "pow2"]}}, "required": ["op"]}, "description": "The operations, in order: [{\"op\":\"trim\"},{\"op\":\"square\"},{\"op\":\"resize\",\"width\":64}]; none: the picture only converted to `path`'s format"},
                "quality": {"type": "integer", "minimum": 1, "maximum": 100, "description": "BLP's and JPEG's quality (default 90)"},
            }, "required": ["from"]},
        },
        {
            "name": "image_grid_cut",
            "description": "Cuts a sheet of pictures (icons drawn on one image, a sprite sheet) into cells, as the image viewer's Grid Cut does: on each side an offset and a cell's size; left out, the grid is guessed (the corner's colour the background, the runs of something between lines of it, their most common pitch). Writes each cell into `dir` (default <name>_cells beside it) as <name>_<row>_<column> in `format`; empty cells (all clear, or the corner's colour) left out unless `keep_empty`. Gives back the grid used and the sheet with the grid drawn over it.",
            "inputSchema": {"type": "object", "properties": {
                "from": {"type": "string", "description": "The sheet on disk"},
                "dir": {"type": "string", "description": "Where the cells go"},
                "x_offset": {"type": "integer", "minimum": 0}, "cell_width": {"type": "integer", "minimum": 1},
                "y_offset": {"type": "integer", "minimum": 0}, "cell_height": {"type": "integer", "minimum": 1},
                "format": {"type": "string", "enum": ["png", "blp", "tga", "jpg"], "description": "Default png"},
                "keep_empty": {"type": "boolean"},
                "dry_run": {"type": "boolean", "description": "Only the grid and its picture, nothing written"},
            }, "required": ["from"]},
        },
        {
            "name": "mdx_frames",
            "description": "A model's animation recorded as pictures, for previews, as the model viewer's Frames records it: drawn by the WC3 extension in VS Code (open, with the extension: the viewer's own drawing, particles and ribbons and team colour as it shows them), the model opened beside and closed again. The camera fits the model, then turns round it (`camera.yaw` degrees), above it (`camera.pitch`), closer (`camera.zoom` times); `box` the part of the view kept (fractions of it; all of it by default: nothing cut by itself, as effects fly far). An animated WebP with its transparency by default (or PNGs, a sheet, a GIF). Gives back the files and its first frame.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .mdx or .mdl on disk"},
                "out": {"type": "string", "description": "The folder to write into (default: the model's)"},
                "sequence": {"description": "The animation: its name (Stand, Attack - 1; the first starting with it), or its index (default Stand)"},
                "format": {"type": "string", "enum": ["webp", "png", "sheet", "gif"]},
                "fps": {"type": "integer", "minimum": 1, "maximum": 60, "description": "Frames a second (default 15)"},
                "scale": {"type": "number", "minimum": 1, "maximum": 4, "description": "The view's pixels times this (default 1)"},
                "quality": {"type": "number", "description": "WebP: 1 lossless, else 0.75 to 0.9 (default 0.9)"},
                "angles": {"type": "integer", "enum": [1, 4, 8], "description": "Round the model, one after another"},
                "transparent": {"type": "boolean", "description": "No background (default true)"},
                "camera": {"type": "object", "properties": {"yaw": {"type": "number"}, "pitch": {"type": "number"}, "zoom": {"type": "number"}}},
                "box": {"type": "object", "description": "The part of the view kept, as fractions: {x, y, w, h}", "properties": {"x": {"type": "number"}, "y": {"type": "number"}, "w": {"type": "number"}, "h": {"type": "number"}}},
            }, "required": ["path"]},
        },
        {
            "name": "rmbg_models",
            "description": "The networks background removal can use (U2-Net, IS-Net, BiRefNet, BEN2 ..., and the user's own from VS Code's wc3.rmbg.customModels): id, what it's good for, size, whether it's downloaded (or an update is there), and whether ONNX Runtime is. Kept where the WC3 extension keeps them, shared with it.",
            "inputSchema": {"type": "object", "properties": {}},
        },
        {
            "name": "rmbg_download",
            "description": "Downloads a network by its id (rmbg_models), and ONNX Runtime for this system if it isn't there (the official build, from PyPI's onnxruntime wheel), each hash checked; where the WC3 extension keeps them, so VS Code has them too. Big ones take minutes (BiRefNet: 930 MB).",
            "inputSchema": {"type": "object", "properties": {"model": {"type": "string", "description": "The network's id"}, "again": {"type": "boolean", "description": "Downloaded again even when it's there (an update)"}}, "required": ["model"]},
        },
        {
            "name": "image_rmbg",
            "description": "Removes a picture's background with a network (downloaded: rmbg_models, rmbg_download): its mask cut as asked — threshold (0..254: under it clear, the rest stretched to opaque; 0 the mask as it is), binary (no half-clear edge) — and a sticker's outline when asked. Writes PNG (or by `path`'s extension), `<name>.nobg.png` beside it when `path` is left out; gives back what it wrote as a picture. Tries settings fast: the same picture and network again run no network (the mask is kept while the MCP server runs).",
            "inputSchema": {"type": "object", "properties": {
                "from": {"type": "string", "description": "The picture on disk"},
                "path": {"type": "string", "description": "Where to write it; <name>.nobg.png beside it by default"},
                "model": {"type": "string", "description": "The network's id (default: the first downloaded)"},
                "threshold": {"type": "integer", "minimum": 0, "maximum": 254},
                "binary": {"type": "boolean"},
                "sticker": {"type": "object", "description": "An outline around what's left", "properties": {"width": {"type": "number", "description": "Pixels (default 6)"}, "feather": {"type": "number", "description": "How far past it it fades (default 1.5)"}, "color": {"type": "string", "description": "#RRGGBB (default #ffffff)"}, "pad": {"type": "boolean", "description": "The picture made bigger by it (default true)"}}},
            }, "required": ["from"]},
        },
        {
            "name": "icon_sets",
            "description": "The icon sets a project's icons can use (the built-in classic and reforged, and its own: folders with a set.bni in [icons] source=): name, title, whether it's the project's, its parameters (name, default, values), its variants (name, path in the map with %name%), what's wrong in its file. An icon is a picture in the icons folder and a .bni of the same name beside it ([icon] set=..., the set's parameters); the variants a map names are made when looked up or built.",
            "inputSchema": {"type": "object", "properties": {"project": crate::source::project_schema()}},
        },
        {
            "name": "icon_preview",
            "description": "A picture made into icons by a set, as the image viewer's As Icon shows them: each variant (BTN, DISBTN, PASBTN ...) as a picture, with its path in the map. The set and its parameters: as given, else the picture's own .bni, else the project's [icons] set=.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The picture on disk (in the project's icons folder, or anywhere to try one)"},
                "set": {"type": "string"},
                "params": {"type": "object", "description": "The set's parameters: {\"grade\": \"rare\"}"},
            }, "required": ["path"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "image_edit" => edit(args),
        "image_grid_cut" => grid_cut(args),
        "rmbg_models" => models(),
        "mdx_frames" => frames(args),
        "rmbg_download" => download_tool(args),
        "image_rmbg" => rmbg(args),
        "icon_sets" => icon_sets(args),
        "icon_preview" => icon_preview(args),
        _ => return None,
    })
}

/// A picture on disk as RGBA (anything the viewer reads).
fn load(path: &str) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    wc3_server::icons::source_image(path, &bytes).map_err(|e| format!("{path}: {e}"))
}

/// `img` written to `path` in its extension's format.
fn write(img: &RgbaImage, path: &str, quality: u8) -> Result<usize, String> {
    let bytes = wc3_server::icons::encode(img, path, quality)?;
    if let Some(dir) = Path::new(path).parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, &bytes).map_err(|e| format!("{path}: {e}"))?;
    Ok(bytes.len())
}

/// A picture to look at: no bigger than 512 on a side.
fn shown(img: &RgbaImage) -> Value {
    let side = img.width().max(img.height());
    let img = if side > 512 { imageops::resize(img, (img.width() * 512 / side).max(1), (img.height() * 512 / side).max(1), imageops::FilterType::Triangle) } else { img.clone() };
    let png = wc3_editor::png::encode(img.width(), img.height(), img.as_raw());
    json!({"type": "image", "data": wc3_editor::png::base64(&png), "mimeType": "image/png"})
}

// --- image_edit ---

/// What's around the picture that's all alike (clear, else the corner's
/// colour): the rest's box.
fn trim_box(img: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let corner = *img.get_pixel(0, 0);
    let alike = |p: &blp::image::Rgba<u8>| if corner[3] == 0 { p[3] == 0 } else { (0..4).map(|i| p[i].abs_diff(corner[i]) as u32).sum::<u32>() <= 12 };
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    let mut any = false;
    for (x, y, p) in img.enumerate_pixels() {
        if alike(p) {
            continue;
        }
        any = true;
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    any.then_some((x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

fn edit_op(img: RgbaImage, op: &Value) -> Result<RgbaImage, String> {
    let n = |k: &str| op.get(k).and_then(Value::as_i64);
    let name = op.get("op").and_then(Value::as_str).ok_or("an operation without `op`")?;
    let (w, h) = img.dimensions();
    Ok(match name {
        "crop" => {
            let (x, y, cw, ch) = (n("x").unwrap_or(0), n("y").unwrap_or(0), n("width").ok_or("crop: `width`")?, n("height").ok_or("crop: `height`")?);
            if x < 0 || y < 0 || cw < 1 || ch < 1 || x + cw > w as i64 || y + ch > h as i64 {
                return Err(format!("crop: {x},{y} {cw}x{ch} isn't inside {w}x{h}"));
            }
            imageops::crop_imm(&img, x as u32, y as u32, cw as u32, ch as u32).to_image()
        }
        "trim" => match trim_box(&img) {
            Some((x, y, tw, th)) => imageops::crop_imm(&img, x, y, tw, th).to_image(),
            None => img,
        },
        "square" => {
            let side = w.max(h);
            let mut out = RgbaImage::new(side, side);
            imageops::replace(&mut out, &img, ((side - w) / 2) as i64, ((side - h) / 2) as i64);
            out
        }
        "rotate" => match n("turns").unwrap_or(1).rem_euclid(4) {
            1 => imageops::rotate90(&img),
            2 => imageops::rotate180(&img),
            3 => imageops::rotate270(&img),
            _ => img,
        },
        "flip" => match op.get("axis").and_then(Value::as_str).unwrap_or("x") {
            "x" => imageops::flip_horizontal(&img),
            "y" => imageops::flip_vertical(&img),
            a => return Err(format!("flip: axis {a:?}: x or y")),
        },
        "resize" => {
            let (nw, nh) = match (n("width"), n("height")) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) => (a, (a * h as i64 / w as i64).max(1)),
                (None, Some(b)) => ((b * w as i64 / h as i64).max(1), b),
                (None, None) => return Err("resize: `width` or `height`".into()),
            };
            if !(1..=8192).contains(&nw) || !(1..=8192).contains(&nh) {
                return Err("resize: a side is 1 to 8192".into());
            }
            imageops::resize(&img, nw as u32, nh as u32, imageops::FilterType::Lanczos3)
        }
        "pow2" => {
            let p = |v: u32| 1u32 << (v.max(1) as f64).log2().round() as u32;
            imageops::resize(&img, p(w), p(h), imageops::FilterType::Lanczos3)
        }
        other => return Err(format!("no operation {other:?}: crop, trim, square, rotate, flip, resize, pow2")),
    })
}

fn edit(args: &Value) -> Result<Value, String> {
    let from = crate::source::arg_str(args, "from")?;
    let to = args.get("path").and_then(Value::as_str).unwrap_or(from);
    let quality = args.get("quality").and_then(Value::as_u64).unwrap_or(90).clamp(1, 100) as u8;
    let mut img = load(from)?;
    let before = img.dimensions();
    for (i, op) in args.get("ops").and_then(Value::as_array).into_iter().flatten().enumerate() {
        img = edit_op(img, op).map_err(|e| format!("ops[{i}]: {e}"))?;
    }
    let size = write(&img, to, quality)?;
    Ok(json!({"mcp_content": [
        {"type": "text", "text": format!("{to}: {}x{} (was {}x{}), {size} bytes", img.width(), img.height(), before.0, before.1)},
        shown(&img),
    ]}))
}

// --- image_grid_cut ---

/** Is `p` like the background `bg`: clear when it is, else its colour. */
fn alike(p: &blp::image::Rgba<u8>, bg: &blp::image::Rgba<u8>) -> bool {
    if bg[3] == 0 { p[3] < 16 } else { (0..4).map(|i| p[i].abs_diff(bg[i]) as u32).sum::<u32>() <= 24 }
}

/// One side's grid guessed: the runs of something between lines all
/// background; the cell their pitch, first to last, the offset centring
/// what's in a cell (as the viewer's `guessGrid`).
fn guess_axis(img: &RgbaImage, cols: bool) -> (u32, u32) {
    let bg = *img.get_pixel(0, 0);
    let (size, across) = if cols { (img.width(), img.height()) } else { (img.height(), img.width()) };
    let empty = |n: u32| (0..across).all(|k| alike(if cols { img.get_pixel(n, k) } else { img.get_pixel(k, n) }, &bg));
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for n in 0..size {
        if empty(n) {
            continue;
        }
        match runs.last_mut() {
            Some(r) if r.1 == n => r.1 = n + 1,
            _ => runs.push((n, n + 1)),
        }
    }
    if runs.len() < 2 {
        return (0, size);
    }
    let most = |v: Vec<u32>| {
        let mut count = std::collections::BTreeMap::new();
        for x in v {
            *count.entry(x).or_insert(0u32) += 1;
        }
        count.into_iter().max_by_key(|&(x, n)| (n, x)).map(|(x, _)| x).unwrap_or(1)
    };
    // The pitch: the runs' first to last, evenly (a sheet's is often not
    // a whole number: 1024 for 5 is 204.8), rounded down.
    let cell = ((runs[runs.len() - 1].0 - runs[0].0) / (runs.len() as u32 - 1)).clamp(1, size);
    let length = most(runs.iter().map(|r| r.1 - r.0).collect()).min(cell);
    let mut offset = runs[0].0.saturating_sub((cell - length) / 2);
    // As many cells as runs, inside the picture: smaller when they don't
    // fit (the last a pixel short of the pitch the runs say).
    let count = runs.len() as u32;
    let cell = if count * cell > size { (size / count).max(1) } else { cell };
    if offset + count * cell > size {
        offset = size - count * cell;
    }
    (offset, cell)
}

fn grid_cut(args: &Value) -> Result<Value, String> {
    let from = crate::source::arg_str(args, "from")?;
    let img = load(from)?;
    let n = |k: &str| args.get(k).and_then(Value::as_u64).map(|v| v as u32);
    let (gx, gw) = guess_axis(&img, true);
    let (gy, gh) = guess_axis(&img, false);
    let (ox, cw, oy, ch) = (n("x_offset").unwrap_or(gx), n("cell_width").unwrap_or(gw).max(1), n("y_offset").unwrap_or(gy), n("cell_height").unwrap_or(gh).max(1));
    let format = args.get("format").and_then(Value::as_str).unwrap_or("png");
    let keep_empty = args.get("keep_empty").and_then(Value::as_bool).unwrap_or(false);
    let bg = *img.get_pixel(0, 0);
    let stem = Path::new(from).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = args.get("dir").and_then(Value::as_str).map(PathBuf::from).unwrap_or_else(|| Path::new(from).with_file_name(format!("{stem}_cells")));
    let dry = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let rows = if oy + ch <= img.height() { (img.height() - oy) / ch } else { 0 };
    let cols = if ox + cw <= img.width() { (img.width() - ox) / cw } else { 0 };
    let mut sheet = img.clone();
    let mut written = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let (x, y) = (ox + c * cw, oy + r * ch);
            let cell = imageops::crop_imm(&img, x, y, cw, ch).to_image();
            let empty = cell.pixels().all(|p| alike(p, &bg));
            // The grid drawn: the cell's edges, dim when it's empty.
            let line = if empty { blp::image::Rgba([128, 128, 128, 255]) } else { blp::image::Rgba([0, 160, 255, 255]) };
            for k in 0..cw {
                sheet.put_pixel(x + k, y, line);
                sheet.put_pixel(x + k, y + ch - 1, line);
            }
            for k in 0..ch {
                sheet.put_pixel(x, y + k, line);
                sheet.put_pixel(x + cw - 1, y + k, line);
            }
            if empty && !keep_empty || dry {
                continue;
            }
            let digits = |v: u32| v.to_string().len();
            let name = format!("{stem}_{:0rw$}_{:0cw2$}.{format}", r + 1, c + 1, rw = digits(rows), cw2 = digits(cols));
            let to = dir.join(&name);
            write(&cell, &to.to_string_lossy(), 90)?;
            written.push(name);
        }
    }
    Ok(json!({"mcp_content": [
        {"type": "text", "text": format!("{from}: {cols}x{rows} cells of {cw}x{ch} from {ox},{oy}{}; {}", if n("cell_width").is_none() || n("cell_height").is_none() { " (guessed)" } else { "" }, if dry { "nothing written (dry run)".to_string() } else { format!("{} written into {}", written.len(), dir.display()) })},
        shown(&sheet),
    ]}))
}

// --- background removal ---

/// Where the networks and ONNX Runtime are kept: `WC3_RMBG_HOME`, else the
/// WC3 extension's global storage of the first VS Code that has one (or
/// VS Code's, to download into).
pub fn rmbg_home() -> PathBuf {
    if let Some(h) = std::env::var_os("WC3_RMBG_HOME") {
        return PathBuf::from(h);
    }
    let base: Option<PathBuf> = if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    let base = base.unwrap_or_default();
    let candidates: Vec<PathBuf> = ["Code", "Code - Insiders", "Cursor", "VSCodium", "Windsurf"].iter().map(|app| base.join(app).join("User/globalStorage/warraft.wc3/rmbg")).collect();
    candidates.iter().find(|c| c.is_dir()).cloned().unwrap_or_else(|| candidates[0].clone())
}

/// The list of networks and runtimes: the extension's copy in the home
/// (its users' own networks with it), else the one built in.
fn catalog(home: &Path) -> Value {
    std::fs::read_to_string(home.join("catalog.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::from_str(include_str!("../../wc3-rs/extension/rmbg-models.json")).expect("the built-in list reads"))
}

/// This system's key in the list's runtimes.
fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        o => o,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        a => a,
    };
    format!("{os}-{arch}")
}

fn installed(home: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(home.join("installed.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn note(home: &Path, file: &Path, hash: &str) -> Result<(), String> {
    let mut now = installed(home);
    let rel = file.strip_prefix(home).unwrap_or(file).to_string_lossy().replace('\\', "/");
    now.insert(rel, json!(hash));
    std::fs::write(home.join("installed.json"), serde_json::to_string_pretty(&Value::Object(now)).unwrap_or_default()).map_err(|e| e.to_string())
}

fn is_installed(home: &Path, file: &Path, hash: &str) -> bool {
    let rel = file.strip_prefix(home).unwrap_or(file).to_string_lossy().replace('\\', "/");
    file.is_file() && installed(home).get(&rel).and_then(Value::as_str) == Some(hash)
}

fn model_file(home: &Path, m: &Value) -> PathBuf {
    match m.get("file").and_then(Value::as_str) {
        Some(f) => PathBuf::from(f),
        None => home.join("models").join(format!("{}.onnx", m["id"].as_str().unwrap_or(""))),
    }
}

/// `ready`, `update`, `missing`.
fn model_state(home: &Path, m: &Value) -> &'static str {
    let file = model_file(home, m);
    if m.get("file").is_some() {
        return if file.is_file() { "ready" } else { "missing" };
    }
    if !file.is_file() {
        "missing"
    } else if is_installed(home, &file, m["hash"].as_str().unwrap_or("")) {
        "ready"
    } else {
        "update"
    }
}

/// The runtime's library when it's there and the one the list names.
fn runtime_library(home: &Path, cat: &Value) -> Option<PathBuf> {
    let entry = cat["runtime"].get(platform())?;
    let dir = home.join("runtime").join(entry["version"].as_str()?);
    let lib = std::fs::read_dir(&dir).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| is_runtime_library(&n.to_string_lossy())))?;
    is_installed(home, &lib, entry["hash"].as_str()?).then_some(lib)
}

/// ONNX Runtime's library's name (not the Python module's).
fn is_runtime_library(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    (n.starts_with("libonnxruntime") || n.starts_with("onnxruntime")) && (n.ends_with(".dylib") || n.ends_with(".dll") || n.contains(".so")) && !n.contains("pybind") && !n.contains("providers")
}

fn models() -> Result<Value, String> {
    let home = rmbg_home();
    let cat = catalog(&home);
    let list: Vec<Value> = cat["models"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| json!({"id": m["id"], "title": m["title"], "about": m["about"], "size_mb": m["size"].as_u64().map(|s| s / 1_048_576), "state": model_state(&home, m), "preprocess": m["preprocess"]}))
        .collect();
    let runtime = cat["runtime"].get(platform()).map(|e| json!({"version": e["version"], "downloaded": runtime_library(&home, &cat).is_some()}));
    Ok(json!({"home": home, "runtime": runtime, "models": list}))
}

/// `url` into `file`, its `hash` (`md5:` / `sha256:`) checked.
fn download(url: &str, file: &Path, hash: &str) -> Result<(), String> {
    use std::io::{Read, Write};
    let (algo, want) = hash.split_once(':').ok_or("a hash without its kind")?;
    let resp = ureq::get(url).set("User-Agent", "wc3-mcp").call().map_err(|e| format!("{url}: {e}"))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let part = file.with_extension("part");
    let mut out = std::fs::File::create(&part).map_err(|e| format!("{}: {e}", part.display()))?;
    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; 1 << 20];
    let mut md5 = <md5::Md5 as md5::Digest>::new();
    let mut sha = <sha2::Sha256 as sha2::Digest>::new();
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("{url}: {e}"))?;
        if n == 0 {
            break;
        }
        md5::Digest::update(&mut md5, &buf[..n]);
        sha2::Digest::update(&mut sha, &buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    drop(out);
    let have: String = match algo {
        "md5" => md5::Digest::finalize(md5).iter().map(|b| format!("{b:02x}")).collect(),
        "sha256" => sha2::Digest::finalize(sha).iter().map(|b| format!("{b:02x}")).collect(),
        a => return Err(format!("a hash of kind {a}")),
    };
    if have != want {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{}: its {algo} is {have}, not {want}: not kept", file.display()));
    }
    std::fs::rename(&part, file).map_err(|e| e.to_string())
}

/// The entry of a zip whose name `wanted` says, unpacked.
fn unzip_one(zip: &[u8], wanted: impl Fn(&str) -> bool) -> Result<Option<(String, Vec<u8>)>, String> {
    use std::io::Read;
    let u16_at = |i: usize| zip.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("a damaged zip");
    let u32_at = |i: usize| zip.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("a damaged zip");
    let end = (0..zip.len().saturating_sub(21)).rev().find(|&i| zip[i..].starts_with(&[0x50, 0x4b, 0x05, 0x06])).ok_or("not a zip")?;
    let count = u16_at(end + 10)?;
    let mut at = u32_at(end + 16)?;
    for _ in 0..count {
        let (method, packed, name_len, extra, comment, local) = (u16_at(at + 10)?, u32_at(at + 20)?, u16_at(at + 28)?, u16_at(at + 30)?, u16_at(at + 32)?, u32_at(at + 42)?);
        let name = String::from_utf8_lossy(zip.get(at + 46..at + 46 + name_len).ok_or("a damaged zip")?).into_owned();
        at += 46 + name_len + extra + comment;
        if !wanted(&name) {
            continue;
        }
        let start = local + 30 + u16_at(local + 26)? + u16_at(local + 28)?;
        let body = zip.get(start..start + packed).ok_or("a damaged zip")?;
        let data = match method {
            0 => body.to_vec(),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(body).read_to_end(&mut out).map_err(|e| format!("{name}: {e}"))?;
                out
            }
            m => return Err(format!("{name}: packed by method {m}")),
        };
        return Ok(Some((name, data)));
    }
    Ok(None)
}

/// ONNX Runtime downloaded (when it isn't), its library.
fn ensure_runtime(home: &Path, cat: &Value) -> Result<PathBuf, String> {
    if let Some(lib) = runtime_library(home, cat) {
        return Ok(lib);
    }
    let entry = cat["runtime"].get(platform()).ok_or(format!("there's no ONNX Runtime for {}", platform()))?;
    let (version, url, hash) = (entry["version"].as_str().unwrap_or(""), entry["url"].as_str().unwrap_or(""), entry["hash"].as_str().unwrap_or(""));
    let wheel = home.join("runtime").join(format!("onnxruntime-{version}.whl"));
    download(url, &wheel, hash)?;
    let bytes = std::fs::read(&wheel).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&wheel);
    let (name, data) = unzip_one(&bytes, |n| n.starts_with("onnxruntime/capi/") && is_runtime_library(n.rsplit('/').next().unwrap_or("")))?.ok_or("the wheel has no ONNX Runtime library")?;
    let dir = home.join("runtime").join(version);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let lib = dir.join(name.rsplit('/').next().unwrap_or("libonnxruntime"));
    std::fs::write(&lib, data).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&lib, std::fs::Permissions::from_mode(0o755));
    }
    note(home, &lib, hash)?;
    Ok(lib)
}

fn find_model<'a>(cat: &'a Value, id: &str) -> Result<&'a Value, String> {
    let all = cat["models"].as_array().ok_or("no networks in the list")?;
    all.iter().find(|m| m["id"] == id).ok_or(format!("no network {id:?}: {}", all.iter().filter_map(|m| m["id"].as_str()).collect::<Vec<_>>().join(", ")))
}

fn download_tool(args: &Value) -> Result<Value, String> {
    let home = rmbg_home();
    let cat = catalog(&home);
    let id = crate::source::arg_str(args, "model")?;
    let m = find_model(&cat, id)?;
    let lib = ensure_runtime(&home, &cat)?;
    let file = model_file(&home, m);
    if m.get("file").is_some() {
        return Err(format!("{id} is the user's own network ({}): nothing to download", file.display()));
    }
    let again = args.get("again").and_then(Value::as_bool).unwrap_or(false);
    if again || model_state(&home, m) != "ready" {
        let hash = m["hash"].as_str().unwrap_or("");
        download(m["url"].as_str().unwrap_or(""), &file, hash)?;
        note(&home, &file, hash)?;
    }
    Ok(json!({"model": id, "file": file, "runtime": lib}))
}

/// What background removal keeps while the server runs: the runtime, the
/// networks opened, the last pictures' masks.
struct Rmbg {
    runtime: Option<rmbg_rs::Runtime>,
    models: std::collections::HashMap<PathBuf, rmbg_rs::Model>,
    masks: Vec<(PathBuf, String, RgbaImage, blp::image::GrayImage)>,
}

static RMBG: std::sync::Mutex<Option<Rmbg>> = std::sync::Mutex::new(None);

fn rmbg(args: &Value) -> Result<Value, String> {
    let from = crate::source::arg_str(args, "from")?;
    let home = rmbg_home();
    let cat = catalog(&home);
    let id = match args.get("model").and_then(Value::as_str) {
        Some(id) => id.to_string(),
        None => cat["models"].as_array().into_iter().flatten().find(|m| model_state(&home, m) == "ready").and_then(|m| m["id"].as_str()).map(str::to_string).ok_or("no network is downloaded: rmbg_download one (rmbg_models lists them)")?,
    };
    let m = find_model(&cat, &id)?;
    if model_state(&home, m) == "missing" {
        return Err(format!("{id} isn't downloaded: rmbg_download it"));
    }
    let lib = runtime_library(&home, &cat).ok_or("ONNX Runtime isn't downloaded: rmbg_download a network gets it")?;
    let pre = &cat["preprocess"][m["preprocess"].as_str().unwrap_or("")];
    let triple = |k: &str| -> Result<[f32; 3], String> {
        let v: Vec<f32> = pre[k].as_array().ok_or(format!("{id}: no preprocess"))?.iter().filter_map(Value::as_f64).map(|f| f as f32).collect();
        v.try_into().map_err(|_| format!("{id}: its preprocess' {k} isn't three numbers"))
    };
    let pre = rmbg_rs::Preprocess { size: pre["size"].as_u64().ok_or(format!("{id}: no preprocess"))? as u32, mean: triple("mean")?, std: triple("std")?, sigmoid: pre["sigmoid"].as_bool().unwrap_or(false) };
    let file = model_file(&home, m);
    let bytes = std::fs::read(from).map_err(|e| format!("{from}: {e}"))?;
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut h);
        format!("{from}:{:x}", h.finish())
    };
    let mut guard = RMBG.lock().map_err(|_| "background removal's lock is poisoned")?;
    let state = guard.get_or_insert_with(|| Rmbg { runtime: None, models: Default::default(), masks: Vec::new() });
    let started = std::time::Instant::now();
    let (picture, mask, ran) = match state.masks.iter().position(|(f, k, _, _)| *f == file && *k == key) {
        Some(i) => {
            let (_, _, p, m) = state.masks.remove(i);
            (p, m, false)
        }
        None => {
            let runtime = match state.runtime {
                Some(r) => r,
                None => *state.runtime.insert(rmbg_rs::Runtime::load(&lib)?),
            };
            if !state.models.contains_key(&file) {
                state.models.insert(file.clone(), rmbg_rs::Model::open(&runtime, &file)?);
            }
            let picture = wc3_server::icons::source_image(from, &bytes)?;
            let mask = state.models.get_mut(&file).expect("opened above").mask(&picture, &pre)?;
            (picture, mask, true)
        }
    };
    let ms = started.elapsed().as_millis();
    let how = rmbg_rs::Cutout { threshold: args.get("threshold").and_then(Value::as_u64).unwrap_or(0).min(254) as u8, binary: args.get("binary").and_then(Value::as_bool).unwrap_or(false) };
    let mut cut = rmbg_rs::cut(&picture, &mask, &how);
    if let Some(st) = args.get("sticker").filter(|v| v.is_object()) {
        let num = |k: &str, d: f64| st.get(k).and_then(Value::as_f64).unwrap_or(d).clamp(0.0, 256.0) as f32;
        let hex = st.get("color").and_then(Value::as_str).unwrap_or("#ffffff").trim_start_matches('#');
        let v = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6).ok_or("sticker: color is #RRGGBB")?;
        cut = rmbg_rs::outline(&cut, &rmbg_rs::Sticker { width: num("width", 6.0), feather: num("feather", 1.5), color: [(v >> 16) as u8, (v >> 8) as u8, v as u8], pad: st.get("pad").and_then(Value::as_bool).unwrap_or(true) });
    }
    state.masks.insert(0, (file, key, picture, mask));
    state.masks.truncate(4);
    drop(guard);
    let to = args.get("path").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| Path::new(from).with_extension("nobg.png").to_string_lossy().into_owned());
    let size = write(&cut, &to, 90)?;
    Ok(json!({"mcp_content": [
        {"type": "text", "text": format!("{to}: {}x{}, {size} bytes, by {id}{}", cut.width(), cut.height(), if ran { format!(" ({ms} ms)") } else { " (its mask kept: the network not run)".into() })},
        shown(&cut),
    ]}))
}

// --- mdx_frames: the extension's drawing, through its bridge ---

/// The WC3 extension's socket: `WC3_BRIDGE` (VS Code starting this
/// server says it), else the one its `bridge.json` names (beside the
/// networks' home, in its global storage).
fn bridge_address() -> Result<String, String> {
    if let Ok(a) = std::env::var("WC3_BRIDGE") {
        return Ok(a);
    }
    let file = rmbg_home().parent().map(|p| p.join("bridge.json")).ok_or("no extension storage")?;
    let text = std::fs::read_to_string(&file).map_err(|_| "the WC3 extension isn't running in VS Code (it draws the frames): open VS Code with it".to_string())?;
    serde_json::from_str::<Value>(&text).ok().and_then(|v| v["address"].as_str().map(str::to_string)).ok_or(format!("{}: no address", file.display()))
}

/// A request to the extension, its answer.
fn bridge(request: &Value) -> Result<Value, String> {
    use std::io::{BufRead, BufReader, Write};
    let address = bridge_address()?;
    let gone = |e: std::io::Error| format!("the WC3 extension doesn't answer ({address}: {e}): is VS Code with it open?");
    #[cfg(unix)]
    let stream = std::os::unix::net::UnixStream::connect(&address).map_err(gone)?;
    #[cfg(unix)]
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(900)));
    #[cfg(windows)]
    let stream = std::fs::OpenOptions::new().read(true).write(true).open(&address).map_err(gone)?;
    let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
    writer.write_all(format!("{request}\n").as_bytes()).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(|e| e.to_string())?;
    let answer: Value = serde_json::from_str(&line).map_err(|e| format!("the extension's answer: {e}"))?;
    match answer.get("error").and_then(Value::as_str) {
        Some(e) => Err(e.to_string()),
        None => Ok(answer),
    }
}

fn frames(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let abs = std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
    let mut request = args.clone();
    request["op"] = json!("frames");
    request["path"] = json!(abs);
    if let Some(out) = args.get("out").and_then(Value::as_str) {
        std::fs::create_dir_all(out).map_err(|e| format!("{out}: {e}"))?;
        request["out"] = json!(std::fs::canonicalize(out).map_err(|e| e.to_string())?);
    }
    let r = bridge(&request)?;
    let files: Vec<String> = r["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(str::to_string)).collect();
    let mut content = vec![json!({"type": "text", "text": format!("{} ({}): {}", r["sequence"].as_str().unwrap_or(""), r["options"], files.join(", "))})];
    // Its first frame, to look at.
    if let Some(first) = files.first().and_then(|f| std::fs::read(f).ok()) {
        let t = wc3_server::texture::decode(&first);
        if let Some(m) = t.mips.first().filter(|m| t.error.is_empty() && !m.rgba.is_empty()) {
            if let Some(img) = RgbaImage::from_raw(m.width, m.height, m.rgba.clone()) {
                content.push(shown(&img));
            }
        }
    }
    Ok(json!({"mcp_content": content}))
}

// --- icons ---

/// The project's `[icons]`: of `project` (its folder or a file in it), else
/// the one the server runs in.
fn icon_settings(args: &Value) -> wc3_server::project::Icons {
    let at = args.get("project").and_then(Value::as_str).map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    wc3_server::icons::settings_for(&at.join(wc3_server::project::MANIFEST))
}

fn icon_sets(args: &Value) -> Result<Value, String> {
    let icons = icon_settings(args);
    let sets: Vec<Value> = wc3_server::icons::sets(&icons.source)
        .iter()
        .map(|s| {
            json!({
                "name": s.name, "title": s.title, "own": matches!(s.origin, wc3_server::icons::Origin::Folder(_)),
                "params": s.params.iter().map(|p| json!({"name": p.name, "default": p.default, "values": p.values})).collect::<Vec<_>>(),
                "variants": s.variants.iter().map(|v| json!({"name": v.name, "path": v.path})).collect::<Vec<_>>(),
                "issues": s.issues.iter().map(|(l, m)| format!("line {l}: {m}")).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(json!({"source": icons.source, "default": icons.set, "quality": icons.quality, "sets": sets}))
}

fn icon_preview(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let picture = Path::new(path);
    // The settings as given, else the picture's own .bni.
    let settings = if args.get("set").is_some() || args.get("params").is_some() {
        let mut text = String::from("[icon]\n");
        if let Some(s) = args.get("set").and_then(Value::as_str) {
            text.push_str(&format!("set={s}\n"));
        }
        for (k, v) in args.get("params").and_then(Value::as_object).into_iter().flatten() {
            text.push_str(&format!("{k}={}\n", v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())));
        }
        text
    } else {
        std::fs::read_to_string(wc3_server::icons::settings_file(picture)).unwrap_or_default()
    };
    let p = wc3_server::icons::preview(picture, &bytes, &settings);
    if let Some(e) = p.get("error").and_then(Value::as_str) {
        return Err(format!("{path}: {e}"));
    }
    let wanted = p["set"].as_str().unwrap_or("");
    let set = p["sets"].as_array().into_iter().flatten().find(|s| s["name"] == wanted).ok_or(format!("no set {wanted:?} (icon_sets lists them)"))?;
    let mut content = vec![json!({"type": "text", "text": format!("{} by {} ({}){}", p["name"].as_str().unwrap_or(""), set["title"].as_str().unwrap_or(""), wanted, if p["inSource"].as_bool() == Some(true) { "" } else { "; not in the project's icons folder: no map gets it" })})];
    for v in set["variants"].as_array().into_iter().flatten() {
        match v["png"].as_str() {
            Some(url) => {
                content.push(json!({"type": "text", "text": format!("{}: {}", v["name"].as_str().unwrap_or(""), v["path"].as_str().unwrap_or(""))}));
                content.push(json!({"type": "image", "data": url.trim_start_matches("data:image/png;base64,"), "mimeType": "image/png"}));
            }
            None => content.push(json!({"type": "text", "text": format!("{}: {}", v["name"].as_str().unwrap_or(""), v["error"].as_str().unwrap_or(""))})),
        }
    }
    Ok(json!({"mcp_content": content}))
}

#[cfg(test)]
#[path = "image.test.rs"]
mod tests;
