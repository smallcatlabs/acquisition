//! One keychain item, written, read or deleted through the `keyring`
//! crate, with the time the call took: a prompt is seconds of a
//! person's time, an answer with none is milliseconds.

use std::time::Instant;

pub fn run(who: &str) {
    let a: Vec<String> = std::env::args().collect();
    let (Some(verb), Some(service), Some(user)) = (a.get(1), a.get(2), a.get(3)) else {
        eprintln!("usage: {who} write|read|delete <service> <user>");
        std::process::exit(2);
    };
    let t = Instant::now();
    let result = keyring::Entry::new(service, user).and_then(|e| match verb.as_str() {
        "write" => e
            .set_password("no secret: a value for a test")
            .map(|()| "written".to_owned()),
        "read" => e.get_password().map(|v| format!("read {} bytes", v.len())),
        "delete" => e.delete_credential().map(|()| "deleted".to_owned()),
        _ => Ok("unknown verb".to_owned()),
    });
    let ms = t.elapsed().as_millis();
    match result {
        Ok(what) => println!("{who} {verb}: ok, {what}, {ms} ms"),
        Err(e) => println!("{who} {verb}: refused ({e}), {ms} ms"),
    }
}
