# wc3-mcp

An [MCP](https://modelcontextprotocol.io) server for Warcraft III's files
(JSON-RPC 2.0 over stdio, a message per line), for an AI assistant to
read, query and edit them. Built on the same crates as the
[wc3-rs](../wc3-rs) editor, and on its server as a library
(`wc3_server`: workspace, symbol index, rename, analysis, metadata), so
the editor and the model see the same thing. The `wc3` binary ships it as
`wc3 mcp`.

## At a glance

- **Code:** `src/rpc.rs` (`initialize`, `ping`, `tools/list`,
  `tools/call`), `src/source.rs` (a file from disk or inside an archive;
  the layers a call reads the game through); one module per family, each tool's schema and description in it:

  | module | tools |
  |---|---|
  | `slk.rs` | `slk_info` `slk_read` `slk_get` `slk_set` `slk_lint` |
  | `mpq.rs` | `mpq_info` `mpq_list` `mpq_read` `mpq_extract` `mpq_verify` `mpq_create` `mpq_add` `mpq_remove` `mpq_rename` |
  | `casc.rs` | `casc_list` `casc_read` |
  | `obj.rs`, `objects.rs` | `obj_list` `obj_get` `obj_text` `obj_check` `obj_set` `obj_new` `obj_delete`; `obj_values` `obj_find` |
  | `w3o.rs` | `w3o_info` `w3o_split` `w3o_join` |
  | `wts.rs` | `wts_list` `wts_get` `wts_resolve` `wts_set` `wts_lint` |
  | `w3c.rs`, `w3r.rs`, `w3s.rs` | `w3c_*`, `w3r_*`, `w3s_*`: `list` `set` `new` `delete` |
  | `wpm.rs` | `wpm_info` `wpm_image` `wpm_cells` `wpm_set` |
  | `w3e.rs` | `w3e_info` `w3e_image` `w3e_brush` `w3e_tiles` `w3e_points` `w3e_set` `map_resize` `map_derive` |
  | `w3i.rs`, `wai.rs`, `w3g.rs`, `wct.rs` | `w3i_text` `w3i_write`; `wai_text` `wai_script` `wai_write`; `w3g_text` `w3g_write`; `wct_text` `wct_write` |
  | `imp.rs`, `mmp.rs`, `shd.rs` | `imp_list` `imp_text` `imp_write`; `mmp_list` `mmp_text` `mmp_write`; `shd_image` |
  | `doo.rs` | `doo_list` `doo_get` `doo_set` `doo_new` `doo_delete` |
  | `wtg.rs` | `wtg_list` `wtg_get` `wtg_set` `wtg_new` `wtg_delete` `wtg_text` `wtg_write` |
  | `trg.rs` | `trg_extract` `trg_list` `trg_read` `trg_check` `trg_jass` `trg_functions` `trg_types` `trg_write` `trg_rename` `trg_variable` |
  | `files.rs` | `game_read` `game_find` `game_missing` |
  | `blp.rs`, `image.rs` | `blp_image` `blp_write`; `image_edit` `image_grid_cut` `image_rmbg` `rmbg_models` `rmbg_download` `icon_sets` `icon_preview` `mdx_frames` |
  | `fdf.rs`, `txt2.rs` | `fdf_frames`; `txt2_syntax` `txt2_check` `txt2_outline` `txt2_get` `txt2_html` |
  | `mdx.rs` | `mdx_info` `mdx_text` `mdx_edit` `mdx_write` `mdx_export` |
  | `project.rs`, `maps.rs` | `project_info` `project_write` `project_build`; `project_new` `map_new` `map_info` `map_names` `map_to_folder` `map_check_we` |
  | `code.rs`, `nav.rs` | `code_check` `code_format` `code_fix` `jass_rename` `jass_build` `jass_natives`; `code_definition` `code_references` `code_symbols` |
  | `script.rs` | `jass_tree` `jass_state` |
  | `warraft.rs` | `warraft_upload`, `asset_add` |
  | `ui.rs` | `ui_start` `ui_frames` `ui_set` `ui_select` `ui_code` |

- **Build / test:** `cargo build --release` (`target/release/wc3-mcp` of cargo's build
  folder: under Work the shared `Work/target`),
  `cargo test`. Claude Code: wc3-rs's `.mcp.json` runs
  `extension/bin/wc3-macos mcp`; elsewhere `claude mcp add wc3 --
  <path>`. VS Code: the WC3 extension ships it (`wc3-rs/server/build.sh`
  into `bin/`) as the **WC3** MCP server in the first workspace folder.

## Rules

- **Answers are compact JSON;** a tool's failure is a result with
  `isError` and the reason, so the model reads what went wrong.
- **Writing is to files on disk only** (reading also from inside an
  archive: `path` the name inside, `archive` the archive).
- **Rows and columns count from 1.**
- **Code tools use the editor's project model** (one truth: the same
  diagnostics, rename, format as the editor). A model asks for a rename
  (`jass_rename`) rather than editing names by hand.
- **The game's files: `game`, `roots`, or the project's.** Tools that show
the game's names or check against its data (`UI\TriggerData.txt`, the
metadata tables) look files up through layers: `game` (the game's
folders, lowest first) and `roots` (the map's roots over them). Each one
a call leaves out comes from the project of the file the tool works on
(the nearest `wc3.bni` above `archive`, `path`, `file` or `dir`, or the
one `project` names), the way the editor reads that file: a map the
project doesn't make its map is read alone over the game
(`wc3_server::game::Lookup::for_file`). Given ones win, so `"roots": []`
reads without the project's roots. A message that a file is missing
says where it was looked for.


## Reference: SLK tables

Rows and columns count from 1. Row 1 holds the field names in the game's
tables, so a column is named by its field (`goldcost`), its letter (`H`) or
its number (`8`). A table is read from a file on disk (`path`), or from a
file inside an MPQ archive or a map: `path` is then its name inside
(`Units\UnitBalance.slk`, `/` works too) and `archive` the archive.
Writing is to files on disk only.

| tool       | does |
|------------|------|
| `slk_info` | the size, each column's number, letter and name, how many problems the file has |
| `slk_read` | rows as JSON objects keyed by column name (and `row`): pick `columns`, keep rows whose cells equal given values (`where`) or contain a text (`contains`), page with `offset` / `limit` (100 by default, 2000 at most); `total` is how many matched |
| `slk_get`  | one cell: its value, kind (number, string, bool, error), formula and comment |
| `slk_set`  | writes one cell of a file, changing only what it must in the text (`slk_rs::set_cell`); `null` clears it |
| `slk_lint` | parse errors (line, column) and lint warnings |

Values come as JSON: whole numbers as integers, other numbers as numbers,
`TRUE` / `FALSE` as booleans, empty cells as `null`, the rest as strings.
`slk_set` reads its value like typed input in the editor's table: a number,
`TRUE` / `FALSE`, an error like `#VALUE!`, or text; a cell that holds text
keeps holding text, and `"quoted"` input is always text.

Answers are compact JSON, a tool's failure a result with `isError` and the
reason, so the model reads what went wrong.

```json
{"name": "slk_read", "arguments": {
  "path": "Units/UnitBalance.slk",
  "archive": "C:/Games/Warcraft III/War3Patch.mpq",
  "where": {"unitBalanceID": "hfoo"},
  "columns": ["goldcost", "lumbercost", "HP"]}}
→ {"total":1,"offset":0,"rows":[{"row":10,"goldcost":135,"lumbercost":0,"HP":420}]}
```

## Reference: MPQ archives and maps

Archives (`.mpq`) and maps (`.w3x`, `.w3m`), with `storm-rs`. Names inside
use `\` (`/` works too); masks are StormLib's, `*` and `?` in any case over
the whole name (`Units\*.slk`, `war3map.*`). An archive without a
`(listfile)`, as most protected maps are, only lets you find a file you can
name: `listfiles` takes files on disk with more names, one per line (the
game's own list, say).

| tool          | does |
|---------------|------|
| `mpq_info`    | the header and tables: format version, sizes, how many files, how many with a known name, whether it has `(listfile)`, `(attributes)`, `(signature)` |
| `mpq_list`    | the files with a known name, sorted: name, size, compressed size, block flags; `masks`, `offset` / `limit` (500 by default, 5000 at most); `unnamed` counts the rest |
| `mpq_read`    | one file: UTF-8 text as text, from `offset`, up to 200,000 bytes at a time (`more` says there's more); anything else as its size and the hex of up to 4096 bytes |
| `mpq_extract` | files into a folder on disk, the name's `\` parts as folders; a name that would leave it (`..\x`) is skipped and reported |
| `mpq_verify`  | the files that fail the CRC32 / MD5 of `(attributes)` or their sector CRCs |
| `mpq_create`  | a new archive of every file under a folder, with `(listfile)` and `(attributes)`; never overwrites |
| `mpq_add`     | adds or replaces a file, from a file on disk (`file`) or text (`text`) |
| `mpq_remove`  | removes files by name |
| `mpq_rename`  | renames a file |
| `casc_list`   | the files of a Reforged install's CASC storage (`casc-rs`) by their root's names (`War3.w3mod:...`, the HD ones `War3.w3mod:_HD.w3mod:...`), whether each is on disk; filtered, paged |
| `casc_read`   | one of them: text, or its size and first bytes' hex, or written to a file |

A SLK table inside an archive is read with the `slk_*` tools and `archive`.

## Reference: Object data

A map's changes to the game's objects, with `w3abdhqtu-rs`: abilities
(`war3map.w3a`), destructables (`.w3b`), doodads (`.w3d`), buffs (`.w3h`),
upgrades (`.w3q`), items (`.w3t`), units (`.w3u`). A file is read from
disk or from inside a map (`archive`), and changed on disk. `game`, the
game's folders as a project's `game=` lists them, gives the fields' names
and types and the checks: their `War3*.mpq` and loose files are laid over
each other as the game does (`storm_rs::archive::Layers`), and the
metadata read from them (`Metadata::load`). `roots`, the map's roots as a
project's `[map] root=` lists them (folders or maps), go over the game's
folders: the last layer that has a file wins, the same lookup the editor
uses (`wc3_server::game::Lookup`).

An object is named by its id: a custom one's (`A000`), a changed standard
one's (`AHbz`). A field is its id, and for abilities, upgrades and doodads
its `level` and data `column` (`Data A` is 1).

| tool         | does |
|--------------|------|
| `obj_list`   | the objects: id, base, table (`original` / `custom`), name (when the file sets it), how many fields; filter by text or table, page |
| `obj_get`    | one object's fields: key as the text writes it (`DataA[3]` with `game`, else `Hbz1[3].A`), id, level, column, the type stored and the value; with `game` the field's name and type |
| `obj_text`   | the file as the editor's text (BNI), with names and types as comments, paged by lines |
| `obj_check`  | the problems the game's metadata shows (wrong types, values past World Editor's limits, unknown fields, levels and columns, fields of other objects), each with its object and key; needs `game` |
| `obj_values` | one object's every field as the game sees it: the game's tables and profiles with the map's object data over them (the object editor's view, `wc3_editor::objdata::rows`): id, name, category, type, level, column, value, and the game's own where the map changes it; a standard object or the map's own; the game and the map from the project's layers, or `game` and `roots` |
| `obj_find`   | objects, the game's standard ones and the map's own, as the game sees them: by a part of their name, and/or a field's value (`field` its id or key, `op` `=` `!=` `>` `>=` `<` `<=` `contains`, `value`); paged |
| `obj_set`    | writes one field (by its key, `Cool`, `DataA`, or its id), or removes it (`null`); a number takes the field's type (integer, real, unreal) from the metadata |
| `obj_new`    | adds a custom object: its id and the standard object it starts from |
| `obj_delete` | removes an object |

A string value that is `TRIGSTR_<n>` (most names and tooltips in maps)
comes with its text from the map's string table: read from `archive` by
itself, or from `strings`, a `war3map.wts` on disk. `obj_list`'s names are
the text; `obj_get`'s fields keep the `value` and add the `text`.

## Reference: String tables

A map's `war3map.wts` (and `war3campaign.wts`), with `wts-rs`: the text
object data, triggers and the map's info name as `TRIGSTR_<n>`. A table is
read from disk (`path`) or from inside a map (`archive`; `war3map.wts` by
default), and changed on disk, keeping its byte-order mark and line
breaks.

| tool          | does |
|---------------|------|
| `wts_list`    | the strings: number, the comments World Editor writes (what uses it), the text (the first 200 characters, `length` the whole); filter by text, page |
| `wts_get`     | strings by number, whole |
| `wts_resolve` | text with every `TRIGSTR_<n>` the table has replaced by its text |
| `wts_set`     | writes, adds or removes (`null`) one string, changing only its lines |
| `wts_lint`    | parse errors and lint warnings (a number defined twice) |

## Reference: Cameras

A map's `war3map.w3c`, with `w3c-rs`: the cameras World Editor places,
`gg_cam_<name>` in the script. Read from disk (`path`) or from inside a
map (`archive`; `war3map.w3c` by default), changed on disk.

The file doesn't say its layout: since 1.31 each camera also has a local
pitch, yaw and roll. Which game the map is for is the first four bytes of
its `war3map.w3i` (18 Reign of Chaos, 25 The Frozen Throne, 28 1.31, 31
1.32), read next to the file, in the same folder or the same map; without
one, the layout is 1.27a's. `w3i_version` sets it by hand. Every answer
says the layout and where it came from (`layout_from`).

| tool         | does |
|--------------|------|
| `w3c_list`   | the cameras: index, name, the script's variable, every field |
| `w3c_set`    | changes fields or the name of one camera (by index or name) |
| `w3c_new`    | adds a camera, World Editor's defaults for what's left out; makes the file if there's none |
| `w3c_delete` | removes a camera |

## Reference: Regions

A map's `war3map.w3r`, with `w3r-rs`: the regions World Editor places
(`gg_rct_*` in the script). Read from disk (`path`) or from inside a map
(`archive`; `war3map.w3r` by default), changed on disk. A region is named
by its name or by its `index` (World Editor's number for it, which stays
when others are removed).

| tool         | does |
|--------------|------|
| `w3r_list`   | every region: name, variable, index, left, bottom, right, top, weather, sound, color |
| `w3r_set`    | changes some fields of a region |
| `w3r_new`    | adds a region (a new file when there's none): the rectangle is needed; the next index, `Region NNN`, no weather, no sound, white otherwise |
| `w3r_delete` | removes a region |

Names and indexes stay unique, and the rectangle's left isn't past its
right (nor bottom past top): a change that breaks one is refused,
nothing written.

## Reference: Sounds

A map's `war3map.w3s`, with `w3s-rs`: the sounds the Sound Editor
defines (`gg_snd_*` in the script). Read from disk (`path`) or from
inside a map (`archive`; `war3map.w3s` by default), changed on disk. A
sound is named by its variable or its index in the file. A number may be
`"default"`: World Editor's "use default", the game's own value.

| tool         | does |
|--------------|------|
| `w3s_list`   | every sound: index, variable, file, EAX setting, flags (and their names), fades, volume, pitch, channel (and its name), distances, cone |
| `w3s_set`    | changes some fields of a sound |
| `w3s_new`    | adds a sound (a new file when there's none): `name` and `file` are needed; World Editor's values otherwise |
| `w3s_delete` | removes a sound |

Variables stay unique: a change that repeats one is refused, nothing
written.

## Reference: Pathing

A map's `war3map.wpm`, with `wpm-rs`: for every cell (four per terrain
cell, 32 world units) whether units can walk, fly, build or sail there,
blight, the boundary. Read from disk (`path`) or from inside a map
(`archive`; `war3map.wpm` by default), changed on disk. A cell is
addressed by column `x` and row `y` from the bottom left; with the map's
`war3map.w3e` beside the file, cells have world positions too. A flag is
named by its bit or its name (`no walking`, `0x02`).

| tool        | does |
|-------------|------|
| `wpm_info`  | the size, how many cells have each flag (and what share), the world bounds |
| `wpm_image` | a picture, PNG: the pathing as the game's pathing textures draw it (red no walking, green no flying, blue no building), or one flag in white; a region crops it, `scale` sets pixels per cell |
| `wpm_cells` | the cells of a region (4096 at most): flags as a number and by name, world position |
| `wpm_set`   | sets and clears flags on every cell of a region |

`wpm_image` answers with MCP image content (a text saying what's drawn,
then the PNG), so a model can look at the map. The PNG is written by
`png.rs` (zlib from `flate2`).

## Reference: Terrain

A map's `war3map.w3e`, with `w3e-rs`: its tilesets, and the grid of
points with their height, water, ground texture, cliffs and flags. Read
from disk (`path`) or from inside a map (`archive`; `war3map.w3e` by
default), changed on disk. A point is addressed by column `x` and row `y`
from the bottom left; its world position is the grid's offset plus 128
per step.

| tool         | does |
|--------------|------|
| `w3e_info`   | version, base tileset (its name from the game's files with `game` and `roots`), the ground and cliff textures with how many points use each, the size, the world bounds |
| `w3e_image`  | a picture from above (PNG, north up) as the World Editor's view draws it (`wc3_editor::picture`): each point in its ground texture's colour (blight, a cliff's ground beside it), lit by the slope, under its water by depth, darker on boundaries; textures and tables through `game` and `roots` (the project's by default); `show` marks the regions, units (owners' colours) and bounds over it |
| `w3e_brush`  | lays one of the World Editor's terrain brushes (`wc3_editor::edit`, the same code) on a `war3map.w3e` on disk: raise, lower, plateau, smooth, texture (added to the list), cliff up and down, water, dry; a circle `size` cells across at a point, `steps` times |
| `w3e_tiles`  | the tile setter (`wc3_editor::tiles`, the same code) on a `war3map.w3e` on disk: its ground tiles set to a list (rows of `Terrain.slk`), each old tile's points to a new one, the tileset; the cliff types follow the tiles |
| `map_resize` | a project's map made bigger or smaller (`wc3_editor::resize` through an editor's session): cells added or taken off each side, the playable area kept or set; the terrain, `war3map.wpm`, `war3map.shd`, `war3map.w3i`, what's placed off it removed, the regions cut; each file written where it came from |
| `map_derive` | what World Editor makes again on save, from a project's map as its files are now (`Session::derive`, the editor's save code): `war3map.wpm` (made anew: pathing painted by hand is lost), `war3mapMap.blp`, `war3map.mmp`; `what` picks some; each file written where it came from |
| `w3e_points` | the points of a region (4096 at most): world position, height (and from zero), water, texture (index and rawcode), ramp, blight, water, boundary, edge, variations, cliff level and texture |
| `w3e_set`    | sets fields on every point of a region; a texture by index or rawcode from the ground list; values are checked against the file first |

## Reference: AI editor's files

| Tool | What it does |
|------|------|
| `wai_text` | a `.wai` (a map's `war3map.wai`) as text: BNI, `[wai]`, then `[condition]` (a test as a trigger's line), `[build]`, `[harvest]`, `[target]`, `[group]`, `[player]`; its functions read with the layers' `UI\TriggerData.txt` and `UI\AIEditorData.txt` |
| `wai_script` | the AI script (`.ai`) World Editor's AI Editor exports of a `.wai`, made as it makes it (`wai_rs::script`: byte for byte as World Editor 1.26's exports but the date, UTC here); written to `out`, else given |
| `wai_write` | that text written back as a `.wai` (a new one too), checked first |

## Reference: Map info

A map's `war3map.w3i` (the Scenario menu: name, author, description,
camera bounds, flags, loading screen, fog, players, forces, upgrades,
techs, random tables), with `w3i-rs`, as its text form: the same BNI the
wc3-rs editor shows, a `[w3i]` section, then a section per player, force,
upgrade, tech and random table. Read from disk (`path`) or from inside a
map (`archive`; `war3map.w3i` by default), written on disk.

| tool        | does |
|-------------|------|
| `w3i_text`  | the text form; the comment after a value says what it means |
| `w3i_write` | writes the text form back; it's checked first, and every error comes back with its line, nothing written |

## Reference: Imports, minimap icons, custom script, shadows

Read from disk (`path`) or from inside a map (`archive`; the map's file
by default), written on disk.

| tool        | does |
|-------------|------|
| `imp_list`  | `war3map.imp`, the imported files: each one's path, where it is in the map (`war3mapImported\` and its name unless it has a custom path), its flags by name |
| `imp_text`, `imp_write` | its text form (`imp-rs`), and back after checking it |
| `mmp_list`  | `war3map.mmp`, the minimap icons: kind (and its name), place, color |
| `mmp_text`, `mmp_write` | its text form (`mmp-rs`), and back |
| `w3g_text`, `w3g_write` | a replay (`.w3g`, on disk only): its text form (`w3g-rs`: the game, settings, players, slots, then each turn's actions, checksums, chat), and back after checking it |
| `wct_text`, `wct_write` | `war3map.wct`, the custom script: the map's header code and each trigger's custom text after `// @wct` marker lines (`script: "lua"` for `--`), and back |
| `shd_image` | `war3map.shd`, a picture (PNG) of where trees and buildings cast shadow; its size from `war3map.w3e` beside it |

## Reference: Doodads and units

`war3map.doo` (doodads and destructables) and `war3mapUnits.doo` (units,
buildings, items, start locations), with `doo-rs`; which one, the file's
name says, and the layout (1.32 added skins) the `war3map.w3i` beside
it. A big map places tens of thousands of things, so they're listed
with filters and changed one by one, by `index`, their place in the
file. A thing's text is the editor's: a `[doodad]` or `[unit]` section.

| tool         | does |
|--------------|------|
| `doo_list`   | things placed, filtered by type ids, owner and a rectangle (what stands at a point), a page at a time (`offset`, `limit` 200): position, angle, scale; flags and life; owner, hp, mana, level, items, how it's random; with the game's files (`game`, `roots`, the project's by default), each one's name and model as the World Editor finds them (`wc3_editor::placed::model_of`) |
| `doo_get`    | the text of some, by index |
| `doo_set`    | replaces one with a section of text |
| `doo_new`    | adds sections of text at the end |
| `doo_delete` | removes some, by index |

## Reference: Triggers

`war3map.wtg`, the GUI triggers, with `wtg-rs`. How many parameters each
function takes is in World Editor's `UI\TriggerData.txt`, not the file:
every tool reads it through `game` and `roots`, or the project's (see
above). A map made with a modified editor (natives added to the GUI)
needs its additions: a folder root with `UI\TriggerData.patch.txt` and
`UI\TriggerStrings.patch.txt`, which change the game's files by meaning. A trigger's text is the editor's: a `[trigger]` section, its
events, conditions and actions as lines of calls
(`action=TriggerSleepAction("2.00")`). Adding or removing triggers keeps
the `war3map.wct` beside the file in step (a piece of code per trigger).

| tool         | does |
|--------------|------|
| `wtg_list`   | categories, variables, and the triggers (filtered by category and name, a page at a time): name, category, flags, how many events, conditions and actions |
| `wtg_get`    | the text of triggers, by name or index |
| `wtg_set`    | replaces one with a `[trigger]` section; every function is checked against `TriggerData.txt` |
| `wtg_new`    | adds `[category]`, `[variable]` and `[trigger]` sections |
| `wtg_delete` | removes triggers, and their pieces of `war3map.wct` |
| `wtg_text`, `wtg_write` | the whole file as text, and back |

## Reference: Trigger files

Trigger files of their own (`.trg`), the source the
[wc3-rs](../wc3-rs) editor keeps a map's triggers in: one trigger per
file, a folder per category (`000_Init/001_Spawn.trg`, the order the
game builds them in in the names), the globals in `_variables.trg`. A
project is a folder of them (`dir`): its globals, the names the map's
script gives its triggers (`gg_trg_...`, World Editor's: `_` for each
byte a JASS name can't have, a `u` after a `_` at the end) and the
references between them are the folder's. The tools read, check, build
and change them with the editor's server (`wc3_server::triggers`), and
show them to read: a trigger's lines as World Editor's phrases (with
`game`, in the game's language), the editor's functions, types and
presets to write lines with. A folder of 750 trigger files is checked in
a second.

| tool            | does |
|-----------------|------|
| `trg_extract`   | a map's triggers out into a folder (files there kept unless `replace`); the folders and how many files, their names up to 100 |
| `trg_list`      | a project's triggers (file, category, name, its `gg_trg_`, flags, counts, problems) and variables |
| `trg_read`      | a trigger as the editor shows it: each line its phrase, its line in the file and its call; blocks indented; the problems |
| `trg_check`     | the problems: text, functions against `TriggerData.txt`, undeclared or unseen variables, `$gg_trg_` references no trigger has or that mean two, two triggers named alike in the script |
| `trg_jass`      | the JASS a file is built into; with `language` `lua` or `angelscript`, built on into Lua (Reforged's) or AngelScript (UjAPI's) over the layers' `common.j` and `Blizzard.j` |
| `trg_functions` | functions by words (`query`, `kind`), or one in full: phrase, parameters' types and defaults, what it returns, hint, a ready line |
| `trg_types`     | the types, or a type's presets |
| `trg_write`     | writes a file after checking it, then its problems in the project |
| `trg_rename`    | renames a trigger; the references to it follow (`$gg_trg_...`, custom script, `.j`, by tokens); refused when another would be named alike |
| `trg_variable`  | changes or deletes a variable: its uses renamed with it; what would break listed, done only with `confirm` |

## Reference: The game's files

Through a project's layers (`game=` and the roots, the last found wins),
or `game` and `roots`:

| Tool           | What it does |
|----------------|------|
| `game_read`    | one file and where it came from (archive, folder, Reforged storage), a table as the map's game data set has it (`from.name`: `Custom_V1\Units\UnitBalance.slk`); text as text, else size and hex; with `kind` (`texture`, `model`, `sound`) looked up as the game does: the extension dropped, the kind's tried (`.dds .tga .blp`, `.mdx .mdl`, `.ogg .flac .wav`), the first found |
| `game_find`    | whether paths are there, where from and the name taken (with `kind`); or with `mask` (`*`, `?`, any case) the names the layers know, paged |
| `game_missing` | the paths a map names that neither its files nor the game's have: object data models, icons, textures (a doodad's or destructable's model of variations its first, `Name0`), the sounds' files, the script's string literals with a resource's extension; each with where it's named |

## Reference: Textures

| Tool        | What it does |
|-------------|------|
| `blp_image` | a texture as a PNG picture and what it is (BLP1/BLP2 JPEG, palette, DXT; DDS; TGA; `war3map.shd`): version, encoding, alpha bits, its mips; from disk, inside a map, or through the layers as the game finds a texture (`.dds .tga .blp`); a mip of up to 1024 a side unless `mip` |
| `blp_write` | a picture on disk (PNG, JPEG, GIF, TGA, BLP, DDS) written as a BLP1 JPEG (blp-rs: as ijl15.dll writes it, to the byte): 8-bit alpha when it has any, a power-of-two size, mips down to a pixel or `mips`; `quality` 85 by default |
| `image_edit` | a picture edited as the image viewer's Edit does, the operations in order (crop, trim, square, rotate, flip, resize, pow2), written as BLP, PNG, TGA or JPEG by the path's extension; gives back the picture |
| `project_new` | a project in a folder, as the extension's New Project: `wc3.bni` saying what each section is for (the extension's template), `map/`, `src/`, `icons/`; or of a map in it, the map its root |
| `map_new` | a new map's World Editor files in a root: a tileset's, its ground tile, its size, classic or Reforged by the project's game |
| `map_info` | a map's `HM3W` header (what the lobby shows) and its named and nameless files |
| `map_names` | a protected map's files' names found again (`deep`: every string with every extension), its `(listfile)` written when asked |
| `map_to_folder` | a map's named files into a folder, the project's `[map] root=` the folder in its place |
| `mdx_frames` | a model's animation recorded as an animated WebP with transparency (or PNGs, a sheet, a GIF), drawn by the WC3 extension's model viewer in VS Code through its bridge (`WC3_BRIDGE`, else its `bridge.json`): the animation, fps, scale, quality, angles, the camera turned round and above, the part of the view kept; its first frame given back |
| `image_grid_cut` | a sheet of pictures cut into cells (an offset and a cell's size on each side, guessed when left out), written as <name>_<row>_<column>; empty ones left out; gives back the sheet with the grid drawn |
| `rmbg_models` | the background-removal networks (U2-Net, IS-Net, BiRefNet, BEN2 …, the user's own): downloaded, an update, or not; ONNX Runtime's state; where they're kept (`WC3_RMBG_HOME`, else the WC3 extension's global storage of VS Code: shared with it) |
| `rmbg_download` | a network and ONNX Runtime for the system (PyPI's official wheel, its library taken out) downloaded, hashes checked |
| `image_rmbg` | a picture without its background (rmbg-rs, in process): threshold, binary, a sticker's outline; `<name>.nobg.png` by default; the picture's mask kept, so trying other settings runs no network |
| `icon_sets` | a project's icon sets: the built-in ones and its own, their parameters and variants |
| `icon_preview` | a picture made into icons by a set (given, else its `.bni`, else `[icons] set=`): each variant as a picture, with its path in the map |

## Reference: Frame files

| Tool         | What it does |
|--------------|------|
| `fdf_frames` | a frame file's frames as a tree (kind, type, name, what it inherits, `WITHCHILDREN`, line), from disk or a map; or with `name` a frame in every `.fdf` the layers have (the game's and the map's): its file, line, type, inheritance and text. Problems are `code_check`'s |

## Reference: Projects

A project's settings, its `wc3.bni` (see the wc3-rs README, "Projects").

| tool            | does |
|-----------------|------|
| `project_info`  | the settings of the project a file or folder is in: game folders and roots (each a folder, a map or missing), sources, exclusions, builds, dialect, lint, the settings' problems, the text; and where the editor's files (`UI\TriggerData.txt` ...) and their patches come from |
| `project_write` | writes a `wc3.bni`, or its `wc3.local.bni` (one person's own; its sections replace `wc3.bni`'s whole), made if missing, after reading it as the editor does: errors with their lines and nothing written, warnings with what was written |
| `map_check_we` | our tools checked by a map: the original World Editor (wc3-we) saves it, then each file of it read and written again, `war3map.wpm` and `war3map.mmp` made anew and the built `war3map.j` are compared with its own; what differs, by file and function |
| `project_build` | builds a project's map, a `[build]` of its `wc3.bni` (see wc3-rs's README, "Building a map"): the roots' files and `war3map.j` made anew; where it went, or every error and nothing written; written with `errors` when its script has some that don't stop it (AngelScript's `ExecuteFunc` of a name that can't be worked out) |
| `test_map` | World Editor's Test Map: the project's map built, copied into the game's folder as `Maps\Test\WorldEditTestMap.w3x`, the game started with it (`War3.exe -loadfile`, or `[test] command=`); only when the user asks, it runs the game |
| `ui_start` | Edit UI: Test Map with wc3-run's layers view and the WC3 extension's tab of the game's frames in VS Code, through its bridge (`ui.start`); only when the user asks; waits for the game's frames |
| `ui_frames` | the running game's frames (id, name, class, parent, shown, rectangle, text; `find`, `shown`, `limit`), or one in full (points, size, textures, model, text, children) |
| `ui_set` | a frame changed in the running game by its own functions: points (all, set again), size, shown, text, textures (a backdrop's background and edge, a texture region's file), a sprite's model; the frame as it's laid out then; the change in `ui_code`'s code |
| `ui_select` | a frame selected in the tab and lit in the layers view, for the user to see |
| `ui_code` | the JASS (`BlzFrame*`) and FDF of the changes made in Edit UI |

## Reference: Code

The project's code checked as the editor checks it: the wc3-rs server's
project model, loaded in process for the project, so what comes back is
what VS Code shows.

| tool         | does |
|--------------|------|
| `code_check` | every problem of a project's code (JASS, Zinc, Lua, AngelScript): parse errors, lint with the project's `[lint]`, and each JASS name and type checked against the whole project and the game's scripts it runs with (`unknown-name`, `argument-count`, `type-mismatch`, `array-access`, `constant-assignment`), so a problem between files shows; one file's only, errors only, a limit |
| `code_fix` | a JASS file fixed as the editor's Fix button does (`wc3_server::fix`): a source with the code it goes with, a map's `war3map.j` alone and strict; the project's `[fix]` and lint respected; written back (UTF-8 files only), or with `dry_run` the files, their lines and each fix's count |
| `code_format` | a file formatted as the editor does (JASS and vJASS in the project's dialect, Zinc, AngelScript): each line moved to its level, none added or removed; written back, or with `dry_run` the lines shown; `indent`, a range of lines |
| `jass_rename`  | renames a symbol of a project's code everywhere it means it, as the editor's rename does (the wc3-rs server's `rename`, in process): every file of the project, a map's custom script (`war3map.wct`, written back as its bytes) and scripts inside maps too (not a map's `war3map.j`: an earlier build's, strict JASS, apart), scopes and shadowing respected; refused with the reason and nothing written (a native or the game's, declared nowhere, a member of several structs, a bad or taken name, a map that can't be written, a file that isn't UTF-8; a trigger's `InitTrig_`: the trigger is renamed instead); a map's `war3map.j` is renamed in alone (a hotfix: a name only there, or `file` naming it), never along with the project's code, its copy of a source's name staying till the next build; `file`/`line` pick a declaration when several have the name; `dry_run` |
| `jass_build`   | builds JASS files (or a folder's) into one script the game reads, with `wc3-build`: this toolchain's JASS made the game's, `main` and `config` merged, globals and functions sorted (a cycle through `TriggerEvaluate`), locals to the top; with `uglify`, shorter names (everything the game doesn't need as it is renamed `a`, `b` ...); written to `out` or given back; errors with their file and line |
| `jass_natives` | what the game's scripts declare as a project sees them (`common.j`, `Blizzard.j`, `common.ai` through its `game=` and roots, the last found winning: UjAPI's `common.j` over the game's): natives, functions, globals, each with its declaration, script, line and the comment above it; by a part of the name (the exact name first) or of the comment, by kind or script |
| `code_definition` | where a name is declared, as Go to Definition finds it (the wc3-rs server's `index`, in process: scopes, shadowing, members, namespaces): each declaration's file, line, column, kind, namespace, its line of code and the comment above it; a native or a `Blizzard.j` function too (`game`). By `name` (`file`/`line` pick the declaration when several symbols have it: a global and a local, members of two structs), or by a place (`file`, `line`, `col`): what that very name there means |
| `code_references` | every place a symbol is used, its declarations among them, as Find All References finds them (by meaning, not text), with its line of code, counted by file; a native's uses in the project (the game's scripts' with `game`); a name declared more than once and matched by its name (a struct's member: what a value's struct is isn't known) says so; paged |
| `code_symbols` | declarations: a file's, as the outline (`file`), or the project's by a part of the name, any case, the exact one first (`query`), by `kind`; parameters and locals with `locals`, the game's scripts with `game`, a build's `war3map.j` with `generated`; paged |

## Reference: Object collections

`.w3o`, World Editor's Export All Object Data, with `w3o-rs`: every kind
of object data in one file. The `obj_` tools work on each kind's file.

| tool        | does |
|-------------|------|
| `w3o_info`  | which kinds it has, how many objects each |
| `w3o_split` | writes each kind's `war3map.w3?` to a folder |
| `w3o_join`  | writes a `.w3o` from the object data in a folder or a map |

## Reference: txt2

XGM's markup (`.txt2` articles and resource pages), with `txt2-rs`. A
text is a file on disk (`path`), one inside a map (`archive`), or the
text itself (`text`). A long article is read by its outline and a part
at a time; changes are made to the file as to any text.

| tool           | does |
|----------------|------|
| `txt2_syntax`  | the markup, every inline and block construct (from `txt2-rs`'s README) |
| `txt2_check`   | blocks without their closing line, closings without an opening, with line and column |
| `txt2_outline` | the parts with their first and last lines: headings, spoilers and their titles, quotes, layouts and columns, code, tables, lists, images, galleries, polls, tiles; nested as in the text |
| `txt2_get`     | one part's source, by title (exact, else the first containing it) or by the line it starts at; a heading's part runs to the next heading of its level |
| `txt2_html`    | the HTML the editor's preview shows: a fragment, or a whole page (`page`), answered or written to `out` |

## Reference: Models

Models (`.mdx`), with [`mdx-rs`](../mdx-rs): a model on disk (`path`),
inside an archive or a map (`archive`), or by its name in the game's
files (through `game` and `roots`, the project's by default).

| tool       | does |
|------------|------|
| `mdx_info` | version, name, extent; geosets (vertices, triangles, material, texture coordinate sets), materials and their layers (filter mode, texture, alpha), textures (a path, or the game's replaceable one: 1 team colour, 2 team glow, 11 cliff ...), sequences (frames, looping), the skeleton (bones and helpers, each one's parent and tracks), the particle emitters, the ribbons, the lights, the other chunks and their sizes |
| `mdx_text` | the model as its text form, MDL: every chunk and field, the tracks' keys, written so it reads back into the same bytes; lines by `offset` and `limit` |
| `mdx_edit` | operations one after another, as Retera's Model Studio's actions (`mdx-rs`'s `edit`): `set_model`, `set_texture`, `set_material`, `set_layer`, `set_sequence`, `delete_sequence`, `rename_node`, `delete_geoset`, `scale`, `translate`, `recalculate_extents`, and the nodes' keys: `set_key` (in frame order, the track made; a rotation in Euler degrees or a quaternion), `delete_key`, `set_track` (interpolation, global sequence), `delete_track`; the skeleton: `add_bone`, `set_parent`, `set_pivot`, `rig` (vertices all, by index, in a box or a bone's, to bones with weights: matrix groups, Reforged's skin); from another model (`from`, `from_archive`): `import_geoset` (bones by name, the missing added, or to one bone; a material of its own, textures found or added), `import_sequence` (by index or name; after the last or at `start`, the same names' keys); `split_geoset`, `add_team_color`, `flip_normals`, `recalculate_normals`, `transform_vertices`, `delete_vertices`, `add_texture`, `add_material`, `add_layer`, `delete_layer`, `set_geoset_material`, `set_geoset_alpha`, `delete_geoset_alpha_key`, `set_emitter`, `add_emitter`, `set_ribbon`, `add_ribbon`, `add_texture_animation`, `delete_texture_animation`, `set_texture_animation_key`, `delete_texture_animation_key`, `set_texture_animation_track`, `set_light`, `add_light`, `set_attachment`, `add_attachment`, `set_camera`, `add_camera`, `delete_camera`, `add_sequence`, `measure_extents`, `delete_node` (read by `mdx-rs`'s `edit::json`, which the model viewer reads its edits with too); what refers to what's changed kept right; one that can't be done: an error, nothing written; to `to` or back to `path`, MDL for a `.mdl` |
| `mdx_export` | a model saved for other tools or the classic game: `gltf` (a `.glb`: geosets, materials with PNG textures, skeleton with attachments, skin, animations sampled 30 a second; what glTF can't say left out and said) or `classic` (a Reforged model as version 800, its textures beside it as BLP) or `reforged` (a classic model in Reforged's format, 1100, the legacy shader) |
| `mdx_write` | a model from MDL: the whole text, or lines `from_line..to_line` of the model's text (as `mdx_text` numbers them) replaced, so a long model's part changes without all of it sent; an error at its line writes nothing |


## Reference: code checking

`code_check` gives syntax and semantics (unknown function, variable or
type; wrong argument count; wrong type by `common.j`'s `handle` tree;
across the project's files) and lint by the project's `[lint]`;
`jass_natives` lists natives and `Blizzard.j`'s functions from `game=`
with their doc comments (UjAPI's `common.j` has them); `jass_rename` is
the editor's rename (by name, plus file and line when several declare it).
Two kinds of checking, because the build sorts functions around JASS's
declare-before-call:

- **strict:** `war3map.j` as the game reads it (group `strict`'s rules are
  errors, `call-before-declaration` among them; a `local` after a statement
  is to join it). A build's or a map's `war3map.j`, its `.ai` and `.pld`,
  checked alone with the game's files only (the game has no imports). A
  builder of one's own: `code_check`'s `strict` takes the files it glues,
  in order, as one script, each problem at its own file and line
  (`jass_rs::strict::check`).
- **jass-vm:** the project's sources (the build orders functions; locals
  go anywhere). A project can still turn `strict` on in `[lint]`; a tool
  can ask for either.

## Reference: WarRaft

`warraft_upload`: models and textures on disk (`paths`: files, folders)
uploaded to warraft.org's asset store as the user (`POST /api/files`, `X-As: asset`), as the VS
Code extension's "Publish asset": `wc3_server::asset_upload::plan` gives
the files, models' portraits beside them and every file they name (what's
named uploaded first, `X-Asset-Files` naming them). The site takes them
apart (`POST /api/bundles/pack`, website-rs README "Bundles"; `fill`,
`icons`: the person's choices). Gives the files, the elements, what's
missing and `post`, the post's text with its `<files>` and `<bundle>`s;
the post is made by the
site's own MCP (`create_post`: this one reads the disk, the site's
can't). Signing in: the site's OAuth (website-rs README "Assistants"),
a client registered with a loopback address, the browser opened at
`/oauth/authorize`, the code taken on 127.0.0.1 (5 minutes), PKCE S256;
the token kept per site in the config folder's `wc3/warraft.json`
(0600), signed in again once when the site refuses it. `site`: another
site (one run locally).

`asset_add`: a post's model or texture (its address, the look picked
there) in a project's map: `GET /api/posts/<id>/assets` gives the sections
of `assets.bni` (website-rs README "`assets.bni`"), the files they name
and this computer lacks are downloaded (`GET /api/assets/<key>`, no
signing in), each checked against its key, then the sections written
(`wc3_server::assets`). Given: each one's `reference` (`bundle:<hash>`),
what the object data and the code name it by. `project_build` and `test_map` download what's
lacking first (`fetch`; nothing lacking: no network). `WARRAFT_URL`:
another site.

### Reference: a script taken apart and run (`script.rs`)

- **`jass_tree`:** a JASS file's functions (a map's `war3map.j` read
  as strict JASS, the game's: `this` a name; another file by its header): calls (the file's own, `api`
  the rest), `function F` references, globals read and set, callers, and
  the anonymized tree (parameters `P0..`, locals `L0..`; `anonymize=all`
  also functions `F0..`, globals `G0..`, and a string that's a
  function's name whole, `ExecuteFunc("F0")`), its hash. `inline`: a call of a
  value-only function taking nothing (`return e`, or World Editor's
  guards-and-return condition, folded to `and`/`or`) is its value;
  `set <local> = null` and `= null` initializers out unless `nulls`.
  `with`: two files' functions the same / changed / moved / only in one;
  `function` with it: both trees and a line diff.
- **`jass_state`:** `wc3_build::bytecode::strict` of common.j, Blizzard.j
  and the script, run on jass-vm (globals, `config`, `main`, then
  `seconds` of the game's time) with `Virtual`, a host with no game: an
  object per native that makes one, named at the end by the global
  holding it, else by the call that made it (objects inside by their
  names), the same names told apart by what was done to them (`#1`,
  `#2`), so order and handle numbers never matter; a call goes on its
  first object, else on nothing (`world`). Natives that read (`Get*`,
  `Convert*`, `Is*`, `Player` ...) give one object per call; numbers and
  strings worked out (`StringHash` the game's: jass-rs `string_hash`),
  `GetRandom*` the lowest, the rest zero.
  - **Hashtables** keep values by table, parent and child key, and kind
    (integer, real, boolean, string, handle apart, as the game: `LoadInteger`
    after `SaveReal` gives 0): `Save*`, `Load*`, `HaveSaved*`,
    `RemoveSaved*`, `FlushChildHashtable`, `FlushParentHashtable`. A save
    is also a call on the table (its state).
  - **The map:** units, destructables, items (type, owner, place,
    facing, alive; `CreateUnit*`, `Kill*`, `Remove*`, `SetUnitX` ...),
    locations, rects (`GetWorldBounds` everything: the bounds aren't
    known). Enumerations find them (`GroupEnumUnitsOfPlayer`, `...InRect`,
    `...InRange(OfLoc)`, `...Counted`, `EnumDestructablesInRect`,
    `EnumItemsInRect`; filters run, the group emptied first) in the
    order of their places (x, y, type), never of their making: a build
    may make them in another order. A unit's life 100 alive, 0 dead; of
    its types only dead is known.
  - **Groups and forces** keep members (`ForGroup`, `ForForce`,
    `FirstOfGroup` ...); their calls and letting temporaries go
    (`DestroyGroup`, `RemoveLocation` ...) and enumerations' calls aren't
    the state (`bookkeeping`): a group a map's global holds (not
    Blizzard.j's `bj_`) shows its members at the end.
  - **Time:** a queue by time, then order: timers (`TimerStart`, pause,
    resume, elapsed, remaining, `GetExpiredTimer`), triggers' timer
    events (`TriggerRegisterTimerEvent`, `...ExpireEvent`), threads
    waking from `TriggerSleepAction`; triggers fired by events run their
    conditions, then actions, unless disabled (`GetTriggeringTrigger`).
    `pending`: what's still to come. 2,000,000 events at most.
  - **Deaths and regions:** triggers registered for a unit's death
    (`TriggerRegisterUnitEvent` with `EVENT_UNIT_DEATH`), a player's
    units' (`TriggerRegisterPlayerUnitEvent` with
    `EVENT_PLAYER_UNIT_DEATH`, its filter run), a widget's
    (`TriggerRegisterDeathEvent`: a destructable's, the item tables'), a
    region entered or left (`TriggerRegisterEnterRegion`, `...Leave...`;
    regions of rects and 32-cells: `RegionAddRect`, `RegionAddCell` ...).
    A death is `KillUnit`, `KillDestructable` or life set to 0
    (`SetUnitState` of `UNIT_STATE_LIFE`, `SetWidgetLife`,
    `SetDestructableLife`), once; entering is a unit made inside or
    moved over the edge (`SetUnitPosition`, `SetUnitX` ...). They fire in
    the order registered, after the call that caused them, with their
    responses (`GetTriggerUnit`, `GetDyingUnit`, `GetEnteringUnit`,
    `GetLeavingUnit`, `GetTriggerWidget`, `GetTriggerDestructable`,
    `GetTriggeringRegion`, `GetTriggerPlayer`, `GetTriggerEventId`;
    null outside an event, `GetKillingUnit` always: nothing here kills).
  - **Players** (`players`, [`Seat`]: a number is a user named
    `Player N`, or `{id, name, computer}`): theirs are `PLAYING`
    (`GetPlayerSlotState`, the object `ConvertPlayerSlotState(1)` gives),
    a user's or a computer's (`GetPlayerController`), named so
    (`GetPlayerName`); `GetLocalPlayer` is the first user (player 0 with
    none). Every other slot is `EMPTY`, a user's. None by default.
  - **Chat** (`chat`, [`Said`]: `{at, player, text}`, a user in
    `players`, `at` within `seconds`): queued after main (after what main
    set up for that time, in the order given); each message fires its
    player's `TriggerRegisterPlayerChatEvent`s it matches (exact: the
    whole message, else a part; the case ignored; `""` any), in the order
    registered, with `GetTriggerPlayer`, `GetEventPlayerChatString` (what
    was typed), `GetEventPlayerChatStringMatched` (what it matched) and
    `GetTriggerEventId` `ConvertPlayerEvent(96)`; `""` outside one. The
    case ignored is the community's word, not checked in Game.dll yet.
  - **Not modelled:** the other events of the game (a player leaves, a
    unit is attacked, casts, picks an item), orders, abilities.
  - **`with`, compared** (`compare`): first the names `with` has for
    what `path` names otherwise (`renames`: two builds' private names,
    `Lib__x` / `Lib_x`), paired by the functions whose `anonymize=all`
    trees are the same (a function of the same name in both, or the one
    function of its tree among those in one script only, or among those
    of one tree the one named alike but for underscores), their trees'
    `G`/`F` names by place, each with the one it's paired with most, both
    ways, never a name both declare; in rounds (a pair found tells the
    functions it names apart) till nothing new; last, of the names left,
    one alike but for underscores, the only one so on each side (a
    constant no paired function reads). `with`'s state is said with those
    names (outside strings, and a string that's a name whole).
    Objects made alike (`X #1`, `X #2`) are paired by their calls with the
    numbers taken out, whatever their numbers, the rest by order (other
    calls), and globals holding them compared through that pairing. A
    build's machinery (`machinery`: JassHelper's `si__`, `st__`, `sa__`,
    `f__`, `jasshelper__`, wc3-build's `wcb__`; globals, the objects
    they hold and those made of its functions, `Condition(function
    sa__S_m)`) is left out unless asked; struct instances are paired
    (`pair_instances`): families from the scripts (`families`: each
    `s__S_deallocate` and the free list `si__R_V` it reads or sets; an
    array member's array, `s__S_f[x * k + ...]`, not an instance's own),
    each live instance (`si__R_V[i]` -1, up to `si__R_I`) a record of its
    fields `s__S_f[i]` (not its type: builds number types otherwise);
    records aligned in making order (Myers' diff), first by what isn't an
    integer, then by all with there's instances said as here's, those
    left between paired by what isn't an integer (a counter differs after
    one made in one only); which family a field's or global's integers are
    is voted (the family whose pairing says more than half of those that
    differ), in rounds till nothing changes. `instances` gives each
    family's counts, how many paired are renumbered, those in one only;
    globals compare there's under here's numbers. `renames: false` compares the
    names as they are.
- **Found with it (2026-12-15), Diablo III beta, World Editor's
  `war3map.j` against wc3-build's:** the same 17,058 objects, world
  calls and globals after 10 minutes of the game's time (units
  enumerated, timers run), but for: 11 units' facing in the
  third decimal (`269.642` World Editor, `269.643` ours; over the 108
  Blizzard maps 1.5% of facings, always a value on the half: World Editor
  prints from its own degrees, not from the `.doo`'s radians, and no
  formula of the radians gives its digits); 12 `ForGroupBJ` of a new group
  lowered to a `FirstOfGroup` loop with the group destroyed (the build's
  leak fix), 4 globals of its own for the same in destructable
  enumerations.

