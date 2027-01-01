use std::collections::HashMap;

pub fn read(source: &str) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    let (mut id, mut text) = (String::new(), String::new());
    let mut in_text = false;
    let mut fuzzy = false;

    for line in source.lines().map(str::trim).chain([""]) {
        if line.is_empty() {
            if !fuzzy && !id.is_empty() && !text.is_empty() {
                entries.insert(id.clone(), text.clone());
            }
            id.clear();
            text.clear();
            (in_text, fuzzy) = (false, false);
        } else if line.starts_with("#,") {
            fuzzy |= line.contains("fuzzy");
        } else if let Some(quoted) = line.strip_prefix("msgid ") {
            id = unquote(quoted);
            in_text = false;
        } else if let Some(quoted) = line.strip_prefix("msgstr ") {
            text = unquote(quoted);
            in_text = true;
        } else if line.starts_with('"') {
            let part = unquote(line);
            if in_text { &mut text } else { &mut id }.push_str(&part);
        }
    }
    entries
}

fn unquote(quoted: &str) -> String {
    let inner = quoted
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or_default();
    let mut characters = inner.chars();
    let mut plain = String::with_capacity(inner.len());
    while let Some(character) = characters.next() {
        if character != '\\' {
            plain.push(character);
            continue;
        }
        match characters.next() {
            Some('n') => plain.push('\n'),
            Some('t') => plain.push('\t'),
            Some('r') => plain.push('\r'),
            Some(other) => plain.push(other),
            None => {}
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_translations_and_skips_unfinished_ones() {
        let entries = read(concat!(
            "msgid \"\"\nmsgstr \"Language: fr\\n\"\n\n",
            "#: a.rs:1\nmsgid \"Say \\\"hi\\\"\\n\"\n\"there\"\nmsgstr \"Dis \\\\o/\"\n\n",
            "#, fuzzy\nmsgid \"Play\"\nmsgstr \"Jouer\"\n\n",
            "msgid \"Stop\"\nmsgstr \"\"\n",
        ));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries["Say \"hi\"\nthere"], "Dis \\o/");
    }
}
