use super::icons::Rgb;
use image::{Rgba, RgbaImage};
use resvg::tiny_skia::{Path, PathSegment, Pixmap, Transform};
use resvg::usvg::{Group, Node, Options, Tree};

const LOGO: &str = include_str!("../../../assets/icons/quadra.svg");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub is_on_curve: bool,
}

fn logo() -> Option<Tree> {
    Tree::from_str(LOGO, &Options::default()).ok()
}

pub fn picture(width: u32, height: u32, [red, green, blue]: Rgb) -> Option<RgbaImage> {
    let logo = logo()?;
    let size = width.min(height) as f32;
    let left = (width as f32 - size) / 2.0;
    let top = (height as f32 - size) / 2.0;
    let scale = size / logo.size().width();
    let mut drawn = Pixmap::new(width, height)?;
    let placed = Transform::from_scale(scale, scale).post_translate(left, top);
    resvg::render(&logo, placed, &mut drawn.as_mut());
    Some(RgbaImage::from_fn(width, height, |x, y| {
        let alpha = drawn.pixel(x, y).map_or(0, |pixel| pixel.alpha());
        Rgba([red, green, blue, alpha])
    }))
}

pub fn contours(size: f32) -> Option<Vec<Vec<Point>>> {
    let logo = logo()?;
    let scale = size / logo.size().width();
    let mut outlines = Vec::new();
    collect_outlines(logo.root(), &mut outlines)?;
    let mut contours = Vec::new();
    for outline in outlines {
        let scaled = outline.transform(Transform::from_scale(scale, scale))?;
        contours.extend(contours_of(&scaled)?);
    }
    Some(contours)
}

fn collect_outlines(group: &Group, outlines: &mut Vec<Path>) -> Option<()> {
    for node in group.children() {
        match node {
            Node::Group(group) => collect_outlines(group, outlines)?,
            Node::Path(path) => {
                let stroke = path.stroke()?.to_tiny_skia();
                let precision = 16.0;
                let outline = path.data().stroke(&stroke, precision)?;
                outlines.push(outline.transform(path.abs_transform())?);
            }
            Node::Image(_) | Node::Text(_) => return None,
        }
    }
    Some(())
}

fn contours_of(path: &Path) -> Option<Vec<Vec<Point>>> {
    let point = |point: resvg::tiny_skia::Point, is_on_curve| Point {
        x: point.x,
        y: point.y,
        is_on_curve,
    };
    let mut contours: Vec<Vec<Point>> = Vec::new();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(start) => contours.push(vec![point(start, true)]),
            PathSegment::LineTo(end) => contours.last_mut()?.push(point(end, true)),
            PathSegment::QuadTo(control, end) => contours
                .last_mut()?
                .extend([point(control, false), point(end, true)]),
            PathSegment::CubicTo(..) => return None,
            PathSegment::Close => {}
        }
    }
    for contour in &mut contours {
        contour.dedup();
        if contour.len() > 1 && contour.first() == contour.last() {
            contour.pop();
        }
    }
    Some(contours)
}
