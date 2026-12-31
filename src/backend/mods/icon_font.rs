use super::icons::Rgb;
use super::quadra_logo::{self, Point};
use std::ops::Range;
use ttf_parser::{Face, GlyphId};

const LOGO_GLYPHS: [&str; 2] = ["tilt", "indicator-tilt"];
const TABLE_DIRECTORY_START: usize = 12;
const TABLE_RECORD_SIZE: usize = 16;
const COLOR_LAYERS_HEADER_SIZE: u32 = 14;
const BASE_GLYPH_RECORD_SIZE: u32 = 6;
const CHECKSUM_ADJUSTMENT: Range<usize> = 8..12;
const CHECKSUM_OF_A_WHOLE_FONT: u32 = 0xB1B0_AFBA;
const LONG_OFFSETS_FLAG: Range<usize> = 50..52;
const MOST_POINTS: Range<usize> = 6..8;
const MOST_CONTOURS: Range<usize> = 8..10;
const GLYPH_BOUNDS: Range<usize> = 2..10;
const POINT_ON_CURVE: u8 = 1;
const STANDARD_NAMES: u16 = 258;

type Table = ([u8; 4], Vec<u8>);

pub fn restyled(font: &[u8], color: Option<Rgb>, has_quadra_logo: bool) -> Option<Vec<u8>> {
    let face = Face::parse(font, 0).ok()?;
    let mut tables = tables_of(font)?;
    if has_quadra_logo {
        for name in LOGO_GLYPHS {
            if let Some(glyph) = glyph_named(table(&mut tables, b"post")?, name) {
                draw_logo(&mut tables, &face, glyph)?;
            }
        }
    }
    if let Some(color) = color {
        tables.retain(|(tag, _)| tag != b"COLR" && tag != b"CPAL");
        tables.push((*b"COLR", one_layer_per_glyph(face.number_of_glyphs())));
        tables.push((*b"CPAL", one_color_palette(color)));
        tables.sort_by_key(|(tag, _)| *tag);
    }
    built_font(font.get(..4)?, tables)
}

fn glyph_named(names: &[u8], wanted: &str) -> Option<GlyphId> {
    let count = usize::from(u16::from_be_bytes(names.get(32..34)?.try_into().ok()?));
    let (name_numbers, mut names) = names.get(34..)?.split_at_checked(count * 2)?;
    let mut number = STANDARD_NAMES;
    while let Some((&length, rest)) = names.split_first() {
        let (name, rest) = rest.split_at_checked(usize::from(length))?;
        if name == wanted.as_bytes() {
            let mut name_numbers = name_numbers.as_chunks::<2>().0.iter();
            let glyph = name_numbers.position(|bytes| u16::from_be_bytes(*bytes) == number)?;
            return Some(GlyphId(glyph as u16));
        }
        number = number.checked_add(1)?;
        names = rest;
    }
    None
}

fn draw_logo(tables: &mut [Table], face: &Face, glyph: GlyphId) -> Option<()> {
    let bounds = face.glyph_bounding_box(glyph)?;
    let size = f32::from(bounds.y_max) - f32::from(bounds.y_min);
    let left = (f32::from(face.glyph_hor_advance(glyph)?) - size) / 2.0;
    let top = f32::from(bounds.y_max);
    let contours = quadra_logo::contours(size)?
        .into_iter()
        .map(|contour| {
            let placed = contour.into_iter().map(|point| Point {
                x: left + point.x,
                y: top - point.y,
                ..point
            });
            placed.collect()
        })
        .collect::<Vec<Vec<Point>>>();

    let long_offsets = table(tables, b"head")?.get(LONG_OFFSETS_FLAG)? != [0, 0];
    let mut offsets = offsets_of(table(tables, b"loca")?, long_offsets);
    let index = usize::from(glyph.0);
    let place = *offsets.get(index)?..*offsets.get(index + 1)?;
    let glyphs = table(tables, b"glyf")?;
    let drawn = encoded_glyph(&contours, glyphs.get(place.clone())?.get(GLYPH_BOUNDS)?)?;
    let grown_from = place.end;
    let end = place.start + drawn.len();
    glyphs.splice(place, drawn);
    for offset in &mut offsets[index + 1..] {
        *offset = *offset - grown_from + end;
    }
    *table(tables, b"loca")? = encoded_offsets(&offsets, long_offsets)?;

    let limits = table(tables, b"maxp")?;
    let points = contours.iter().map(Vec::len).sum::<usize>();
    raise(limits.get_mut(MOST_POINTS)?, points)?;
    raise(limits.get_mut(MOST_CONTOURS)?, contours.len())
}

fn table<'a>(tables: &'a mut [Table], wanted: &[u8; 4]) -> Option<&'a mut Vec<u8>> {
    let found = tables.iter_mut().find(|(tag, _)| tag == wanted);
    found.map(|(_, body)| body)
}

fn raise(limit: &mut [u8], needed: usize) -> Option<()> {
    let current = u16::from_be_bytes(limit.try_into().ok()?);
    let raised = current.max(u16::try_from(needed).ok()?);
    limit.copy_from_slice(&raised.to_be_bytes());
    Some(())
}

fn offsets_of(table: &[u8], are_long: bool) -> Vec<usize> {
    if are_long {
        let offsets = table.as_chunks::<4>().0.iter();
        offsets
            .map(|offset| u32::from_be_bytes(*offset) as usize)
            .collect()
    } else {
        let halves = table.as_chunks::<2>().0.iter();
        halves
            .map(|half| usize::from(u16::from_be_bytes(*half)) * 2)
            .collect()
    }
}

fn encoded_offsets(offsets: &[usize], are_long: bool) -> Option<Vec<u8>> {
    let mut table = Vec::new();
    for &offset in offsets {
        if are_long {
            table.extend(u32::try_from(offset).ok()?.to_be_bytes());
        } else {
            table.extend(u16::try_from(offset / 2).ok()?.to_be_bytes());
        }
    }
    Some(table)
}

fn encoded_glyph(contours: &[Vec<Point>], bounds: &[u8]) -> Option<Vec<u8>> {
    let points: Vec<&Point> = contours.iter().flatten().collect();
    let mut glyph = i16::try_from(contours.len()).ok()?.to_be_bytes().to_vec();
    glyph.extend(bounds);
    let mut drawn = 0;
    for contour in contours {
        drawn += contour.len();
        glyph.extend(u16::try_from(drawn.checked_sub(1)?).ok()?.to_be_bytes());
    }
    let instructions = 0u16;
    glyph.extend(instructions.to_be_bytes());
    glyph.extend(
        points
            .iter()
            .map(|point| if point.is_on_curve { POINT_ON_CURVE } else { 0 }),
    );
    for coordinate in [|point: &Point| point.x, |point: &Point| point.y] {
        let mut previous = 0;
        for point in &points {
            let position = coordinate(point).round() as i16;
            glyph.extend((position - previous).to_be_bytes());
            previous = position;
        }
    }
    glyph.resize(glyph.len().next_multiple_of(4), 0);
    Some(glyph)
}

fn tables_of(font: &[u8]) -> Option<Vec<Table>> {
    let count = usize::from(u16::from_be_bytes(font.get(4..6)?.try_into().ok()?));
    let records = font
        .get(TABLE_DIRECTORY_START..)?
        .get(..count * TABLE_RECORD_SIZE)?;
    records
        .as_chunks::<TABLE_RECORD_SIZE>()
        .0
        .iter()
        .map(|record| {
            let tag = record[..4].try_into().ok()?;
            let start = u32::from_be_bytes(record[8..12].try_into().ok()?) as usize;
            let length = u32::from_be_bytes(record[12..].try_into().ok()?) as usize;
            Some((tag, font.get(start..)?.get(..length)?.to_vec()))
        })
        .collect()
}

fn one_layer_per_glyph(glyphs: u16) -> Vec<u8> {
    let layers_start = COLOR_LAYERS_HEADER_SIZE + u32::from(glyphs) * BASE_GLYPH_RECORD_SIZE;
    let mut table = Vec::new();
    table.extend(0u16.to_be_bytes());
    table.extend(glyphs.to_be_bytes());
    table.extend(COLOR_LAYERS_HEADER_SIZE.to_be_bytes());
    table.extend(layers_start.to_be_bytes());
    table.extend(glyphs.to_be_bytes());
    for glyph in 0..glyphs {
        let first_layer = glyph;
        let layers = 1;
        table.extend(
            [glyph, first_layer, layers]
                .into_iter()
                .flat_map(u16::to_be_bytes),
        );
    }
    for glyph in 0..glyphs {
        let palette_entry = 0;
        table.extend(
            [glyph, palette_entry]
                .into_iter()
                .flat_map(u16::to_be_bytes),
        );
    }
    table
}

fn one_color_palette([red, green, blue]: Rgb) -> Vec<u8> {
    let (version, entries, palettes, colors) = (0u16, 1u16, 1u16, 1u16);
    let colors_start = 14u32;
    let first_color = 0u16;
    let mut table = Vec::new();
    table.extend(
        [version, entries, palettes, colors]
            .into_iter()
            .flat_map(u16::to_be_bytes),
    );
    table.extend(colors_start.to_be_bytes());
    table.extend(first_color.to_be_bytes());
    table.extend([blue, green, red, u8::MAX]);
    table
}

fn built_font(version: &[u8], tables: Vec<Table>) -> Option<Vec<u8>> {
    let count = u16::try_from(tables.len()).ok()?;
    let largest_power = count.checked_ilog2()?;
    let search_range = TABLE_RECORD_SIZE as u16 * (1 << largest_power);
    let range_shift = count * TABLE_RECORD_SIZE as u16 - search_range;

    let mut directory = version.to_vec();
    for number in [count, search_range, largest_power as u16, range_shift] {
        directory.extend(number.to_be_bytes());
    }
    let bodies_start = TABLE_DIRECTORY_START + tables.len() * TABLE_RECORD_SIZE;
    let mut bodies = Vec::new();
    let mut head_start = None;
    for (tag, mut body) in tables {
        let start = bodies_start + bodies.len();
        if tag == *b"head" {
            body.get_mut(CHECKSUM_ADJUSTMENT)?.fill(0);
            head_start = Some(start);
        }
        let length = body.len();
        body.resize(length.next_multiple_of(4), 0);
        directory.extend(tag);
        for number in [checksum(&body), start as u32, length as u32] {
            directory.extend(number.to_be_bytes());
        }
        bodies.extend(body);
    }

    let mut font = directory;
    font.extend(bodies);
    let adjustment = CHECKSUM_OF_A_WHOLE_FONT.wrapping_sub(checksum(&font));
    font.get_mut(head_start?..)?
        .get_mut(CHECKSUM_ADJUSTMENT)?
        .copy_from_slice(&adjustment.to_be_bytes());
    Some(font)
}

fn checksum(padded: &[u8]) -> u32 {
    padded
        .as_chunks::<4>()
        .0
        .iter()
        .map(|word| u32::from_be_bytes(*word))
        .fold(0, u32::wrapping_add)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::FontStyle;

    const RED: Rgb = [255, 0, 0];

    fn font() -> &'static [u8] {
        FontStyle::ComicNeue.preset().unwrap().bytes
    }

    #[test]
    fn a_colored_font_still_opens_and_paints_every_glyph() {
        let colored = restyled(font(), Some(RED), false).unwrap();

        let before = Face::parse(font(), 0).unwrap();
        let after = Face::parse(&colored, 0).unwrap();
        assert_eq!(after.number_of_glyphs(), before.number_of_glyphs());
        assert_eq!(after.glyph_index('A'), before.glyph_index('A'));
        assert_eq!(after.color_palettes().map(|count| count.get()), Some(1));
        assert!((0..after.number_of_glyphs()).all(|glyph| after.is_color_glyph(GlyphId(glyph))));
        assert_eq!(checksum(&colored), CHECKSUM_OF_A_WHOLE_FONT);
    }

    #[test]
    fn drawing_the_logo_changes_only_its_own_glyph() {
        #[derive(Default, PartialEq, Debug)]
        struct Drawing(Vec<[f32; 2]>);
        impl ttf_parser::OutlineBuilder for Drawing {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0.push([x, y]);
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0.push([x, y]);
            }
            fn quad_to(&mut self, _: f32, _: f32, x: f32, y: f32) {
                self.0.push([x, y]);
            }
            fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
                self.0.push([x, y]);
            }
            fn close(&mut self) {}
        }
        let drawing = |face: &Face, glyph| {
            let mut drawing = Drawing::default();
            face.outline_glyph(glyph, &mut drawing);
            drawing
        };

        let before = Face::parse(font(), 0).unwrap();
        let logo = before.glyph_index('O').unwrap();
        let mut tables = tables_of(font()).unwrap();
        draw_logo(&mut tables, &before, logo).unwrap();
        let changed = built_font(&font()[..4], tables).unwrap();
        let after = Face::parse(&changed, 0).unwrap();

        for glyph in (0..before.number_of_glyphs()).map(GlyphId) {
            let is_same = drawing(&before, glyph) == drawing(&after, glyph);
            assert_eq!(
                is_same,
                !uses(font(), &before, glyph, logo),
                "glyph {}",
                glyph.0
            );
        }
        assert!(drawing(&after, logo).0.len() > 60);
    }

    fn uses(font: &[u8], face: &Face, glyph: GlyphId, part: GlyphId) -> bool {
        let mut tables = tables_of(font).unwrap();
        let long = table(&mut tables, b"head").unwrap()[LONG_OFFSETS_FLAG] != [0, 0];
        let offsets = offsets_of(table(&mut tables, b"loca").unwrap(), long);
        let index = usize::from(glyph.0);
        let body = &table(&mut tables, b"glyf").unwrap()[offsets[index]..offsets[index + 1]];
        let is_made_of_parts = body.starts_with(&[0xFF, 0xFF]);
        glyph == part
            || is_made_of_parts
                && body[12..14] == part.0.to_be_bytes()
                && face.glyph_bounding_box(glyph).is_some()
    }

    #[test]
    fn a_glyph_is_found_by_name_after_an_empty_name() {
        let mut names = vec![0; 32];
        for number in [3, 260, 258, 259] {
            names.extend(u16::to_be_bytes(number));
        }
        names.extend(b"\x00\x04tilt\x04plus");

        assert_eq!(glyph_named(&names, "tilt"), Some(GlyphId(2)));
        assert_eq!(glyph_named(&names, "plus"), Some(GlyphId(0)));
        assert_eq!(glyph_named(&names, "studio"), None);
    }

    #[test]
    fn a_broken_font_is_left_alone() {
        assert_eq!(restyled(b"", Some(RED), true), None);
        assert_eq!(
            restyled(&[0, 1, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0], Some(RED), true),
            None
        );
    }
}
