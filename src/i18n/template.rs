use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const TEMPLATE: &str = "po/quadra.pot";

#[test]
fn template_lists_every_marked_string() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let generated = template(root);
    if env::var_os("UPDATE_POT").is_some() {
        fs::write(root.join(TEMPLATE), &generated).unwrap();
    }
    assert_eq!(
        fs::read_to_string(root.join(TEMPLATE)).unwrap_or_default(),
        generated,
        "run `UPDATE_POT=1 cargo test template` and commit {TEMPLATE}"
    );
}

fn template(root: &Path) -> String {
    let mut sources = Vec::new();
    collect(&root.join("src"), &mut sources);
    sources.sort();

    let mut order = Vec::new();
    let mut references: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in sources {
        let name = file.strip_prefix(root).unwrap().display().to_string();
        let source = fs::read_to_string(&file).unwrap();
        for id in marked(&source) {
            let places = references.entry(id.clone()).or_default();
            if places.is_empty() {
                order.push(id);
            }
            if !places.contains(&name) {
                places.push(name.clone());
            }
        }
    }

    let header = "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n";
    order.iter().fold(header.to_owned(), |mut text, id| {
        text.push('\n');
        for place in &references[id] {
            text.push_str(&format!("#: {place}\n"));
        }
        text.push_str(&format!("msgid {}\nmsgstr \"\"\n", quote(id)));
        text
    })
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.ends_with("i18n") || path.ends_with("i18n.rs") {
            continue;
        }
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

fn marked(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in ["tr!(", "tr_noop!("] {
        for (position, _) in source.match_indices(marker) {
            let preceded_by_name = source[..position]
                .chars()
                .next_back()
                .is_some_and(|character| character.is_alphanumeric() || character == '_');
            let argument = source[position + marker.len()..].trim_start();
            if let Some(literal) = argument.strip_prefix('"').filter(|_| !preceded_by_name) {
                found.push((position, unescape(literal)));
            }
        }
    }
    found.sort();
    found.into_iter().map(|(_, id)| id).collect()
}

fn unescape(literal: &str) -> String {
    let mut characters = literal.chars().peekable();
    let mut plain = String::new();
    while let Some(character) = characters.next() {
        match character {
            '"' => break,
            '\\' => match characters.next() {
                Some('n') => plain.push('\n'),
                Some('t') => plain.push('\t'),
                Some('u') => {
                    let code: String = characters
                        .by_ref()
                        .skip(1)
                        .take_while(|&digit| digit != '}')
                        .collect();
                    plain.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                }
                Some('\n') => while characters.next_if(|next| next.is_whitespace()).is_some() {},
                Some(other) => plain.push(other),
                None => break,
            },
            other => plain.push(other),
        }
    }
    plain
}

fn quote(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t");
    format!("\"{escaped}\"")
}
