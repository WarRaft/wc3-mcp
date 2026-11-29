//! The model tools, on `mdx-rs`: what's in a `.mdx`, and its text form
//! (MDL). A model is read from
//! disk (`path`), from inside an archive or a map (`path` inside
//! `archive`), or, when neither has it, through the game's folders and
//! the map's roots (`game`, `roots`, by default the project's), the way
//! the game finds it (`Units\Human\Footman\Footman.mdx`).

use serde_json::{Value, json};

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([{
        "name": "mdx_info",
        "description": "What's in a model (.mdx, or its text form .mdl): version, name, extent; its geosets (vertices, triangles, material, texture coordinate sets, extent), materials and their layers (filter mode, texture, alpha), textures (path, or the game's replaceable one by id: 1 team colour, 2 team glow, 11 cliff ...), sequences (name, frames, looping), its skeleton (bones and helpers: parent, the tracks that move each), its particle emitters (texture, rate, life, speed), its lights (the day and night models' sun), its ribbons, and its other chunks with their sizes. Read from disk, from inside an archive or map, or through the game's files.",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The model: a .mdx (or .mdl) on disk, its name inside `archive`, or its name in the game's files (Units\\Human\\Footman\\Footman.mdx)"},
            "archive": {"type": "string", "description": "An MPQ archive or a map (.mpq, .w3x, .w3m) to read `path` from"},
            "game": crate::source::game_schema(),
            "roots": crate::source::roots_schema(),
            "project": crate::source::project_schema(),
        }, "required": ["path"]},
    }, {
        "name": "mdx_text",
        "description": "A model as its text form, MDL (what the game's tools write and read): every chunk and field, the tracks' keys; written so it reads back into the same bytes. Long: `offset` and `limit` take lines of it (`lines` says how many there are). Read as mdx_info reads a model (a .mdx not found: the .mdl of its name, as Reforged).",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The model, as for mdx_info"},
            "archive": {"type": "string", "description": "An MPQ archive or a map (.mpq, .w3x, .w3m) to read `path` from"},
            "game": crate::source::game_schema(),
            "roots": crate::source::roots_schema(),
            "project": crate::source::project_schema(),
            "offset": {"type": "integer", "minimum": 0, "description": "The first line (from 0; default 0)"},
            "limit": {"type": "integer", "minimum": 1, "description": "Lines at most (default 2000)"},
        }, "required": ["path"]},
    }, {
        "name": "mdx_edit",
        "description": "Edits a model as Retera's Model Studio does, one operation after another, each checked (one that can't be done stops it, nothing written); what refers to what's changed is kept right (a geoset deleted: its geoset animations, the bones' geosets after it; an animation deleted: the geosets' extents of it). Operations (`op` and its fields, the others left as they are): set_model {name, blend_time}; set_texture {index, path, replaceable_id, wrap_width, wrap_height}; set_material {index, priority_plane}; set_layer {material, layer, filter_mode (0-6 or None, Transparent, Blend, Additive, AddAlpha, Modulate, Modulate2x), texture, alpha, unshaded, two_sided}; set_sequence {index, name, start, end, move_speed, rarity, looping}; delete_sequence {index}; rename_node {name, to} (a bone, helper, emitter, light, ribbon); delete_geoset {index}; scale {factor} (vertices, pivots, extents, translation keys); translate {by: [x, y, z]}; recalculate_extents {} (each geoset's box of its vertices, the model's and its animations' of them all); the animation keys of a node (bone, helper ... by its name), `track` translation, rotation or scaling: set_key {node, track, frame, value, in_tan, out_tan} (a key set or added in frame order; the track made, linear, when the node hasn't one; value [x, y, z], a rotation's [x, y, z] Euler degrees or [x, y, z, w] a quaternion; Hermite and Bezier keys without tangents get the value's), delete_key {node, track, frame}, set_track {node, track, interpolation (DontInterp, Linear, Hermite, Bezier or 0-3), global_sequence (-1 none)}, delete_track {node, track}; the skeleton: add_bone {name, parent, pivot: [x, y, z]} (the next object id; a bone with no keys yet), set_parent {node, parent} (none: at the top; no loops), set_pivot {node, pivot}, rig {geoset, vertices: \"all\" | [indices] | {min: [x, y, z], max: [x, y, z]} | {of: a bone's name}, bones: [names] or [{name, weight}]} (the vertices go with those bones, bones or helpers: their matrix group found or added, the groups no vertex has any longer taken out; a Reforged model's skin too, 4 bones at most, the weights shared out of 255); from another model of the same version (`from`: a path as `path` is, in `from_archive` or the game's files), as Retera's ImportPanel: import_geoset {from, geoset, bones: \"by_name\" (default) | \"add_missing\" (the bones it hasn't added, without keys, under their parents) | {to: a bone} (every vertex to it)} (a new material, its textures found by path or added; its visibility not imported), import_sequence {from, sequence (index or name), name, start} (the animation after this model's last, or at start; the keys of the nodes of the same names moved there, keys at its ends added where it had none; the nodes this model hasn't said); split_geoset {geoset, vertices} (the triangles all of whose vertices are picked into a geoset of their own, its visibility copied); add_team_color {geoset, vertices} (team colour under the geoset, or under those triangles split off first: a material of its own, its first layer team colour, the old one blended over it; classic and SD models); flip_normals {geoset (default every one), faces (the triangles' winding too)}; recalculate_normals {geoset, angle (default 45)} (from the triangles; shared across seams by triangles turning less than angle degrees). Frames are the model's (an animation's interval, mdx_info). Indices as mdx_info gives them, from 0. Written to `to`, else back to `path` (a file on disk); as MDL when the file is .mdl, else MDX. A model in an archive or the game's files needs `to` (then mpq_add puts it in a map). For what these don't cover, mdx_write takes MDL text.",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The model, as for mdx_info"},
            "archive": {"type": "string", "description": "An MPQ archive or a map to read `path` from"},
            "game": crate::source::game_schema(),
            "roots": crate::source::roots_schema(),
            "project": crate::source::project_schema(),
            "ops": {"type": "array", "items": {"type": "object"}, "description": "The operations, in order: {\"op\": \"set_layer\", \"material\": 0, \"layer\": 0, \"filter_mode\": \"Blend\"} ..."},
            "to": {"type": "string", "description": "Where to write the model (.mdx or .mdl); default `path`"},
        }, "required": ["path", "ops"]},
    }, {
        "name": "mdx_write",
        "description": "Writes a model from its text form, MDL (as mdx_text gives it): the whole text, or (`from_line`, `to_line`) lines of the model's text now replaced by `text` (lines as mdx_text numbers them, from 0; `to_line` not included), so a long model's part is changed without sending all of it. The text is read as the game's tools read MDL; an error says its line, and nothing is written. Written to `to`, else back to `path`; MDL when the file is .mdl, else MDX.",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The model: a file to write (and, with from_line, the model whose lines are replaced, read as for mdx_info)"},
            "archive": {"type": "string", "description": "An MPQ archive or a map to read `path` from (with from_line)"},
            "game": crate::source::game_schema(),
            "roots": crate::source::roots_schema(),
            "project": crate::source::project_schema(),
            "text": {"type": "string", "description": "MDL: the whole model, or the lines that replace from_line..to_line"},
            "from_line": {"type": "integer", "minimum": 0, "description": "The first line replaced"},
            "to_line": {"type": "integer", "minimum": 0, "description": "The line after the last replaced (default from_line: an insertion)"},
            "to": {"type": "string", "description": "Where to write the model (.mdx or .mdl); default `path`"},
        }, "required": ["path", "text"]},
    }])
}

/// Runs the tool `name`, if it's this one.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    match name {
        "mdx_info" => Some(info(args)),
        "mdx_text" => Some(text(args)),
        "mdx_edit" => Some(edit(args)),
        "mdx_write" => Some(write(args)),
        _ => None,
    }
}

fn text(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
    let text = mdx_rs::mdl::to_mdl(&m).map_err(|e| format!("{path}: {e}"))?;
    let lines: Vec<&str> = parser_rs::lines::lines(&text).collect();
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(2000) as usize;
    let part = lines.iter().skip(offset).take(limit).copied().collect::<Vec<_>>().join("\n");
    Ok(json!({"lines": lines.len(), "offset": offset, "text": part}))
}

/// Where a changed model goes: `to`, else `path` when it's a file of its
/// own on disk.
fn target(args: &Value) -> Result<std::path::PathBuf, String> {
    if let Some(to) = args.get("to").and_then(Value::as_str) {
        return Ok(to.into());
    }
    let path = crate::source::arg_str(args, "path")?;
    if args.get("archive").is_some() || !std::path::Path::new(path).is_file() {
        return Err(format!("{path} isn't a file on disk: say where to write it (`to`)"));
    }
    Ok(path.into())
}

/// Writes `m` to `to`: MDL for a .mdl, MDX else.
fn save(m: &mdx_rs::Model, to: &std::path::Path) -> Result<usize, String> {
    let mdl = to.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdl"));
    let bytes = if mdl { mdx_rs::mdl::to_mdl(m)?.into_bytes() } else { m.to_bytes().map_err(|e| e.to_string())? };
    std::fs::write(to, &bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(bytes.len())
}

fn number(o: &Value, key: &str) -> Result<Option<f64>, String> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().map(Some).ok_or(format!("`{key}`: a number")),
    }
}

fn index(o: &Value, key: &str) -> Result<Option<u32>, String> {
    match number(o, key)? {
        Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= u32::MAX as f64 => Ok(Some(n as u32)),
        Some(n) => Err(format!("`{key}`: {n} isn't a whole number from 0")),
        None => Ok(None),
    }
}

fn need(o: &Value, key: &str) -> Result<usize, String> {
    index(o, key)?.map(|n| n as usize).ok_or(format!("`{key}` is needed"))
}

fn flag(o: &Value, key: &str) -> Result<Option<bool>, String> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_bool().map(Some).ok_or(format!("`{key}`: true or false")),
    }
}

fn string(o: &Value, key: &str) -> Result<Option<String>, String> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_str().map(|s| Some(s.to_string())).ok_or(format!("`{key}`: a string")),
    }
}

fn point(o: &Value, key: &str) -> Result<Option<[f32; 3]>, String> {
    match numbers(o, key)? {
        None => Ok(None),
        Some(v) => <[f32; 3]>::try_from(v.as_slice()).map(Some).map_err(|_| format!("`{key}`: [x, y, z]")),
    }
}

/// `vertices`: "all", [indices], {"min": [..], "max": [..]} or {"of": "Bone"}.
fn vertices(o: &Value) -> Result<mdx_rs::edit::Vertices, String> {
    use mdx_rs::edit::Vertices;
    let why = "`vertices`: \"all\", a list of indices, {\"min\": [x, y, z], \"max\": [x, y, z]} or {\"of\": a bone's name}";
    Ok(match o.get("vertices") {
        None => return Err(why.into()),
        Some(Value::String(s)) if s == "all" => Vertices::All,
        Some(Value::Array(a)) => Vertices::Indices(a.iter().map(|v| v.as_u64().map(|n| n as usize).ok_or(why)).collect::<Result<_, _>>()?),
        Some(v @ Value::Object(m)) if m.contains_key("of") => Vertices::Of(string(v, "of")?.ok_or(why)?),
        Some(v @ Value::Object(_)) => Vertices::Box { min: point(v, "min")?.ok_or(why)?, max: point(v, "max")?.ok_or(why)? },
        Some(_) => return Err(why.into()),
    })
}

/// `bones`: names, or {"name", "weight"} each.
fn rig_bones(o: &Value) -> Result<Vec<(String, Option<f32>)>, String> {
    let why = "`bones`: a list of names, or of {\"name\": ..., \"weight\": ...}";
    o.get("bones")
        .and_then(Value::as_array)
        .ok_or(why)?
        .iter()
        .map(|b| match b {
            Value::String(s) => Ok((s.clone(), None)),
            Value::Object(_) => Ok((string(b, "name")?.ok_or(why)?, number(b, "weight")?.map(|w| w as f32))),
            _ => Err(why.to_string()),
        })
        .collect()
}

fn track(o: &Value) -> Result<mdx_rs::edit::TrackKind, String> {
    let t = string(o, "track")?.ok_or("`track` is needed: translation, rotation or scaling")?;
    mdx_rs::edit::TrackKind::from_name(&t).ok_or(format!("track {t:?}: translation, rotation or scaling"))
}

fn frame(o: &Value) -> Result<i32, String> {
    let n = number(o, "frame")?.ok_or("`frame` is needed")?;
    if n.fract() != 0.0 || n.abs() > i32::MAX as f64 {
        return Err(format!("`frame`: {n} isn't a whole number"));
    }
    Ok(n as i32)
}

fn numbers(o: &Value, key: &str) -> Result<Option<Vec<f32>>, String> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_f64().map(|n| n as f32).ok_or(format!("`{key}`: numbers"))).collect::<Result<Vec<_>, _>>().map(Some),
        Some(_) => Err(format!("`{key}`: a list of numbers")),
    }
}

/// The other model of an import: `from` (and `from_archive`), read as
/// `path` is, through the same game and roots.
fn other(args: &Value, o: &Value) -> Result<Box<mdx_rs::Model>, String> {
    let from = string(o, "from")?.ok_or("`from` is needed: the model to import from")?;
    let mut a = args.clone();
    a["path"] = json!(from);
    match string(o, "from_archive")? {
        Some(x) => a["archive"] = json!(x),
        None => {
            a.as_object_mut().expect("object").remove("archive");
        }
    }
    mdx_rs::parse_file(&read(&a)?).map(Box::new).map_err(|e| format!("{from}: {e}"))
}

/// An operation of `ops`, from its JSON (`args`: the call's, for an
/// import's other model).
fn op(o: &Value, args: &Value) -> Result<mdx_rs::edit::Op, String> {
    use mdx_rs::edit::{FILTER_MODES, Op};
    let f32_of = |k: &str| number(o, k).map(|n| n.map(|n| n as f32));
    Ok(match o.get("op").and_then(Value::as_str).ok_or("each operation needs `op`")? {
        "set_model" => Op::SetModel { name: string(o, "name")?, blend_time: index(o, "blend_time")? },
        "set_texture" => Op::SetTexture { index: need(o, "index")?, path: string(o, "path")?, replaceable_id: index(o, "replaceable_id")?, wrap_width: flag(o, "wrap_width")?, wrap_height: flag(o, "wrap_height")? },
        "set_material" => Op::SetMaterial { index: need(o, "index")?, priority_plane: number(o, "priority_plane")?.map(|n| n as i32) },
        "set_layer" => {
            let filter_mode = match o.get("filter_mode") {
                Some(Value::String(s)) => Some(FILTER_MODES.iter().position(|m| m.eq_ignore_ascii_case(s)).ok_or(format!("filter mode {s:?}: {}", FILTER_MODES.join(", ")))? as u32),
                _ => index(o, "filter_mode")?,
            };
            Op::SetLayer { material: need(o, "material")?, layer: need(o, "layer")?, filter_mode, texture: index(o, "texture")?, alpha: f32_of("alpha")?, unshaded: flag(o, "unshaded")?, two_sided: flag(o, "two_sided")? }
        }
        "set_sequence" => Op::SetSequence { index: need(o, "index")?, name: string(o, "name")?, start: index(o, "start")?, end: index(o, "end")?, move_speed: f32_of("move_speed")?, rarity: f32_of("rarity")?, looping: flag(o, "looping")? },
        "delete_sequence" => Op::DeleteSequence { index: need(o, "index")? },
        "rename_node" => Op::RenameNode { name: string(o, "name")?.ok_or("`name` is needed")?, to: string(o, "to")?.ok_or("`to` is needed")? },
        "delete_geoset" => Op::DeleteGeoset { index: need(o, "index")? },
        "recalculate_extents" => Op::RecalculateExtents,
        "set_key" => Op::SetKey { node: string(o, "node")?.ok_or("`node` is needed")?, track: track(o)?, frame: frame(o)?, value: numbers(o, "value")?.ok_or("`value` is needed")?, in_tan: numbers(o, "in_tan")?, out_tan: numbers(o, "out_tan")? },
        "delete_key" => Op::DeleteKey { node: string(o, "node")?.ok_or("`node` is needed")?, track: track(o)?, frame: frame(o)? },
        "set_track" => {
            let interpolation = match o.get("interpolation") {
                Some(Value::String(s)) => Some(mdx_rs::edit::INTERPOLATIONS.iter().position(|m| m.eq_ignore_ascii_case(s)).ok_or(format!("interpolation {s:?}: {}", mdx_rs::edit::INTERPOLATIONS.join(", ")))? as u32),
                _ => index(o, "interpolation")?,
            };
            Op::SetTrack { node: string(o, "node")?.ok_or("`node` is needed")?, track: track(o)?, interpolation, global_sequence: number(o, "global_sequence")?.map(|n| n as i32) }
        }
        "add_bone" => Op::AddBone { name: string(o, "name")?.ok_or("`name` is needed")?, parent: string(o, "parent")?, pivot: point(o, "pivot")?.unwrap_or([0.0; 3]) },
        "set_parent" => Op::SetParent { node: string(o, "node")?.ok_or("`node` is needed")?, parent: string(o, "parent")? },
        "set_pivot" => Op::SetPivot { node: string(o, "node")?.ok_or("`node` is needed")?, pivot: point(o, "pivot")?.ok_or("`pivot` is needed")? },
        "rig" => Op::Rig { geoset: need(o, "geoset")?, vertices: vertices(o)?, bones: rig_bones(o)? },
        "import_geoset" => {
            let bones = match o.get("bones") {
                None | Some(Value::Null) => mdx_rs::edit::BoneMatch::ByName { add_missing: false },
                Some(Value::String(s)) if s == "by_name" => mdx_rs::edit::BoneMatch::ByName { add_missing: false },
                Some(Value::String(s)) if s == "add_missing" => mdx_rs::edit::BoneMatch::ByName { add_missing: true },
                Some(v @ Value::Object(_)) => mdx_rs::edit::BoneMatch::To(string(v, "to")?.ok_or("`bones`: \"by_name\", \"add_missing\" or {\"to\": a bone}")?),
                Some(_) => return Err("`bones`: \"by_name\", \"add_missing\" or {\"to\": a bone}".into()),
            };
            Op::ImportGeoset { from: other(args, o)?, geoset: need(o, "geoset")?, bones }
        }
        "split_geoset" => Op::SplitGeoset { geoset: need(o, "geoset")?, vertices: vertices(o)? },
        "add_team_color" => Op::AddTeamColor { geoset: need(o, "geoset")?, vertices: if o.get("vertices").is_some_and(|v| !v.is_null()) { Some(vertices(o)?) } else { None } },
        "flip_normals" => Op::FlipNormals { geoset: index(o, "geoset")?.map(|g| g as usize), faces: flag(o, "faces")?.unwrap_or(false) },
        "recalculate_normals" => Op::RecalculateNormals { geoset: index(o, "geoset")?.map(|g| g as usize), angle: number(o, "angle")?.unwrap_or(45.0) as f32 },
        "import_sequence" => {
            let from = other(args, o)?;
            let sequence = match o.get("sequence") {
                Some(Value::String(name)) => from.sequences().iter().position(|s| s.name.text().eq_ignore_ascii_case(name)).ok_or(format!("the other model has no animation {name:?}"))?,
                _ => need(o, "sequence")?,
            };
            Op::ImportSequence { from, sequence, name: string(o, "name")?, start: index(o, "start")? }
        }
        "delete_track" => Op::DeleteTrack { node: string(o, "node")?.ok_or("`node` is needed")?, track: track(o)? },
        "scale" => Op::Scale { factor: f32_of("factor")?.ok_or("`factor` is needed")? },
        "translate" => {
            let by = o.get("by").and_then(Value::as_array).filter(|a| a.len() == 3).ok_or("`by`: [x, y, z]")?;
            let mut v = [0.0; 3];
            for (i, n) in by.iter().enumerate() {
                v[i] = n.as_f64().ok_or("`by`: [x, y, z], numbers")? as f32;
            }
            Op::Translate { by: v }
        }
        other => return Err(format!("no operation {other:?}: set_model, set_texture, set_material, set_layer, set_sequence, delete_sequence, rename_node, delete_geoset, scale, translate, recalculate_extents, set_key, delete_key, set_track, delete_track, add_bone, set_parent, set_pivot, rig, import_geoset, import_sequence, split_geoset, add_team_color, flip_normals, recalculate_normals")),
    })
}

fn edit(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let to = target(args)?;
    let ops = args.get("ops").and_then(Value::as_array).ok_or("`ops`: a list of operations")?;
    let mut m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
    let mut said = Vec::new();
    for (i, o) in ops.iter().enumerate() {
        let op = op(o, args).map_err(|e| format!("operation {i}: {e}"))?;
        said.push(mdx_rs::edit::apply(&mut m, &op).map_err(|e| format!("operation {i}: {e} (nothing written)"))?);
    }
    let bytes = save(&m, &to)?;
    Ok(json!({"written": to.display().to_string(), "bytes": bytes, "done": said}))
}

fn write(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let text = crate::source::arg_str(args, "text")?;
    let to = match args.get("to").and_then(Value::as_str) {
        Some(to) => std::path::PathBuf::from(to),
        None if args.get("archive").is_none() => path.into(),
        None => return Err(format!("{path} is in an archive: say where to write it (`to`)")),
    };
    let whole = match index(args, "from_line")? {
        None => text.to_string(),
        Some(from) => {
            let m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
            let now = mdx_rs::mdl::to_mdl(&m).map_err(|e| format!("{path}: {e}"))?;
            let lines: Vec<&str> = parser_rs::lines::lines(&now).collect();
            let from = from as usize;
            let upto = index(args, "to_line")?.map(|n| n as usize).unwrap_or(from);
            if from > upto || upto > lines.len() {
                return Err(format!("lines {from}..{upto}: the model has {}", lines.len()));
            }
            let mut out: Vec<&str> = lines[..from].to_vec();
            out.extend(parser_rs::lines::lines(text));
            out.extend(&lines[upto..]);
            out.join("\n") + "\n"
        }
    };
    let m = mdx_rs::mdl::parse(whole.as_bytes()).map_err(|e| format!("the MDL: {e} (nothing written)"))?;
    let bytes = save(&m, &to)?;
    Ok(json!({"written": to.display().to_string(), "bytes": bytes, "geosets": m.geosets().len(), "sequences": m.sequences().len(), "bones": m.bones().len()}))
}

fn read(args: &Value) -> Result<Vec<u8>, String> {
    let path = crate::source::arg_str(args, "path")?;
    let archive = args.get("archive").and_then(Value::as_str);
    if archive.is_some() || std::path::Path::new(path).is_file() {
        return crate::source::read_bytes(path, archive);
    }
    let lookup = crate::source::lookup(args);
    let (game, _) = lookup.open();
    wc3_editor::placed::read_model(&game, path)
        .map(|(_, bytes)| bytes)
        .ok_or_else(|| format!("{path}: not on disk, nor in {}", crate::source::layers_named(args)))
}

/// A light's kind by its number.
fn light_kind(kind: u32) -> &'static str {
    ["omni", "directional", "ambient"].get(kind as usize).copied().unwrap_or("other")
}

fn extent(e: &mdx_rs::Extent) -> Value {
    json!({"radius": e.radius, "min": e.min, "max": e.max})
}

fn info(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
    let geosets: Vec<Value> = m
        .geosets()
        .iter()
        .map(|g| {
            json!({
                "vertices": g.vertices.len(),
                "triangles": g.faces.len() / 3,
                "material": g.material_id,
                "uv_sets": g.uv_sets.len(),
                "extent": extent(&g.extent),
            })
        })
        .collect();
    let materials: Vec<Value> = m
        .materials()
        .iter()
        .map(|mat| {
            json!({
                "priority_plane": mat.priority_plane,
                "flags": mat.flags,
                "shader": mat.shader.as_ref().map(|s| s.text()),
                "layers": mat.layers.iter().map(|l| json!({"filter_mode": l.filter_mode, "shading": l.shading, "texture": l.texture_id, "alpha": l.alpha})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let textures: Vec<Value> = m
        .textures()
        .iter()
        .map(|t| json!({"path": t.path.text(), "replaceable_id": t.replaceable_id, "flags": t.flags}))
        .collect();
    let sequences: Vec<Value> = m
        .sequences()
        .iter()
        .map(|s| json!({"name": s.name.text(), "start": s.start, "end": s.end, "looping": s.flags & 1 == 0, "rarity": s.rarity, "move_speed": s.move_speed}))
        .collect();
    let others: Vec<Value> = m
        .chunks
        .iter()
        .filter_map(|c| match c {
            mdx_rs::Chunk::Other { tag, data } => Some(json!({"chunk": String::from_utf8_lossy(tag), "bytes": data.len()})),
            _ => None,
        })
        .collect();
    let info = m.info();
    Ok(json!({
        "version": m.version(),
        "name": info.map(|i| i.name.text()),
        "animation_file": info.map(|i| i.animation_file.text()).filter(|s| !s.is_empty()),
        "extent": info.map(|i| extent(&i.extent)),
        "geosets": geosets,
        "materials": materials,
        "textures": textures,
        "sequences": sequences,
        "global_sequences": m.global_sequences(),
        "lights": m.lights().iter().map(|l| json!({
            "name": l.node.name.text(),
            "kind": light_kind(l.kind),
            "color_bgr": l.color,
            "intensity": l.intensity,
            "ambient_color_bgr": l.ambient_color,
            "ambient_intensity": l.ambient_intensity,
            "tracks": l.tracks.iter().map(|(t, _)| String::from_utf8_lossy(t).into_owned()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "ribbons": m.ribbons().iter().map(|r| json!({
            "name": r.node.name.text(),
            "color": r.color,
            "alpha": r.alpha,
            "height_above": r.height_above,
            "height_below": r.height_below,
            "life_span": r.life_span,
            "emission_rate": r.emission_rate,
            "material": r.material_id,
            "gravity": r.gravity,
            "tracks": r.tracks.iter().map(|(t, _)| String::from_utf8_lossy(t).into_owned()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "particle_emitters": m.emitters2().iter().map(|e| json!({
            "name": e.node.name.text(),
            "texture": e.texture_id,
            "emission_rate": e.emission_rate,
            "life_span": e.life_span,
            "speed": e.speed,
            "filter_mode": e.filter_mode,
        })).collect::<Vec<_>>(),
        // The skeleton: each node, its parent and which tracks move it.
        "nodes": m.bones().iter().map(|b| (&b.node, "bone")).chain(m.helpers().iter().map(|h| (h, "helper"))).map(|(n, kind)| json!({
            "kind": kind,
            "name": n.name.text(),
            "id": n.object_id,
            "parent": n.parent(),
            "tracks": n.tracks.iter().map(|t| match t {
                mdx_rs::NodeTrack::Translation(t) => format!("translation ({} keys)", t.keys.len()),
                mdx_rs::NodeTrack::Rotation(t) => format!("rotation ({} keys)", t.keys.len()),
                mdx_rs::NodeTrack::Scaling(t) => format!("scaling ({} keys)", t.keys.len()),
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "pivots": m.pivots().len(),
        "other_chunks": others,
    }))
}

#[cfg(test)]
#[path = "mdx.test.rs"]
mod tests;
