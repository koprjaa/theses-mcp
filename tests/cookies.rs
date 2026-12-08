// Project: theses-mcp
// File: tests/cookies.rs
// Description: Regressions for the cookie store: file handling, host matching and Secure cookies.
// Author: Jan Alexandr Kopřiva
// License: AGPL-3.0-or-later
mod common;

use common::Mock;
use reqwest::cookie::CookieStore;
use reqwest::header::HeaderValue;
use theses_mcp::Theses;
use theses_mcp::http::{Cookie, Jar, domain_matches};

fn store(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("theses-mcp-fixes-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn cookie(domain: &str) -> Cookie {
    Cookie {
        name: "s".into(),
        value: "1".into(),
        domain: domain.into(),
    }
}

#[test]
fn the_cookie_file_is_replaced_whole_and_private() {
    let dir = store("atomic");
    let t = Theses::new(Mock::new(|_| unreachable!()), dir.clone(), None);
    t.store_session("a.cz", &[cookie("a.cz")]).unwrap();
    t.store_session("b.cz", &[cookie("b.cz")]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("cookies.json")).unwrap()).unwrap();
    assert!(saved["a.cz"].is_array() && saved["b.cz"].is_array());
    assert!(!dir.join("cookies.json.tmp").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.join("cookies.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unreadable_cookie_file_is_kept_aside_not_overwritten() {
    let dir = store("broken");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cookies.json"), r#"{"a.cz": [{"name":"s","#).unwrap();
    let t = Theses::new(Mock::new(|_| unreachable!()), dir.clone(), None);
    t.store_session("b.cz", &[cookie("b.cz")]).unwrap();
    assert!(
        std::fs::read_to_string(dir.join("cookies.json.bad"))
            .unwrap()
            .contains("a.cz")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_browser_cookie_is_taken_for_the_host_and_its_parents_only() {
    assert!(domain_matches("is.slu.cz", ".slu.cz"));
    assert!(domain_matches("theses.cz", "theses.cz"));
    assert!(!domain_matches("theses.cz", "ses.cz"));
}

#[test]
fn a_secure_cookie_does_not_travel_over_http() {
    let jar = Jar::default();
    let url = url::Url::parse("https://is.school.cz/").unwrap();
    let headers = [
        HeaderValue::from_static("s=1; Secure; Domain=school.cz"),
        HeaderValue::from_static("p=2; Domain=school.cz"),
        HeaderValue::from_static("__Host-h=3"),
    ];
    jar.set_cookies(&mut headers.iter(), &url);
    let plain = url::Url::parse("http://is.school.cz/").unwrap();
    assert_eq!(jar.cookies(&plain).unwrap().to_str().unwrap(), "p=2");
    let secure = jar.cookies(&url).unwrap();
    assert!(secure.to_str().unwrap().contains("s=1"));
}

#[test]
fn two_sessions_saved_at_once_are_both_kept() {
    // an AI client may call use_cookie for two schools in parallel; the later write must not
    // drop the host the other one just saved
    for round in 0..20 {
        let dir = store(&format!("parallel-{round}"));
        let t = std::sync::Arc::new(Theses::new(
            Mock::new(|_| unreachable!()),
            dir.clone(),
            None,
        ));
        let hosts: Vec<String> = (0..8).map(|i| format!("h{i}.cz")).collect();
        let workers: Vec<_> = hosts
            .iter()
            .cloned()
            .map(|h| {
                let t = t.clone();
                std::thread::spawn(move || t.store_session(&h, &[cookie(&h)]).unwrap())
            })
            .collect();
        for w in workers {
            w.join().unwrap();
        }
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("cookies.json")).unwrap())
                .unwrap();
        for h in &hosts {
            assert!(saved[h].is_array(), "round {round}: {h} lost from {saved}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_cookie_file_that_is_not_text_is_kept_aside_not_overwritten() {
    // read_to_string fails on bytes that are not UTF-8; that used to pass for "no file"
    let dir = store("binary");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cookies.json"), b"{\"a.cz\": \xff\xfe}").unwrap();
    let t = Theses::new(Mock::new(|_| unreachable!()), dir.clone(), None);
    t.store_session("b.cz", &[cookie("b.cz")]).unwrap();
    assert!(dir.join("cookies.json.bad").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_session_the_user_attached_does_not_travel_over_http() {
    // a record may link to http://, and a redirect may drop to it; the user's own login
    // (THESES_COOKIES, cookies.json, use_cookie, login) must not go out in clear text
    let jar = Jar::default();
    jar.attach(&Cookie {
        name: "JSESSIONID".into(),
        value: "secret".into(),
        domain: "dspace.school.cz".into(),
    });
    let plain = url::Url::parse("http://dspace.school.cz/").unwrap();
    assert!(jar.cookies(&plain).is_none());
    let secure = url::Url::parse("https://dspace.school.cz/").unwrap();
    assert_eq!(
        jar.cookies(&secure).unwrap().to_str().unwrap(),
        "JSESSIONID=secret"
    );
}
