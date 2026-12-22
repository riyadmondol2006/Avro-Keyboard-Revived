//! Small icons drawn with simple lines (no image files, no icon font).
//!
//! The bundled fonts have no symbols such as ✓ or →, and the fallback fonts
//! of old Windows versions may not have them either, so every symbol the
//! window needs is drawn here. Each icon is a handful of path segments on a
//! 24 × 24 grid, scaled to the requested size; drawing them costs next to
//! nothing and nothing is kept in memory between frames.

use iced::widget::canvas::path::Arc;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::{Color, Element, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

use super::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Home,
    Learn,
    Keyboard,
    Words,
    Look,
    Help,
    Check,
    Cross,
    Exclamation,
    Info,
    Dots,
    WindowsLogo,
    ArrowRight,
    ArrowLeft,
    ChevronRight,
    ChevronLeft,
    ChevronDown,
}

/// How the glyph is painted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    /// Lines in one colour.
    Line(Color),
    /// A filled circle (`bg`) with the glyph inside it (`fg`).
    Badge { bg: Color, fg: Color },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Icon {
    glyph: Glyph,
    paint: Paint,
}

/// An icon `size` pixels square.
pub fn icon<'a>(glyph: Glyph, paint: Paint, size: f32) -> Element<'a, Message> {
    canvas::Canvas::new(Icon { glyph, paint })
        .width(size)
        .height(size)
        .into()
}

/// A line icon in one colour.
pub fn line<'a>(glyph: Glyph, color: Color, size: f32) -> Element<'a, Message> {
    icon(glyph, Paint::Line(color), size)
}

/// A glyph inside a filled circle.
pub fn badge<'a>(glyph: Glyph, bg: Color, fg: Color, size: f32) -> Element<'a, Message> {
    icon(glyph, Paint::Badge { bg, fg }, size)
}

fn pt(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn polyline(points: &[(f32, f32)]) -> Path {
    Path::new(|b| {
        if let Some((x, y)) = points.first() {
            b.move_to(pt(*x, *y));
        }
        for (x, y) in &points[1..] {
            b.line_to(pt(*x, *y));
        }
    })
}

fn stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

impl canvas::Program<Message> for Icon {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let side = bounds.width.min(bounds.height);
        frame.translate(Vector::new(
            (bounds.width - side) / 2.0,
            (bounds.height - side) / 2.0,
        ));
        frame.scale(side / 24.0);
        let color = match self.paint {
            Paint::Line(c) => c,
            Paint::Badge { bg, fg } => {
                frame.fill(&Path::circle(pt(12.0, 12.0), 12.0), bg);
                // Draw the glyph a little smaller inside the circle.
                frame.translate(Vector::new(3.6, 3.6));
                frame.scale(0.7_f32);
                fg
            }
        };
        draw_glyph(&mut frame, self.glyph, color);
        vec![frame.into_geometry()]
    }
}

fn draw_glyph(f: &mut Frame, glyph: Glyph, c: Color) {
    let s = stroke(c, 1.9);
    let bold = stroke(c, 2.8);
    match glyph {
        Glyph::Home => {
            f.stroke(&polyline(&[(2.5, 11.5), (12.0, 3.0), (21.5, 11.5)]), s);
            f.stroke(
                &polyline(&[(5.5, 9.5), (5.5, 21.0), (18.5, 21.0), (18.5, 9.5)]),
                s,
            );
            f.stroke(
                &polyline(&[(10.0, 21.0), (10.0, 15.0), (14.0, 15.0), (14.0, 21.0)]),
                s,
            );
        }
        Glyph::Learn => {
            // A pencil writing a line.
            f.stroke(
                &Path::new(|b| {
                    b.move_to(pt(4.0, 20.0));
                    b.line_to(pt(5.0, 15.5));
                    b.line_to(pt(15.5, 5.0));
                    b.line_to(pt(19.0, 8.5));
                    b.line_to(pt(8.5, 19.0));
                    b.close();
                }),
                s,
            );
            f.stroke(&Path::line(pt(13.5, 7.0), pt(17.0, 10.5)), s);
            f.stroke(&Path::line(pt(13.0, 21.0), pt(21.0, 21.0)), s);
        }
        Glyph::Keyboard => {
            f.stroke(
                &Path::rounded_rectangle(pt(1.5, 5.5), Size::new(21.0, 13.0), 2.5.into()),
                s,
            );
            for y in [9.5, 12.5] {
                for x in [5.5, 9.0, 12.5, 16.0, 19.0] {
                    f.fill(&Path::circle(pt(x, y), 1.15), c);
                }
            }
            f.stroke(&Path::line(pt(7.5, 15.5), pt(16.5, 15.5)), s);
        }
        Glyph::Words => {
            f.stroke(
                &Path::rounded_rectangle(pt(4.5, 2.5), Size::new(15.0, 19.0), 2.5.into()),
                s,
            );
            f.stroke(&Path::line(pt(8.5, 8.0), pt(15.5, 8.0)), s);
            f.stroke(&Path::line(pt(8.5, 12.0), pt(15.5, 12.0)), s);
            f.stroke(&Path::line(pt(8.5, 16.0), pt(12.5, 16.0)), s);
        }
        Glyph::Look => {
            f.stroke(
                &Path::new(|b| {
                    b.move_to(pt(1.5, 12.0));
                    b.quadratic_curve_to(pt(12.0, 1.0), pt(22.5, 12.0));
                    b.quadratic_curve_to(pt(12.0, 23.0), pt(1.5, 12.0));
                    b.close();
                }),
                s,
            );
            f.fill(&Path::circle(pt(12.0, 12.0), 3.6), c);
        }
        Glyph::Help => {
            f.stroke(&Path::circle(pt(12.0, 12.0), 10.0), s);
            question_mark(f, c, 1.9);
        }
        Glyph::Check => {
            f.stroke(
                &polyline(&[(4.0, 12.5), (9.5, 18.0), (20.0, 6.0)]),
                stroke(c, 3.2),
            );
        }
        Glyph::Cross => {
            let s = stroke(c, 3.2);
            f.stroke(&Path::line(pt(5.5, 5.5), pt(18.5, 18.5)), s);
            f.stroke(&Path::line(pt(18.5, 5.5), pt(5.5, 18.5)), s);
        }
        Glyph::Exclamation => {
            f.stroke(&Path::line(pt(12.0, 3.5), pt(12.0, 14.5)), stroke(c, 3.4));
            f.fill(&Path::circle(pt(12.0, 19.8), 2.1), c);
        }
        Glyph::Info => {
            f.fill(&Path::circle(pt(12.0, 4.5), 2.1), c);
            f.stroke(&Path::line(pt(12.0, 10.0), pt(12.0, 20.5)), stroke(c, 3.4));
        }
        Glyph::Dots => {
            for x in [5.0, 12.0, 19.0] {
                f.fill(&Path::circle(pt(x, 12.0), 2.4), c);
            }
        }
        Glyph::WindowsLogo => {
            for (x, y) in [(3.0, 3.0), (12.75, 3.0), (3.0, 12.75), (12.75, 12.75)] {
                f.fill(&Path::rectangle(pt(x, y), Size::new(8.25, 8.25)), c);
            }
        }
        Glyph::ArrowRight => {
            f.stroke(&Path::line(pt(3.5, 12.0), pt(20.0, 12.0)), s);
            f.stroke(&polyline(&[(13.5, 5.5), (20.0, 12.0), (13.5, 18.5)]), s);
        }
        Glyph::ArrowLeft => {
            f.stroke(&Path::line(pt(4.0, 12.0), pt(20.5, 12.0)), s);
            f.stroke(&polyline(&[(10.5, 5.5), (4.0, 12.0), (10.5, 18.5)]), s);
        }
        Glyph::ChevronRight => {
            f.stroke(&polyline(&[(8.5, 4.5), (16.0, 12.0), (8.5, 19.5)]), bold);
        }
        Glyph::ChevronLeft => {
            f.stroke(&polyline(&[(15.5, 4.5), (8.0, 12.0), (15.5, 19.5)]), bold);
        }
        Glyph::ChevronDown => {
            f.stroke(&polyline(&[(4.5, 8.5), (12.0, 16.0), (19.5, 8.5)]), bold);
        }
    }
}

/// A "?" drawn with an arc, a short stem and a dot.
fn question_mark(f: &mut Frame, c: Color, width: f32) {
    use std::f32::consts::PI;
    let path = Path::new(|b| {
        b.arc(Arc {
            center: pt(12.0, 9.5),
            radius: 3.2,
            start_angle: PI.into(),
            end_angle: (2.25 * PI).into(),
        });
        b.line_to(pt(12.0, 13.2));
        b.line_to(pt(12.0, 14.3));
    });
    f.stroke(&path, stroke(c, width));
    f.fill(&Path::circle(pt(12.0, 17.6), 1.4), c);
}
