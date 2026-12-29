use crate::i18n::tr;
use anyhow::{Context, bail};
use std::ops::Range;

const SETTINGS_ITEM_CLASS: &str = "UserGameSettings";
const COMMENT: (&str, &str) = ("<!--", "-->");
const CHARACTER_DATA: (&str, &str) = ("<![CDATA[", "]]>");
const DECLARATION: (&str, &str) = ("<?", "?>");
const VECTOR_TAG: &str = "Vector2";
const PROPERTIES_TAG: &str = "Properties";

#[derive(Debug)]
pub struct Property<'a> {
    pub kind: &'a str,
    pub component: Option<&'a str>,
    pub name: &'a str,
    pub value: Range<usize>,
}

struct OpenElement<'a> {
    tag: &'a str,
    attributes: &'a str,
    content_start: usize,
    has_markup_inside: bool,
}

impl OpenElement<'_> {
    fn is_settings_item(&self) -> bool {
        self.tag == "Item" && attribute(self.attributes, "class") == Some(SETTINGS_ITEM_CLASS)
    }
}

pub fn settings_properties(xml: &str) -> anyhow::Result<Vec<Property<'_>>> {
    let mut open: Vec<OpenElement> = Vec::new();
    let mut properties = Vec::new();
    let mut found_settings = false;
    let mut closed_root = false;
    let mut position = 0;

    while let Some(offset) = xml[position..].find('<') {
        let start = position + offset;
        let markup = &xml[start..];

        if let Some((opening, closing)) = [COMMENT, CHARACTER_DATA, DECLARATION]
            .into_iter()
            .find(|(opening, _)| markup.starts_with(opening))
        {
            let length = markup[opening.len()..]
                .find(closing)
                .context(tr!("The file ends in the middle of a section."))?;
            if let Some(element) = open.last_mut() {
                element.has_markup_inside = true;
            }
            position = start + opening.len() + length + closing.len();
            continue;
        }

        let length = tag_length(markup).context(tr!("The file ends in the middle of a tag."))?;
        position = start + length;
        let inside = &markup[1..length - 1];

        if let Some(tag) = inside.strip_prefix('/') {
            let element = open
                .pop()
                .context(tr!("A tag is closed but was never opened."))?;
            if element.tag != tag.trim_end() {
                bail!("<{}> is closed by </{}>.", element.tag, tag.trim_end());
            }
            closed_root = open.is_empty();
            if !element.has_markup_inside
                && let Some((kind, name, component)) = setting_closed_by(&element, &open)
            {
                properties.push(Property {
                    kind,
                    component,
                    name,
                    value: element.content_start..start,
                });
            }
            continue;
        }

        if let Some(parent) = open.last_mut() {
            parent.has_markup_inside = true;
        }
        let (inside, closes_itself) = match inside.strip_suffix('/') {
            Some(inside) => (inside, true),
            None => (inside, false),
        };
        let (tag, attributes) = inside
            .split_once(|character: char| character.is_ascii_whitespace())
            .unwrap_or((inside, ""));
        if !closes_itself {
            let element = OpenElement {
                tag,
                attributes,
                content_start: position,
                has_markup_inside: false,
            };
            found_settings |= element.is_settings_item();
            open.push(element);
        }
    }

    if !open.is_empty() || !closed_root {
        bail!("{}", tr!("The file is incomplete."));
    }
    if !found_settings {
        bail!(
            "{}",
            tr!(
                "The file has no {SETTINGS_ITEM_CLASS}.",
                SETTINGS_ITEM_CLASS = SETTINGS_ITEM_CLASS
            )
        );
    }
    Ok(properties)
}

fn setting_closed_by<'a>(
    element: &OpenElement<'a>,
    parents: &[OpenElement<'a>],
) -> Option<(&'a str, &'a str, Option<&'a str>)> {
    match parents {
        [.., item, properties] if is_settings_list(item, properties) => {
            Some((element.tag, attribute(element.attributes, "name")?, None))
        }
        [.., item, properties, vector]
            if is_settings_list(item, properties) && vector.tag == VECTOR_TAG =>
        {
            Some((
                vector.tag,
                attribute(vector.attributes, "name")?,
                Some(element.tag),
            ))
        }
        _ => None,
    }
}

fn is_settings_list(item: &OpenElement, properties: &OpenElement) -> bool {
    item.is_settings_item() && properties.tag == PROPERTIES_TAG
}

fn tag_length(markup: &str) -> Option<usize> {
    let mut quote = None;
    for (index, byte) in markup.bytes().enumerate() {
        match (quote, byte) {
            (Some(open_quote), _) if byte == open_quote => quote = None,
            (Some(_), _) => {}
            (None, b'"' | b'\'') => quote = Some(byte),
            (None, b'>') => return Some(index + 1),
            (None, _) => {}
        }
    }
    None
}

fn attribute<'a>(attributes: &'a str, wanted: &str) -> Option<&'a str> {
    let mut rest = attributes;
    loop {
        let (name, after_name) = rest.split_once('=')?;
        let after_name = after_name.trim_start();
        let quote = after_name
            .chars()
            .next()
            .filter(|character| matches!(character, '"' | '\''))?;
        let (value, after_value) = after_name[1..].split_once(quote)?;
        if name.trim() == wanted {
            return Some(value);
        }
        rest = after_value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names<'a>(properties: &[Property<'a>]) -> Vec<&'a str> {
        properties.iter().map(|property| property.name).collect()
    }

    #[test]
    fn finds_only_the_values_of_the_user_game_settings() {
        let xml = r#"<?xml version="1.0"?>
<roblox version="4">
  <Item class="Other"><Properties><int name="Elsewhere">1</int><Vector2 name="Far"><X>1</X></Vector2></Properties></Item>
  <Item class="UserGameSettings" referent="A>B">
    <Properties>
      <!-- <int name="Commented">2</int> -->
      <int name="Plain">3</int>
      <Vector2 name="Pair"><X>5</X><Y>6</Y></Vector2>
      <Vector3 name="Triple"><X>1</X></Vector3>
      <string name="Data"><![CDATA[</Properties><int name="Hidden">4</int>]]></string>
      <string name="Empty"/>
      <bool name='SingleQuoted'>true</bool>
    </Properties>
  </Item>
</roblox>"#;

        let properties = settings_properties(xml).unwrap();

        assert_eq!(
            names(&properties),
            ["Plain", "Pair", "Pair", "SingleQuoted"]
        );
        assert_eq!(&xml[properties[0].value.clone()], "3");
        assert_eq!(properties[2].kind, "Vector2");
        assert_eq!(properties[2].component, Some("Y"));
        assert_eq!(&xml[properties[2].value.clone()], "6");
        assert_eq!(properties[3].kind, "bool");
    }

    #[test]
    fn rejects_files_it_cannot_safely_change() {
        let complete = r#"<roblox><Item class="UserGameSettings"><Properties><int name="A">1</int></Properties></Item></roblox>"#;
        assert!(settings_properties(complete).is_ok());

        for length in 0..complete.len() {
            assert!(
                settings_properties(&complete[..length]).is_err(),
                "{length}"
            );
        }
        assert!(settings_properties("<roblox></roblox>").is_err());
        assert!(settings_properties("<roblox></Item>").is_err());
    }
}
