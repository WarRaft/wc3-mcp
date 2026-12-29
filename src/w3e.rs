//! The terrain tools, on `w3e-rs`: `war3map.w3e`, a map's tilesets and,
//! for every point of its grid, height, water, texture, cliffs and flags.
//! A file is read from disk (`path`) or from inside a map (`path` inside
//! `archive`, `war3map.w3e` by default); changes are written to files on
//! disk.
//!
//! Points are addressed by column and row from the bottom left, (0, 0);
//! a point's world position is the offset plus 128 per step.

use serde_json::{Map, Value, json};
use w3e_rs::{Point, Terrain, Version, ZERO_HEIGHT};

/// The most points `w3e_points` gives at once.
const MAX_POINTS: u64 = 4096;

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    let path = json!({"type": "string", "description": "The terrain file: war3map.w3e on disk, or with `archive` its name inside (war3map.w3e when left out)"});
    let archive =
        json!({"type": "string", "description": "A map (.w3x, .w3m) to read the file from"});
    let region = json!({
        "x": {"type": "integer", "minimum": 0, "description": "The first column, from the left (0)"},
        "y": {"type": "integer", "minimum": 0, "description": "The first row, from the bottom (0)"},
        "width": {"type": "integer", "minimum": 1, "description": "Columns (default 1)"},
        "height": {"type": "integer", "minimum": 1, "description": "Rows (default 1)"},
    });
    let mut points_props = region.as_object().unwrap().clone();
    points_props.insert("path".into(), path.clone());
    points_props.insert("archive".into(), archive.clone());
    let mut set_props = region.as_object().unwrap().clone();
    set_props.insert(
        "path".into(),
        json!({"type": "string", "description": "The war3map.w3e on disk"}),
    );
    set_props.insert(
        "values".into(),
        json!({
            "type": "object",
            "additionalProperties": false,
            "description": "Fields to set on every point of the region",
            "properties": {
                "height": {"type": "integer", "minimum": 0, "maximum": 65535, "description": "Ground height as stored: 8192 is zero"},
                "water_height": {"type": "integer", "minimum": 0, "maximum": 16383},
                "edge": {"type": "boolean", "description": "Outside the camera bounds"},
                "texture": {"description": "Ground texture: an index into the ground list, or its rawcode (Ldrt), which must be in the list", "anyOf": [{"type": "integer", "minimum": 0}, {"type": "string"}]},
                "ramp": {"type": "boolean"},
                "blight": {"type": "boolean"},
                "water": {"type": "boolean", "description": "Water shows here"},
                "boundary": {"type": "boolean", "description": "Unwalkable, unbuildable boundary"},
                "ground_variation": {"type": "integer", "minimum": 0, "maximum": 31},
                "cliff_variation": {"type": "integer", "minimum": 0, "maximum": 7},
                "layer": {"type": "integer", "minimum": 0, "maximum": 15, "description": "Cliff level"},
                "cliff_texture": {"type": "integer", "minimum": 0, "maximum": 15, "description": "Index into the cliff list; 15 is none"},
            },
        }),
    );
    json!([
        {
            "name": "w3e_info",
            "description": "A map's terrain (war3map.w3e): version, base tileset, the ground and cliff textures with how many points use each, the grid's size, and its world bounds. With `game`, the tileset's and the textures' names from the game's files.",
            "inputSchema": {"type": "object", "properties": {
                "path": path,
                "archive": archive,
                "game": crate::source::game_schema(),
                "roots": crate::source::roots_schema(),
                "project": crate::source::project_schema(),
            }},
        },
        {
            "name": "w3e_image",
            "description": "A picture of a map's terrain from above (PNG, north up), as the World Editor's view draws it: each point in its ground texture's colour (with blight, and the cliffs' ground beside cliffs), lit by the slope, under its water by depth, darker on boundaries and past the camera bounds. Textures and the tileset's tables come through `game` and `roots` (by default the project's); a missing one is said. `show` marks the regions, the units, the bounds over it.",
            "inputSchema": {"type": "object", "properties": {
                "path": path,
                "archive": archive,
                "scale": {"type": "integer", "minimum": 1, "maximum": 16, "description": "Pixels per point (default: so that the picture is at least 512 pixels across, at most 4096)"},
                "show": {"type": "array", "items": {"type": "string", "enum": ["regions", "units", "bounds"]}, "description": "What to mark over it, from the map's files beside the terrain: the regions' outlines (war3map.w3r) in their colours, units and items (war3mapUnits.doo) a dot each in the owner's colour, the camera bounds (blue) and the playable area (yellow) (war3map.w3i)"},
                "game": crate::source::game_schema(),
                "roots": crate::source::roots_schema(),
                "project": crate::source::project_schema(),
            }},
        },
        {
            "name": "w3e_brush",
            "description": "Lays one of the World Editor's terrain brushes on a war3map.w3e on disk, as the editor's palette does (the same code): a circle (or `shape`) `size` cells (128 units) across around the point x, y (the game's units). Tools: raise, lower (most in the middle, `strength` layers), plateau (to the height at the point), smooth (toward the neighbours' average, `strength` 0-1), texture (the ground tile `texture`, added to the terrain's list if it isn't there), cliff_up, cliff_down (the cliff layer one up or down from the point's, in cliff texture `cliff`), water, dry. `steps` lays it that many times.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The war3map.w3e on disk"},
                "tool": {"type": "string", "enum": ["raise", "lower", "plateau", "smooth", "texture", "cliff_up", "cliff_down", "water", "dry", "noise", "ripple"]},
                "x": {"type": "number"}, "y": {"type": "number"},
                "size": {"type": "number", "minimum": 1, "description": "Across, in cells (default 4)"},
                "strength": {"type": "number", "minimum": 0, "description": "Layers a step (raise, lower), or 0-1 (smooth); default 0.25"},
                "texture": {"type": "string", "description": "The ground tile id (Lgrs)"},
                "cliff": {"type": "integer", "description": "The cliff texture: an index into the terrain's cliff list (-1 keeps each point's)"},
                "shape": {"type": "string", "enum": ["circle", "square", "diamond", "mask"], "description": "The brush's shape, size across (default circle); mask: drawn by cells (`mask`)"},
                "mask": {"type": "string", "description": "A drawn shape (shape mask): its rows, the north first, split by /, # a cell on (16 across at most), stretched over size; e.g. \"#..#/.##./.##./#..#\""},
                "variation": {"type": "integer", "description": "texture: the ground variation (0-17); cliff_up, cliff_down: the cliff variation (0-7); -1 or left out at random, as World Editor gives them"},
                "pull": {"type": "boolean", "description": "cliff_up, cliff_down: the corners around pulled to within two layers of the brush's, as World Editor does (default); false: only the brush's own change (the game has no cliff model for a step of three or more: a hole there)"},
                "again": {"type": "boolean", "description": "texture at random: a variation given where the texture is already too (default false, as World Editor: only where it's new)"},
                "steps": {"type": "integer", "minimum": 1, "maximum": 100},
            }, "required": ["path", "tool", "x", "y"]},
        },
        {
            "name": "w3e_tiles",
            "description": "The tile setter (World Editor's Modify Tileset), on a war3map.w3e on disk, as the editor's (the same code): the terrain's ground tiles set to `tiles` (ids of TerrainArt\\Terrain.slk, at most 16; 64 since 1.31), each old tile's points to the new tile `to[old]` (an index of `tiles`; by default the same tile, else the first), its tileset to `tileset`; the cliff types follow the tiles (CliffTypes.slk groundTile, at most 15). The tables come from the game's files and roots (`game`, `roots`, or the project's).",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The war3map.w3e on disk"},
                "tiles": {"type": "array", "items": {"type": "string"}},
                "to": {"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "For each tile the terrain has now, its new index in `tiles`"},
                "tileset": {"type": "string", "description": "The tileset's letter (L); default the terrain's"},
                "game": {"type": "array", "items": {"type": "string"}}, "roots": {"type": "array", "items": {"type": "string"}},
            }, "required": ["path", "tiles"]},
        },
        {
            "name": "map_resize",
            "description": "Resizes a project's map as the World Editor does (the same code): cells added (fewer than 0: taken off) on each side; the terrain, war3map.wpm, war3map.shd, war3map.w3i (the playable area kept, or set to `margins`), what's placed off it removed, regions cut, cameras looking off it removed; each file written where it came from. A map is 32 to 480 cells across and up.",
            "inputSchema": {"type": "object", "properties": {
                "project": {"type": "string", "description": "The project's folder (its wc3.bni)"},
                "left": {"type": "integer"}, "right": {"type": "integer"}, "bottom": {"type": "integer"}, "top": {"type": "integer"},
                "margins": {"type": "array", "items": {"type": "integer", "minimum": 0}, "minItems": 4, "maxItems": 4, "description": "The playable area's margins in cells: left, right, bottom, top"},
                "into": {"type": "string", "description": "A root of the project's map (as [map] root= names it, or its path) to write a file none of the roots has into; without it, such a file is an error that names them"},
            }, "required": ["project"]},
        },
        {
            "name": "map_derive",
            "description": "Makes again what World Editor makes on save from the rest of a project's map, after the terrain or what's placed changed (w3e_brush, w3e_tiles, w3e_set, doo_new, doo_set ...): war3map.wpm (the pathing: the ground's, the cliffs', the doodads' and buildings' pathing textures; made anew, so pathing painted by hand is lost: leave `pathing` out to keep it; kept as text, war3map.wpm.bni, it says what's painted, and that stays), war3mapMap.blp (the minimap's picture), war3map.mmp (its icons: gold mines, neutral buildings, start locations) and war3map.shd (the shadows of the terrain and of the doodads with `shadow`, cell for cell as World Editor's Calculate Shadows bakes them); the pathing written where it came from, the rest into the project's .generated (in its .gitignore: what's made of the map's files lives there alone; a build makes them anew). The original game draws war3map.shd, wc3-run its own shadows: a build leaves it out of a map that's wc3-run's alone (script=jvm; script=as without UjAPI). The same code as the wc3-rs editor's save.",
            "inputSchema": {"type": "object", "properties": {
                "project": {"type": "string", "description": "The project's folder (its wc3.bni)"},
                "what": {"type": "array", "items": {"type": "string", "enum": ["pathing", "minimap", "icons", "shadows"]}, "description": "What to make (default all of it)"},
                "into": {"type": "string", "description": "A root of the project's map (as [map] root= names it, or its path) to write a file none of the roots has into; without it, such a file is an error that names them"},
            }, "required": ["project"]},
        },
        {
            "name": "w3e_points",
            "description": "The terrain's points in a region (column x, row y from the bottom left; at most 4096 at once): world position, height (8192 is zero), water, ground texture, flags (ramp, blight, water, boundary, edge), variations, cliff level and texture.",
            "inputSchema": {"type": "object", "properties": points_props, "required": ["x", "y"]},
        },
        {
            "name": "w3e_set",
            "description": "Sets fields on every point of a region of a war3map.w3e on disk: height, water, texture, flags, cliff level ... Only the fields given change.",
            "inputSchema": {"type": "object", "properties": set_props, "required": ["path", "x", "y", "values"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these; an error is a message for
/// the model.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "w3e_info" => open(args).map(|t| {
            let names = crate::source::names(args);
            let mut out = info(&t);
            out["tileset_name"] = json!(names.tileset(t.tileset as char));
            for (key, table) in [("ground", &names.ground), ("cliffs", &names.cliffs)] {
                for entry in out[key].as_array_mut().into_iter().flatten() {
                    let code = entry["code"].as_str().unwrap_or_default().to_string();
                    entry["name"] = json!(table.get(&code));
                }
            }
            out
        }),
        "w3e_points" => open(args).and_then(|t| points(&t, args)),
        "w3e_image" => open(args).and_then(|t| image(&t, args)),
        "w3e_brush" => brush(args),
        "w3e_tiles" => tiles(args),
        "map_resize" => resize(args),
        "map_derive" => derive(args),
        "w3e_set" => set(args),
        _ => return None,
    })
}

/// The file at `args.path`, or `war3map.w3e` (or `args.path`) inside
/// `args.archive`.
fn open(args: &Value) -> Result<Terrain, String> {
    let archive = args.get("archive").and_then(Value::as_str);
    let path = match (args.get("path").and_then(Value::as_str), archive) {
        (Some(p), _) => p,
        (None, Some(_)) => "war3map.w3e",
        (None, None) => return Err("`path` is missing".into()),
    };
    let bytes = crate::source::read_map(args, path, archive)?;
    w3e_rs::parse(&bytes).map_err(|e| format!("{path}: {e}"))
}

fn brush(args: &Value) -> Result<Value, String> {
    use wc3_editor::edit::{Brush, Edits, Shape, Tool};
    let path = crate::source::arg_str(args, "path")?;
    let tool = match crate::source::arg_str(args, "tool")? {
        "raise" => Tool::Raise,
        "lower" => Tool::Lower,
        "plateau" => Tool::Plateau,
        "smooth" => Tool::Smooth,
        "texture" => Tool::Texture,
        "cliff_up" => Tool::CliffUp,
        "cliff_down" => Tool::CliffDown,
        "water" => Tool::Water,
        "dry" => Tool::Dry,
        "noise" => Tool::Noise,
        "ripple" => Tool::Ripple,
        other => return Err(format!("no tool {other}")),
    };
    let number = |k: &str| args.get(k).and_then(Value::as_f64).map(|v| v as f32);
    let (x, y) = (number("x").ok_or("`x` is missing")?, number("y").ok_or("`y` is missing")?);
    let texture = args.get("texture").and_then(Value::as_str);
    let texture = match texture {
        Some(t) => Some(w3e_rs::Rawcode::parse(t).ok_or(format!("{t} isn't a tile id"))?),
        None => None,
    };
    let brush = Brush {
        tool,
        size: number("size").unwrap_or(4.0),
        strength: number("strength").unwrap_or(0.25),
        texture,
        cliff: args.get("cliff").and_then(Value::as_i64).unwrap_or(-1) as i32,
        flags: 0,
        variation: args.get("variation").and_then(Value::as_i64).unwrap_or(-1) as i32,
        pull: args.get("pull").and_then(Value::as_bool).unwrap_or(true),
        again: args.get("again").and_then(Value::as_bool).unwrap_or(false),
        shape: match args.get("shape").and_then(Value::as_str) {
            Some("square") => Shape::Square,
            Some("diamond") => Shape::Diamond,
            Some("mask") => Shape::Mask,
            None | Some("circle") => Shape::Circle,
            Some(s) => return Err(format!("no shape {s:?}: circle, square, diamond, mask")),
        },
        mask: mask_rows(args)?,
    };
    let mut t = w3e_rs::parse(&crate::source::read_map(args, path, None)?).map_err(|e| format!("{path}: {e}"))?;
    let (cx, cy) = ((x - t.offset_x) / w3e_rs::CELL, (y - t.offset_y) / w3e_rs::CELL);
    if cx < 0.0 || cy < 0.0 || cx > t.width as f32 - 1.0 || cy > t.height as f32 - 1.0 {
        return Err(format!("({x}, {y}) is off the terrain"));
    }
    let mut edits = Edits::default();
    let steps = args.get("steps").and_then(Value::as_u64).unwrap_or(1).clamp(1, 100);
    for i in 0..steps {
        edits.apply(&mut t, cx, cy, &brush, i == 0)?;
    }
    crate::source::write_map(args, path, false, &t.to_bytes().map_err(|e| format!("nothing written: {e}"))?)?;
    Ok(json!({"written": path, "point": [cx, cy], "steps": steps, "ground": t.ground.iter().map(|g| g.to_string()).collect::<Vec<_>>()}))
}

fn tiles(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let ids: Vec<String> = args.get("tiles").and_then(Value::as_array).ok_or("`tiles` is missing")?.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
    let mut t = w3e_rs::parse(&crate::source::read_map(args, path, None)?).map_err(|e| format!("{path}: {e}"))?;
    let to: Vec<u8> = match args.get("to").and_then(Value::as_array) {
        Some(l) => l.iter().map(|v| v.as_u64().unwrap_or(0) as u8).collect(),
        None => t.ground.iter().map(|g| ids.iter().position(|i| *i == g.to_string()).unwrap_or(0) as u8).collect(),
    };
    let letter = args.get("tileset").and_then(Value::as_str).and_then(|l| l.bytes().next()).unwrap_or(t.tileset);
    let lookup = crate::source::lookup(args);
    if lookup.is_empty() {
        return Err(format!("No tables to check the tiles with: {}", crate::source::layers_named(args)));
    }
    let (game, _) = lookup.open();
    let tileset = wc3_editor::tileset::Tileset::load(&game, letter as char);
    wc3_editor::tiles::set(&mut t, &tileset, &ids, &to, letter)?;
    crate::source::write_map(args, path, false, &t.to_bytes().map_err(|e| format!("nothing written: {e}"))?)?;
    Ok(json!({"written": path, "ground": t.ground.iter().map(|g| g.to_string()).collect::<Vec<_>>(), "cliffs": t.cliffs.iter().map(|c| c.to_string()).collect::<Vec<_>>(), "tileset": (t.tileset as char).to_string()}))
}

fn resize(args: &Value) -> Result<Value, String> {
    use wc3_editor::protocol::ServerMsg;
    let root = std::path::PathBuf::from(crate::source::arg_str(args, "project")?);
    let side = |k: &str| args.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
    let sides = wc3_editor::resize::Sides { left: side("left"), right: side("right"), bottom: side("bottom"), top: side("top") };
    let margins = match args.get("margins").and_then(Value::as_array) {
        Some(m) if m.len() == 4 => Some([0, 1, 2, 3].map(|i| m[i].as_i64().unwrap_or(0) as i32)),
        Some(_) => return Err("`margins` is four numbers: left, right, bottom, top".into()),
        None => None,
    };
    let mut s = wc3_editor::session::Session::open(&root)?;
    s.draw();
    s.save_into = into(args, &root)?;
    let state = |msgs: Vec<ServerMsg>| msgs.into_iter().rev().find_map(|m| if let ServerMsg::State(st) = m { Some(st) } else { None }).unwrap_or_default();
    let done = state(s.resize(sides, margins));
    if !done.dirty {
        return Err(done.message);
    }
    let saved = state(s.save());
    if saved.dirty {
        return Err(saved.message);
    }
    Ok(json!({"resized": done.message, "saved": saved.message, "width": s.terrain.width - 1, "height": s.terrain.height - 1, "margins": s.info.as_ref().map(|i| i.camera_complements)}))
}

/// `into`: one of the project's roots (by its path, or as `[map] root=`
/// writes it, against the project's folder), where a file none of the
/// roots has is written.
fn into(args: &Value, project: &std::path::Path) -> Result<Option<std::path::PathBuf>, String> {
    let Some(given) = args.get("into").and_then(Value::as_str).filter(|s| !s.is_empty()) else { return Ok(None) };
    let manifest = project.join(wc3_server::project::MANIFEST);
    let (p, _) = wc3_server::project::load(project, &std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?);
    let root = wc3_server::project::resolve(project, given);
    if !p.roots.contains(&root) {
        return Err(format!("`into` {given}: not a root of the map ({})", p.roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ")));
    }
    Ok(Some(root))
}

/// What `map_derive` makes.
const WHAT: [&str; 4] = ["pathing", "minimap", "icons", "shadows"];

fn derive(args: &Value) -> Result<Value, String> {
    let root = std::path::PathBuf::from(crate::source::arg_str(args, "project")?);
    let what: Vec<&str> = match args.get("what").and_then(Value::as_array) {
        Some(l) => l.iter().filter_map(Value::as_str).collect(),
        None => WHAT.to_vec(),
    };
    if let Some(w) = what.iter().find(|w| !WHAT.contains(w)) {
        return Err(format!("`what` {w:?}: pathing, minimap, icons or shadows"));
    }
    let mut s = wc3_editor::session::Session::open(&root)?;
    s.draw();
    s.save_into = into(args, &root)?;
    let has = |w: &str| what.contains(&w);
    let written = s.derive(has("pathing"), has("minimap"), has("icons"), has("shadows"))?;
    Ok(json!({"written": written}))
}

/// The longest side `w3e_image` draws, in pixels.
const MAX_SIDE: u32 = 4096;

fn image(t: &Terrain, args: &Value) -> Result<Value, String> {
    let lookup = crate::source::lookup(args);
    if lookup.is_empty() {
        return Err(format!("No textures to draw it with: {}", crate::source::layers_named(args)));
    }
    let side = t.width.max(t.height).max(1);
    let scale = match args.get("scale").and_then(Value::as_u64) {
        Some(s) => s.clamp(1, 16) as u32,
        None => 512u32.div_ceil(side).clamp(1, (MAX_SIDE / side).max(1)),
    };
    if side * scale > MAX_SIDE {
        return Err(format!("{} pixels across is too big: at most {MAX_SIDE}", side * scale));
    }
    let (game, errors) = lookup.open();
    let mut p = wc3_editor::picture::picture(&game, t, scale);
    let shown = |what: &str| args.get("show").and_then(Value::as_array).is_some_and(|l| l.iter().any(|v| v.as_str() == Some(what)));
    let marks = wc3_editor::picture::Marks { regions: shown("regions"), units: shown("units"), bounds: shown("bounds") };
    if marks != wc3_editor::picture::Marks::default() {
        wc3_editor::picture::mark(&game, t, &mut p, scale, marks);
    }
    let png = wc3_editor::png::encode(p.width, p.height, &p.rgba);
    let mut text = format!(
        "Terrain, {}x{} points, north up, {scale} pixels per point ({}x{}).",
        t.width, t.height, p.width, p.height
    );
    for note in errors.iter().chain(&p.notes) {
        text += &format!("\n{note}");
    }
    Ok(json!({"mcp_content": [
        {"type": "text", "text": text},
        {"type": "image", "data": wc3_editor::png::base64(&png), "mimeType": "image/png"},
    ]}))
}

fn info(t: &Terrain) -> Value {
    let ground = t.texture_usage();
    let cliffs = t.cliff_usage();
    let list = |codes: &[w3e_rs::Rawcode], used: &[usize]| -> Vec<Value> {
        codes
            .iter()
            .enumerate()
            .map(|(i, c)| json!({"index": i, "code": c.to_string(), "points": used.get(i).copied().unwrap_or(0)}))
            .collect()
    };
    let (right, top) = t.world(t.width.saturating_sub(1), t.height.saturating_sub(1));
    json!({
        "version": t.version,
        "tileset": (t.tileset as char).to_string(),
        "custom_tilesets": t.custom_tilesets,
        "ground": list(&t.ground, &ground),
        "cliffs": list(&t.cliffs, &cliffs),
        "width": t.width,
        "height": t.height,
        "bounds": {"left": t.offset_x, "bottom": t.offset_y, "right": right, "top": top},
    })
}

/// The region `args` names, checked against the grid.
fn region(t: &Terrain, args: &Value) -> Result<(u32, u32, u32, u32), String> {
    let get = |k: &str, default: Option<u64>| {
        args.get(k)
            .and_then(Value::as_u64)
            .or(default)
            .ok_or(format!("`{k}` is missing"))
    };
    let (x, y) = (get("x", None)?, get("y", None)?);
    let (w, h) = (
        get("width", Some(1))?.max(1),
        get("height", Some(1))?.max(1),
    );
    if x + w > t.width as u64 || y + h > t.height as u64 {
        return Err(format!(
            "columns {x}..{} and rows {y}..{} don't fit the {}x{} grid",
            x + w,
            y + h,
            t.width,
            t.height
        ));
    }
    Ok((x as u32, y as u32, w as u32, h as u32))
}

fn point_json(t: &Terrain, v: Version, x: u32, y: u32, p: &Point) -> Value {
    let (wx, wy) = t.world(x, y);
    let texture = p.texture(v);
    json!({
        "x": x, "y": y, "world_x": wx, "world_y": wy,
        "height": p.height,
        "height_from_zero": p.height as i32 - ZERO_HEIGHT as i32,
        "water_height": p.water_height(),
        "edge": p.edge(),
        "texture": texture,
        "texture_code": t.ground.get(texture as usize).map(ToString::to_string),
        "ramp": p.ramp(v),
        "blight": p.blight(v),
        "water": p.has_water(v),
        "boundary": p.boundary(v),
        "ground_variation": p.ground_variation(),
        "cliff_variation": p.cliff_variation(),
        "layer": p.layer_height(),
        "cliff_texture": p.cliff_texture(),
    })
}

fn points(t: &Terrain, args: &Value) -> Result<Value, String> {
    let (x0, y0, w, h) = region(t, args)?;
    if w as u64 * h as u64 > MAX_POINTS {
        return Err(format!(
            "{} points: ask for {MAX_POINTS} at most",
            w as u64 * h as u64
        ));
    }
    let v = t.flags_version();
    let mut out = Vec::new();
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            out.push(point_json(t, v, x, y, t.point(x, y).expect("in the grid")));
        }
    }
    Ok(json!({"points": out}))
}

/// Applies `values` to `p`; checked first by [`check`].
fn apply(p: &mut Point, v: Version, values: &Map<String, Value>, texture: Option<u16>) {
    for (key, value) in values {
        let n = value.as_u64().unwrap_or(0);
        let on = value.as_bool().unwrap_or(false);
        match key.as_str() {
            "height" => p.height = n as u16,
            "water_height" => p.set_water_height(n as u16),
            "edge" => p.set_edge(on),
            "texture" => p.set_texture(v, texture.expect("checked")),
            "ramp" => p.set_ramp(v, on),
            "blight" => p.set_blight(v, on),
            "water" => p.set_has_water(v, on),
            "boundary" => p.set_boundary(v, on),
            "ground_variation" => p.set_ground_variation(n as u8),
            "cliff_variation" => p.set_cliff_variation(n as u8),
            "layer" => p.set_layer_height(n as u8),
            "cliff_texture" => p.set_cliff_texture(n as u8),
            _ => {}
        }
    }
}

/// Checks `values` against the file; the ground texture's index, when
/// it's given.
fn check(t: &Terrain, values: &Map<String, Value>) -> Result<Option<u16>, String> {
    let limits: [(&str, u64); 6] = [
        ("height", 65535),
        ("water_height", 16383),
        ("ground_variation", 31),
        ("cliff_variation", 7),
        ("layer", 15),
        ("cliff_texture", 15),
    ];
    let texture_max = if t.version >= 12 { 63 } else { 15 };
    let mut texture = None;
    for (key, value) in values {
        match key.as_str() {
            "edge" | "ramp" | "blight" | "water" | "boundary" => {
                value.as_bool().ok_or(format!("`{key}` is true or false"))?;
            }
            "texture" => {
                let index = match value {
                    Value::String(code) => t
                        .ground
                        .iter()
                        .position(|c| c.to_string() == *code)
                        .ok_or(format!(
                            "{code} isn't one of the ground textures: {}",
                            codes(&t.ground)
                        ))? as u64,
                    _ => value.as_u64().ok_or("`texture` is an index or a rawcode")?,
                };
                if index >= t.ground.len() as u64 || index > texture_max {
                    return Err(format!(
                        "texture {index}: the ground list has {} ({})",
                        t.ground.len(),
                        codes(&t.ground)
                    ));
                }
                texture = Some(index as u16);
            }
            _ => {
                let max = limits
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, m)| *m)
                    .ok_or(format!("no field `{key}`"))?;
                let n = value.as_u64().ok_or(format!("`{key}` is a whole number"))?;
                if n > max {
                    return Err(format!("`{key}` is at most {max}"));
                }
                if key == "cliff_texture" && n != 15 && n >= t.cliffs.len() as u64 {
                    return Err(format!(
                        "cliff texture {n}: the cliff list has {} ({}); 15 is none",
                        t.cliffs.len(),
                        codes(&t.cliffs)
                    ));
                }
            }
        }
    }
    Ok(texture)
}

fn codes(list: &[w3e_rs::Rawcode]) -> String {
    list.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn set(args: &Value) -> Result<Value, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or("`path` is missing")?;
    let values = args
        .get("values")
        .and_then(Value::as_object)
        .ok_or("`values` is an object")?;
    let bytes = crate::source::read_map(args, path, None)?;
    let mut t = w3e_rs::parse(&bytes).map_err(|e| format!("{path}: {e}"))?;
    let (x0, y0, w, h) = region(&t, args)?;
    let texture = check(&t, values)?;
    let v = t.flags_version();
    let mut changed = 0;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let p = t.point_mut(x, y).expect("in the grid");
            let before = *p;
            apply(p, v, values, texture);
            changed += usize::from(*p != before);
        }
    }
    if changed > 0 {
        let out = t.to_bytes().map_err(|e| format!("{path}: {e}"))?;
        crate::source::write_map(args, path, false, &out)?;
    }
    Ok(json!({"points": w as u64 * h as u64, "changed": changed}))
}

#[cfg(test)]
#[path = "w3e.test.rs"]
mod tests;

/// A drawn shape (`shape` mask): `mask`'s rows, the north first, `#` a
/// cell on (a string of them split by `/`); as the editor keeps them (rows
/// from the south, square).
fn mask_rows(args: &Value) -> Result<Vec<u8>, String> {
    let rows: Vec<String> = match args.get("mask") {
        None => return Ok(Vec::new()),
        Some(Value::String(t)) => t.split('/').map(str::to_string).collect(),
        Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        Some(_) => return Err("`mask`: rows of text, # a cell on".into()),
    };
    let n = rows.len().max(rows.iter().map(|r| r.chars().count()).max().unwrap_or(0));
    if n == 0 || n > wc3_editor::edit::MASK_MAX {
        return Err(format!("`mask`: 1 to {} cells across", wc3_editor::edit::MASK_MAX));
    }
    let mut cells = vec![0u8; n * n];
    for (k, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            cells[(n - 1 - k) * n + x] = u8::from(ch == '#');
        }
    }
    Ok(cells)
}
