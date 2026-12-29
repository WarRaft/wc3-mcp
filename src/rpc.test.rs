use super::*;

fn ask(msg: Value) -> Value {
    serde_json::from_str(&handle(&msg.to_string()).expect("an answer")).unwrap()
}

#[test]
fn initialize_and_list() {
    let a = ask(
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26", "capabilities": {}}}),
    );
    assert_eq!(a["id"], 1);
    assert_eq!(a["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(a["result"]["serverInfo"]["name"], "wc3-mcp");
    assert!(a["result"]["capabilities"]["tools"].is_object());
    let names: Vec<String> =
        ask(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
    let want = "slk_info slk_read slk_get slk_set slk_lint \
                mpq_info mpq_list mpq_read mpq_extract mpq_verify mpq_create mpq_add mpq_remove mpq_rename casc_list casc_read \
                obj_list obj_get obj_text obj_check obj_set obj_new obj_delete obj_values obj_find game_read game_find game_path game_missing blp_image blp_write image_edit image_grid_cut mdx_frames rmbg_models rmbg_download image_rmbg icon_sets icon_preview screen_transitions screen_transition_code project_new map_new map_info map_names map_to_folder map_text map_check_we fdf_frames wai_text wai_script wai_write \
                wts_list wts_get wts_resolve wts_set wts_lint \
                w3c_list w3c_set w3c_new w3c_delete \
                w3e_info w3e_image w3e_brush w3e_tiles map_resize map_derive w3e_points w3e_set w3i_text w3i_write w3r_list w3r_set w3r_new w3r_delete w3s_list w3s_set w3s_new w3s_delete wpm_info wpm_image wpm_cells wpm_set \
                imp_list imp_text imp_write mmp_list mmp_text mmp_write w3g_text w3g_write wct_text wct_write wct_extract shd_image game_play warraft_upload warraft_post warraft_previews asset_add \
                doo_list doo_get doo_set doo_new doo_delete wtg_list wtg_get wtg_set wtg_new wtg_delete wtg_text wtg_write \
                trg_extract trg_list trg_read trg_check trg_jass trg_functions trg_types trg_write trg_rename trg_variable \
                w3o_info w3o_split w3o_join txt2_syntax txt2_check txt2_outline txt2_get txt2_html mdx_info mdx_text mdx_edit mdx_write mdx_export project_info project_write project_build test_map ui_start ui_frames ui_set ui_undo ui_shot ui_click ui_select ui_code editor_do code_check code_format code_fix code_merge jass_split jass_rename code_move code_extract code_extract_local code_inline code_natives code_cut jass_build jass_natives code_definition code_references code_symbols jass_tree jass_state tool_help";
    assert_eq!(names, want.split_whitespace().collect::<Vec<_>>());
}

#[test]
fn notifications_errors_and_failed_calls() {
    assert_eq!(
        handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string()),
        None
    );
    assert_eq!(
        ask(json!({"jsonrpc": "2.0", "id": "x", "method": "nope"}))["error"]["code"],
        -32601
    );
    assert_eq!(
        ask(json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}))["result"],
        json!({})
    );
    let a: Value = serde_json::from_str(&handle("{oops").unwrap()).unwrap();
    assert_eq!(a["error"]["code"], -32700);
    // A tool that fails answers with isError, for the model to read.
    let a = ask(
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "slk_info", "arguments": {"path": "/nonexistent.slk"}}}),
    );
    assert_eq!(a["result"]["isError"], true);
    assert!(
        a["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("/nonexistent.slk: ")
    );
}

fn call_tool(name: &str, args: Value) -> Value {
    ask(json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": name, "arguments": args}}))["result"].clone()
}

#[test]
fn short_descriptions_and_help() {
    assert_eq!(short("Builds a map (a [build]. Its first.). More here."), "Builds a map (a [build]. Its first.).");
    assert_eq!(short("Runs `a.b. c` there. More."), "Runs `a.b. c` there.");
    assert!(short("Starts the game. Do it only when the user asks.").ends_with("Run it only when the user asks."));
    let listed = ask(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let code_fix = listed["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "code_fix").unwrap().clone();
    let r = call_tool("tool_help", json!({"names": ["code_fix"]}));
    let full = serde_json::from_str::<Value>(r["content"][0]["text"].as_str().unwrap()).unwrap()["code_fix"].as_str().unwrap().to_string();
    assert!(full.len() > code_fix["description"].as_str().unwrap().len());
    let r = call_tool("tool_help", json!({"task": "rename a function everywhere"}));
    let found: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(found["tools"].as_array().unwrap().iter().take(3).any(|t| t["name"] == "jass_rename"), "{found}");
    assert_eq!(found["steps"], Value::Null);
    // A usual task: its steps, and the tools that do them among the first.
    let r = call_tool("tool_help", json!({"task": "make a project from a map, take the script apart"}));
    let found: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(found["steps"][0].as_str().unwrap().starts_with("project_new "), "{found}");
    let names: Vec<&str> = found["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"project_new") && !names.contains(&"blp_image"), "{names:?}");
    // Every tool a flow names is one.
    for (_, steps) in FLOWS {
        for s in steps {
            let first = s.split([' ', ':', ',']).next().unwrap();
            assert!(all_tools().iter().any(|t| t["name"] == first), "{first}");
        }
    }
    let r = call_tool("tool_help", json!({"group": "code"}));
    assert!(r["content"][0]["text"].as_str().unwrap().contains("code_check"));
}

#[test]
fn unknown_parameters_refused_with_the_right_one() {
    let r = call_tool("mpq_list", json!({"archive": "/x.w3x"}));
    assert_eq!(r["isError"], true);
    let text = r["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("`archive` (`path`?)"), "{text}");
}
