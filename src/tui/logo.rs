use super::palette::{Palette, Rgb};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

pub const FULL_WIDTH: usize = 60;
pub const FULL_HEIGHT: usize = 26;
pub const SECONDS_PER_TURN: f32 = 3.2;
pub const WORDMARK_HEIGHT: usize = 6;

const WORDMARK_LETTERS: &[(char, [&str; WORDMARK_HEIGHT])] = &[
    (
        'q',
        [
            "       ", "  __ _ ", " / _` |", "| (_| |", " \\__, |", "    |_|",
        ],
    ),
    (
        'u',
        [
            "       ", " _   _ ", "| | | |", "| |_| |", " \\__,_|", "       ",
        ],
    ),
    (
        'a',
        [
            "       ", "  __ _ ", " / _` |", "| (_| |", " \\__,_|", "       ",
        ],
    ),
    (
        'd',
        [
            "     _ ", "  __| |", " / _` |", "| (_| |", " \\__,_|", "       ",
        ],
    ),
    (
        'r',
        ["      ", " _ __ ", "| '__|", "| |   ", "|_|   ", "      "],
    ),
    (
        'h',
        [
            " _     ", "| |__  ", "| '_ \\ ", "| | | |", "|_| |_|", "       ",
        ],
    ),
];

const LINE_COLOR: Rgb = Rgb(0xff, 0xff, 0xff);
const CORE_COLOR: Rgb = Rgb(0x26, 0x1d, 0x36);
const SHADE_RAMP: &[u8] = b".:-=+";

pub fn wordmark(text: &str) -> Vec<String> {
    let mut rows = vec![String::new(); WORDMARK_HEIGHT];
    for letter in text.chars() {
        let Some((_, glyph)) = WORDMARK_LETTERS.iter().find(|(c, _)| *c == letter) else {
            continue;
        };
        let overlaps = !rows[0].is_empty()
            && rows.iter().zip(glyph).all(|(row, part)| {
                let (left, right) = (row.chars().last(), part.chars().next());
                matches!((left, right), (Some(a), Some(b)) if a == ' ' || b == ' ' || a == b)
            });
        for (row, part) in rows.iter_mut().zip(glyph) {
            if overlaps {
                let last = row.pop().unwrap_or(' ');
                let first = part.chars().next().unwrap_or(' ');
                row.push(if last == ' ' { first } else { last });
                row.push_str(&part[1..]);
            } else {
                row.push_str(part);
            }
        }
    }
    rows
}

pub fn wordmark_lines(text: &str, palette: &Palette) -> Vec<Line<'static>> {
    let style = Style::new().fg(palette.text).add_modifier(Modifier::BOLD);
    wordmark(text)
        .into_iter()
        .map(|row| Line::from(Span::styled(row, style)).centered())
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Tile { shade: f32, gradient: f32 },
    Line { shade: f32 },
    Core,
    Edge,
}

fn rotate(x: f32, y: f32, angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

fn square_sdf(x: f32, y: f32, half: f32, angle: f32) -> f32 {
    let (x, y) = rotate(x, y, -angle);
    let (dx, dy) = (x.abs() - half, y.abs() - half);
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    outside + dx.max(dy).min(0.0)
}

fn rounded_square_sdf(x: f32, y: f32, half: f32, radius: f32) -> f32 {
    let (dx, dy) = (x.abs() - (half - radius), y.abs() - (half - radius));
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    outside + dx.max(dy).min(0.0) - radius
}

fn logo_at(u: f32, v: f32, lit: f32) -> Cell {
    let (x, y) = rotate(u, v, 15f32.to_radians());
    if rounded_square_sdf(x, y, 0.95, 0.2) > 0.0 {
        return Cell::Empty;
    }
    let turn = 0.5f32.atan();
    let fit = turn.cos() + turn.sin();
    let outer = 0.80 / fit;
    let inner = outer / fit;
    let line = 0.065;
    if square_sdf(x, y, outer, turn).abs() < line
        || square_sdf(x, y, inner, 2.0 * turn).abs() < line
    {
        return Cell::Line { shade: lit };
    }
    if square_sdf(x, y, inner * 0.36, 0.0) < 0.0 {
        return Cell::Core;
    }
    Cell::Tile {
        shade: lit,
        gradient: ((v + 1.0) / 2.0).clamp(0.0, 1.0),
    }
}

fn render_cells(angle: f32, width: usize, height: usize) -> Vec<Vec<Cell>> {
    let facing = angle.cos();
    let lit = (0.35 + 0.65 * facing.abs()) * (1.0 + 0.15 * angle.sin()).min(1.0);
    let mut grid = vec![vec![Cell::Empty; width]; height];
    for (row, cells) in grid.iter_mut().enumerate() {
        let y = (row as f32 + 0.5) / height as f32 * 2.76 - 1.38;
        for (column, cell) in cells.iter_mut().enumerate() {
            let x = (column as f32 + 0.5) / width as f32 * 2.76 - 1.38;
            if facing.abs() < 0.05 {
                if x.abs() < 0.03 && y.abs() < 0.92 {
                    *cell = Cell::Edge;
                }
                continue;
            }
            *cell = logo_at(x / facing, y, lit);
        }
    }
    grid
}

fn glyph(cell: Cell, palette: &Palette) -> (char, Option<Rgb>) {
    match cell {
        Cell::Empty => (' ', None),
        Cell::Edge => ('|', Some(LINE_COLOR.scale(0.8))),
        Cell::Core => ('#', Some(CORE_COLOR)),
        Cell::Line { shade } => ('@', Some(LINE_COLOR.scale(0.6 + 0.4 * shade))),
        Cell::Tile { shade, gradient } => {
            let index = ((shade * (SHADE_RAMP.len() - 1) as f32).round() as usize)
                .min(SHADE_RAMP.len() - 1);
            let color = palette.top.lerp(palette.bottom, gradient);
            (
                SHADE_RAMP[index] as char,
                Some(color.scale(0.5 + 0.5 * shade)),
            )
        }
    }
}

pub fn size_for_height(height: usize) -> (usize, usize) {
    let height = height.clamp(1, FULL_HEIGHT);
    (height * FULL_WIDTH / FULL_HEIGHT, height)
}

pub fn render(angle: f32, width: usize, height: usize, palette: &Palette) -> Vec<Line<'static>> {
    render_cells(angle, width, height)
        .into_iter()
        .map(|row| {
            let spans: Vec<Span<'static>> = row
                .into_iter()
                .map(|cell| match glyph(cell, palette) {
                    (character, Some(color)) => {
                        Span::styled(character.to_string(), Style::new().fg(color.color()))
                    }
                    (character, None) => Span::raw(character.to_string()),
                })
                .collect();
            Line::from(spans)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::TuiAccent;

    fn text_of(lines: &[Line]) -> String {
        lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn spells_the_wordmark_in_lowercase_art() {
        let rows = wordmark("quadrahq");
        assert_eq!(rows.len(), WORDMARK_HEIGHT);
        assert!(
            rows.iter()
                .all(|row| row.chars().all(|c| !c.is_uppercase()))
        );
        assert!(rows.iter().all(|row| row.chars().count() > 30));
    }

    #[test]
    fn renders_the_requested_size() {
        let palette = Palette::new(TuiAccent::Quadra, false);
        let lines = render(0.0, 40, 17, &palette);
        assert_eq!(lines.len(), 17);
        assert!(lines.iter().all(|line| line.spans.len() == 40));
    }

    #[test]
    fn face_on_logo_has_tiles_lines_and_a_core() {
        let palette = Palette::new(TuiAccent::Quadra, false);
        let text = text_of(&render(0.0, FULL_WIDTH, FULL_HEIGHT, &palette));
        assert!(text.contains('@') && text.contains('#') && text.contains('+'));
    }

    #[test]
    fn edge_on_logo_is_a_thin_line() {
        let palette = Palette::new(TuiAccent::Quadra, false);
        let text = text_of(&render(
            std::f32::consts::FRAC_PI_2,
            FULL_WIDTH,
            FULL_HEIGHT,
            &palette,
        ));
        assert!(text.contains('|'));
        assert!(!text.contains('@'));
    }

    #[test]
    fn the_logo_changes_as_it_spins() {
        let palette = Palette::new(TuiAccent::Quadra, false);
        let face = text_of(&render(0.0, FULL_WIDTH, FULL_HEIGHT, &palette));
        let turned = text_of(&render(0.7, FULL_WIDTH, FULL_HEIGHT, &palette));
        assert_ne!(face, turned);
    }

    #[test]
    fn scaled_sizes_keep_the_aspect_ratio() {
        assert_eq!(size_for_height(26), (60, 26));
        assert_eq!(size_for_height(13), (30, 13));
        assert_eq!(size_for_height(100), (60, 26));
    }
}
