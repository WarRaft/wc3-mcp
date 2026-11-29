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
        "description": "Edits a model as Retera's Model Studio does, one operation after another, each checked (one that can't be done stops it, nothing written); what refers to what's changed is kept right (a geoset deleted: its geoset animations, the bones' geosets after it; an animation deleted: the geosets' extents of it). Operations (`op` and its fields, the others left as they are): set_model {name, blend_time}; set_texture {index, path, replaceable_id, wrap_width, wrap_height}; set_material {index, priority_plane}; set_layer {material, layer, filter_mode (0-6 or None, Transparent, Blend, Additive, AddAlpha, Modulate, Modulate2x), texture, alpha, unshaded, two_sided}; set_sequence {index, name, start, end, move_speed, rarity, looping}; delete_sequence {index}; rename_node {name, to} (a bone, helper, emitter, light, ribbon); delete_geoset {index}; scale {factor} (vertices, pivots, extents, translation keys); translate {by: [x, y, z]}; recalculate_extents {} (each geoset's box of its vertices, the model's and its animations' of them all); the animation keys of a node (bone, helper ... by its name), `track` translation, rotation or scaling: set_key {node, track, frame, value, in_tan, out_tan} (a key set or added in frame order; the track made, linear, when the node hasn't one; value [x, y, z], a rotation's [x, y, z] Euler degrees or [x, y, z, w] a quaternion; Hermite and Bezier keys without tangents get the value's), delete_key {node, track, frame}, set_track {node, track, interpolation (DontInterp, Linear, Hermite, Bezier or 0-3), global_sequence (-1 none)}, delete_track {node, track}; the skeleton: add_bone {name, parent, pivot: [x, y, z]} (the next object id; a bone with no keys yet), set_parent {node, parent} (none: at the top; no loops), set_pivot {node, pivot}, rig {geoset, vertices: \"all\" | [indices] | {min: [x, y, z], max: [x, y, z]} | {of: a bone's name}, bones: [names] or [{name, weight}]} (the vertices go with those bones, bones or helpers: their matrix group found or added, the groups no vertex has any longer taken out; a Reforged model's skin too, 4 bones at most, the weights shared out of 255); from another model of the same version (`from`: a path as `path` is, in `from_archive` or the game's files), as Retera's ImportPanel: import_geoset {from, geoset, bones: \"by_name\" (default) | \"add_missing\" (the bones it hasn't added, without keys, under their parents) | {to: a bone} (every vertex to it)} (a new material, its textures found by path or added; its visibility not imported), import_sequence {from, sequence (index or name), name, start} (the animation after this model's last, or at start; the keys of the nodes of the same names moved there, keys at its ends added where it had none; the nodes this model hasn't said); split_geoset {geoset, vertices} (the triangles all of whose vertices are picked into a geoset of their own, its visibility copied); add_team_color {geoset, vertices} (team colour under the geoset, or under those triangles split off first: a material of its own, its first layer team colour, the old one blended over it; classic and SD models); flip_normals {geoset (default every one), faces (the triangles' winding too)}; recalculate_normals {geoset, angle (default 45)} (from the triangles; shared across seams by triangles turning less than angle degrees); transform_vertices {geoset, vertices, scale (a number or [x, y, z]), rotate ([x, y, z] degrees, about X then Y then Z), translate, about (default the picked vertices' middle)} (normals turned with them), delete_vertices {geoset, vertices} (their triangles, and the vertices none has any longer); add_texture {path, replaceable_id}, add_material {like (a material copied), texture}, add_layer {material, texture, filter_mode} (on top), delete_layer {material, layer}, set_geoset_material {geoset, material}; set_geoset_alpha {geoset, alpha (0 hidden, 1 shown), frame} (a geoset's visibility: a key at the frame, not interpolated, with one at its animation's start as it was when it's the first there; no frame: all through), delete_geoset_alpha_key {geoset, frame}; import_geoset brings its visibility, its keys moved to the animations of the same names; set_emitter {name, speed, variation, latitude, gravity, life_span, emission_rate, width, length, filter_mode (Blend, Additive, Modulate, Modulate2x, AlphaKey), rows, columns, head_or_tail (head, tail, both), tail_length, time_middle, colors [[r, g, b] x3, 0-1], alphas [3, 0-255], scaling [3], head_intervals, head_decay_intervals, tail_intervals, tail_decay_intervals [start, end, repeat], texture, squirt, priority_plane, replaceable_id, unshaded, unfogged, sort_far_z, line_emitter, model_space, xy_quad} (a particle emitter's, PRE2; a field a track animates keeps its keys: said), add_emitter {name, parent, pivot, like (another's copied; else a white blended puff)}; set_ribbon {name, height_above, height_below, alpha, color [r, g, b] 0-1, life_span, texture_slot, emission_rate, rows, columns, material, gravity} (a ribbon emitter's, RIBB; keyed fields said), add_ribbon {name, parent, pivot, like}; add_texture_animation {like}, delete_texture_animation {index} (layers with it: none; later ones renumbered), set_texture_animation_key {index, track (translation, rotation, scaling), frame, value [3] (rotation: a quaternion [4], or angle: degrees about Z), in_tan, out_tan}, delete_texture_animation_key {index, track, frame}, set_texture_animation_track {index, track, interpolation, global_sequence} (TXAN); set_layer's texture_animation (an index, -1 none); set_light {name, kind (Omnidirectional, Directional, Ambient), attenuation_start, attenuation_end, color [r, g, b] 0-1, intensity, ambient_color, ambient_intensity, shadows (from 1300), shadow_start, shadow_end, shadow_intensity (1200), falloff [3] (1600)} (LITE; keyed fields said), add_light {name, parent, pivot, like (else a white omnidirectional one)}; set_attachment {name, rename, path (a model on it), parent (null: at the top), pivot}, add_attachment {name (Hand Right Ref ...), parent, pivot, path} (ATCH; its visibility kept); set_camera {name, rename, position, target, field_of_view (radians), near, far}, add_camera {name, like, position, target, field_of_view, near, far}, delete_camera {name} (CAMS; tracks kept); add_sequence {name, start (after the last by default), length (1000), copy_of (an animation's index: every key of its frames copied, events too), looping, move_speed, rarity}; delete_node {name, rebind (a bone vertices are bound to: they then its parent's)} (any node: bone, helper, light, emitter, ribbon, attachment point, event, collision shape; the nodes after it renumbered everywhere, what was under it under its parent); measure_extents {sequence (one; else every one)} (each animation's extents from its frames: the vertices moved by their bones, the geosets shown; the model's too). Frames are the model's (an animation's interval, mdx_info). Indices as mdx_info gives them, from 0. Written to `to`, else back to `path` (a file on disk); as MDL when the file is .mdl, else MDX. A model in an archive or the game's files needs `to` (then mpq_add puts it in a map). For what these don't cover, mdx_write takes MDL text.",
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
    }, {
        "name": "mdx_export",
        "description": "A model saved for other tools or another game, as WhiteoutFlakes' and Retera's Model Studio's Save As do: `gltf` a glTF 2.0 binary (.glb: its geosets and materials with their textures as PNGs read through the game's files, its skeleton with the attachments named, the skin, every animation sampled 30 times a second; Z up made Y up; the further levels of detail and, unless all_geosets, the geosets hidden at the start of Stand left out, as glTF can't hide them; particles, ribbons, lights, texture animations and geosets' visibility said left out), or `classic` a Reforged model (900 on) as the classic game reads it (800: each layer its diffuse texture, the normal, ORM, emissive, reflections slots dropped; the further levels of detail deleted; the skin made matrix groups, the weights the same each; Reforged's chunks classic hasn't left out), or `reforged` a classic model in Reforged's format (1100, as Blizzard keeps the classic models in Reforged's storage: each layer its texture in slot 0 with the legacy shader, drawn as in classic; each geoset of level of detail 0). Says what was left out.",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The model, as for mdx_info"},
            "archive": {"type": "string", "description": "An MPQ archive or a map to read `path` from"},
            "game": crate::source::game_schema(),
            "roots": crate::source::roots_schema(),
            "project": crate::source::project_schema(),
            "format": {"type": "string", "enum": ["gltf", "classic", "reforged"], "description": "gltf (.glb), classic or reforged (.mdx, or .mdl by `to`)"},
            "to": {"type": "string", "description": "The file to write"},
            "all_geosets": {"type": "boolean", "description": "gltf: the geosets hidden at the start of Stand too (default false)"},
            "textures": {"type": "boolean", "description": "classic: its textures written beside it as BLP (1024 a side at most; their paths in the model from the map's root folder `to` is in, else their names; an HD layer's team colour, its ORM's alpha, made a team colour layer under it), the textures nothing uses taken out (default true)"},
        }, "required": ["path", "format", "to"]},
    }])
}

/// Runs the tool `name`, if it's this one.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    match name {
        "mdx_info" => Some(info(args)),
        "mdx_text" => Some(text(args)),
        "mdx_edit" => Some(edit(args)),
        "mdx_write" => Some(write(args)),
        "mdx_export" => Some(export(args)),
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

/// The other model of an import: `from` (and `from_archive`), read as
/// `path` is, through the same game and roots.
fn other(args: &Value, o: &Value) -> Result<Box<mdx_rs::Model>, String> {
    use mdx_rs::edit::json::string;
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

fn edit(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let to = target(args)?;
    let ops = args.get("ops").and_then(Value::as_array).ok_or("`ops`: a list of operations")?;
    let mut m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
    let mut said = Vec::new();
    for (i, o) in ops.iter().enumerate() {
        // The extents measured from the frames: the editor's.
        if o.get("op").and_then(Value::as_str) == Some("measure_extents") {
            let only = mdx_rs::edit::json::index(o, "sequence").map_err(|e| format!("operation {i}: {e}"))?.map(|i| i as usize);
            said.push(wc3_editor::extents::measure(&mut m, only).map_err(|e| format!("operation {i}: {e} (nothing written)"))?);
            continue;
        }
        let op = mdx_rs::edit::json::op(o, &|x| other(args, x)).map_err(|e| format!("operation {i}: {e}"))?;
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
    use mdx_rs::edit::json::index;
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

fn export(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let to = std::path::PathBuf::from(crate::source::arg_str(args, "to")?);
    let m = mdx_rs::parse_file(&read(args)?).map_err(|e| format!("{path}: {e}"))?;
    let (bytes, notes) = match crate::source::arg_str(args, "format")? {
        "gltf" => {
            let (game, _) = crate::source::lookup(args).open();
            wc3_editor::gltf::export_with(&m, &game, args.get("all_geosets").and_then(Value::as_bool).unwrap_or(false))?
        }
        "classic" if args.get("textures").and_then(Value::as_bool).unwrap_or(true) => {
            // Its textures as BLP beside it, their paths from the map's root folder it's in.
            let (game, _) = crate::source::lookup(args).open();
            let c = wc3_editor::classic::export(&m, &game, &wc3_editor::classic::folder_in_map(&to))?;
            let dir = to.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
            for (path, b) in &c.textures {
                let name = path.rsplit('\\').next().unwrap_or(path);
                std::fs::write(dir.join(name), b).map_err(|e| format!("{name}: {e}"))?;
            }
            let model = if to.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdl")) { mdx_rs::mdl::to_mdl(&mdx_rs::parse(&c.model).map_err(|e| e.to_string())?)?.into_bytes() } else { c.model };
            (model, c.notes)
        }
        "classic" => {
            let (c, notes) = mdx_rs::convert::to_classic(&m)?;
            (save_bytes(&c, &to)?, notes)
        }
        "reforged" => {
            let (r, notes) = mdx_rs::convert::to_reforged(&m)?;
            (save_bytes(&r, &to)?, notes)
        }
        other => return Err(format!("no format {other:?}: gltf, classic, reforged")),
    };
    std::fs::write(&to, &bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(json!({"written": to.display().to_string(), "bytes": bytes.len(), "left_out": notes}))
}

/// `m`'s bytes for `to`: MDL for a .mdl, MDX else.
fn save_bytes(m: &mdx_rs::Model, to: &std::path::Path) -> Result<Vec<u8>, String> {
    if to.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdl")) { Ok(mdx_rs::mdl::to_mdl(m)?.into_bytes()) } else { m.to_bytes().map_err(|e| e.to_string()) }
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
            "color": l.color,
            "intensity": l.intensity,
            "ambient_color": l.ambient_color,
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
