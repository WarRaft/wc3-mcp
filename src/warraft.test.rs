use super::*;

fn file(name: &str, text: &str) -> String {
    let dir = std::env::temp_dir().join(format!("wc3-warraft-post-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p.display().to_string()
}

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn files_made_posts() {
    let (a, b, c) = (file("a.md", "<title>A</title>\n\nОдин"), file("b.md", "<title>B</title>\n\ntwo\n"), file("c.md", "<title>C</title>\n<reply>cccccccccccccccccccccccc</reply>\n\nthree"));
    let mut sent = Vec::new();
    let mut ask = |m: &str, p: &str, v: Option<&Value>| {
        sent.push((m.to_string(), p.to_string(), v.cloned().unwrap_or_default()));
        Ok(json!({ "id": if sent.len() == 1 { A.to_string() } else { format!("{:024x}", sent.len()) } }))
    };
    let r = post_files(&json!({ "thread": true, "posts": [{ "path": a }, { "path": b }, { "path": c }] }), "https://x", &mut ask).unwrap();
    assert_eq!(r["posts"][0]["url"], format!("https://x/post/{A}"));
    assert_eq!(r["posts"][2]["done"], "posted");
    assert!(sent.iter().all(|s| s.0 == "POST" && s.1 == "/api/posts"));
    assert_eq!(sent[0].2["text"], "<title>A</title>\n\nОдин");
    assert_eq!(sent[1].2["text"], format!("<reply>{A}</reply>\n<title>B</title>\n\ntwo"));
    // Its own <reply> kept.
    assert_eq!(sent[2].2["text"].as_str().unwrap().matches("<reply>").count(), 1);
}

#[test]
fn a_post_changed_and_an_error_after() {
    let (a, b) = (file("d.md", "same"), file("e.md", "new"));
    let mut sent = Vec::new();
    let mut ask = |m: &str, p: &str, v: Option<&Value>| {
        sent.push((m.to_string(), p.to_string(), v.cloned().unwrap_or_default()));
        if m == "GET" { Ok(json!({ "text": "same", "rev": 3 })) } else if v.unwrap()["rev"] == 3 { Ok(json!({})) } else { Err("429 slower".to_string()) }
    };
    let url = format!("https://x/post/{A}?look=1#h");
    let r = post_files(&json!({ "posts": [{ "path": a, "id": url }, { "path": b, "id": A }, { "path": b }] }), "https://x", &mut ask).unwrap();
    assert_eq!((&r["posts"][0]["done"], &r["posts"][1]["done"]), (&json!("unchanged"), &json!("changed")));
    assert_eq!(r["stopped"]["error"], "429 slower");
    assert_eq!(sent.iter().filter(|s| s.0 == "PUT").count(), 1);
    // Nothing posted if a file isn't there or an id is wrong.
    let mut no = |_: &str, _: &str, _: Option<&Value>| panic!("asked");
    assert!(post_files(&json!({ "posts": [{ "path": b }, { "path": "/no/such.md" }] }), "https://x", &mut no).is_err());
    assert!(post_files(&json!({ "posts": [{ "path": b, "id": "12" }] }), "https://x", &mut no).is_err());
}

#[test]
fn an_answer_changed_stays_one() {
    let (a, b) = (file("f.md", "<title>B</title>\n\nnew"), file("g.md", "<title>B</title>\n\nold"));
    let was = format!("<reply>{A}</reply>\n<title>B</title>\n\nold");
    let mut put = Vec::new();
    let mut ask = |m: &str, _: &str, v: Option<&Value>| {
        if m == "PUT" {
            put.push(v.unwrap()["text"].as_str().unwrap().to_string());
        }
        Ok(json!({ "post": { "text": was, "rev": 1 } }))
    };
    let r = post_files(&json!({ "thread": true, "posts": [{ "path": b, "id": A }, { "path": a, "id": A }] }), "https://x", &mut ask).unwrap();
    assert_eq!((&r["posts"][0]["done"], &r["posts"][1]["done"]), (&json!("unchanged"), &json!("changed")));
    assert_eq!(put, [format!("<reply>{A}</reply>\n<title>B</title>\n\nnew")]);
}
