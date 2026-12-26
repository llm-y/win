//! What Paint holds and how presses, moves and letters change it; the window only passes them on.
use super::{gdip::{self, Mark, Shape}, history::History, picture::*, view::{Dot, View, evened, pixels}};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Tool {
    Select,
    #[default]
    Pen,
    Marker,
    Eraser,
    Line,
    Arrow,
    Box,
    Oval,
    Text,
    Fill,
    Pick,
}

#[derive(Default)]
pub(super) enum Drag {
    #[default]
    None,
    Stroke(Vec<Dot>),
    Shape(Dot, Dot),
    Select(Dot, Dot),
    /// The lifted part, and where in it the mouse holds it.
    Move(i32, i32),
}

pub(super) struct Paint {
    pub(super) pic: Picture,
    pub(super) history: History,
    pub(super) file: Option<PathBuf>,
    pub(super) view: View,
    /// Fits the picture into the window anew when that changes size.
    pub(super) fitted: bool,
    pub(super) tool: Tool,
    pub(super) colour: u32,
    pub(super) width: usize,
    pub(super) drag: Drag,
    pub(super) chosen: Option<Area>,
    /// A part that lies loose above the picture, pasted or lifted.
    pub(super) loose: Option<(Picture, (i32, i32))>,
    pub(super) typing: Option<(Dot, String)>,
    pub(super) before: Option<Picture>, // the picture before the loose part came
    pub(super) see_through: bool,
    /// Counts the changes: the window draws the picture anew when it differs.
    pub(super) count: u64,
}

impl Paint {
    pub(super) fn new(pic: Picture, file: Option<PathBuf>) -> Paint {
        Paint {
            see_through: pic.see_through(), pic, file, history: History::of_file(), view: View { zoom: 1.0, x: 0.0, y: 0.0 }, fitted: true, tool: Tool::default(),
            colour: 0xFFE5_3935, width: 1, drag: Drag::None, chosen: None, loose: None, typing: None, before: None, count: 0,
        }
    }

    /// Another picture; tool, colour and width stay.
    pub(super) fn open(&mut self, pic: Picture, file: Option<PathBuf>) {
        let (tool, colour, width, count) = (self.tool, self.colour, self.width, self.count + 1);
        *self = Paint { tool, colour, width, count, ..Paint::new(pic, file) };
    }

    /// What is under the picture: nothing in one with see-through parts, else white paper.
    pub(super) fn ground(&self) -> u32 {
        if self.see_through { 0 } else { WHITE }
    }

    /// A photo of 4000 pixels needs a thicker pen than an icon.
    fn scale(&self) -> f32 {
        (self.pic.w.max(self.pic.h) as f32 / 1600.0).max(1.0)
    }

    fn mark(&self, shape: Shape) -> Mark {
        let pen = [2.0, 4.0, 8.0, 16.0][self.width] * self.scale();
        let (colour, width) = match self.tool {
            Tool::Marker => (self.colour & 0x00FF_FFFF | 0x6600_0000, pen * 3.0),
            Tool::Eraser => (self.ground(), pen * 3.0),
            _ => (self.colour, pen),
        };
        Mark { shape, colour, width, instead: self.tool == Tool::Eraser }
    }

    pub(super) fn letter_size(&self) -> f32 {
        [18.0, 28.0, 44.0, 72.0][self.width] * self.scale()
    }

    /// What is being drawn at this moment.
    pub(super) fn now(&self) -> Option<Mark> {
        if let Some((at, s)) = &self.typing {
            return Some(self.mark(Shape::Text(*at, s.clone(), self.letter_size())));
        }
        match &self.drag {
            Drag::Stroke(p) => Some(self.mark(Shape::Stroke(p.clone()))),
            Drag::Shape(a, b) => Some(self.mark(match self.tool {
                Tool::Line => Shape::Line(*a, *b),
                Tool::Arrow => Shape::Arrow(*a, *b),
                Tool::Oval => Shape::Oval(*a, *b),
                _ => Shape::Box(*a, *b),
            })),
            _ => None,
        }
    }

    /// One step that can be undone.
    pub(super) fn change(&mut self, f: impl FnOnce(&mut Paint)) {
        self.settle();
        let before = self.pic.clone();
        f(self);
        self.note(before);
    }

    pub(super) fn note(&mut self, before: Picture) {
        if self.history.note(before, &self.pic) {
            self.count += 1;
        }
    }

    /// Letters and loose parts become part of the picture.
    pub(super) fn settle(&mut self) {
        if let Some(m) = self.typing.as_ref().and_then(|t| (!t.1.trim().is_empty()).then(|| self.now())).flatten() {
            self.typing = None;
            self.change(|p| gdip::mark(&mut p.pic, &m));
        }
        self.typing = None;
        if let Some((part, at)) = self.loose.take() {
            self.pic.lay(&part, at);
            self.count += 1;
            if let Some(b) = self.before.take() {
                self.note(b);
            }
        }
    }

    pub(super) fn undo(&mut self, back: bool) {
        self.typing = None;
        self.settle();
        self.chosen = None;
        let size = (self.pic.w, self.pic.h);
        if if back { self.history.undo(&mut self.pic) } else { self.history.redo(&mut self.pic) } {
            self.count += 1;
        }
        self.fitted |= size != (self.pic.w, self.pic.h);
    }

    /// Escape: the last thing begun is dropped. False: there was nothing.
    pub(super) fn escape(&mut self) -> bool {
        if !matches!(self.drag, Drag::None) {
            self.drag = Drag::None;
        } else if self.typing.is_some() {
            self.typing = None;
        } else if self.loose.is_some() {
            self.settle();
        } else {
            return self.chosen.take().is_some();
        }
        true
    }

    pub(super) fn take(&mut self, tool: Tool) {
        self.settle();
        self.chosen = None;
        self.tool = tool;
    }

    pub(super) fn press(&mut self, at: Dot) {
        let on = |a: Area| at.0 >= a.0 as f32 && at.1 >= a.1 as f32 && at.0 < a.2 as f32 && at.1 < a.3 as f32;
        let (x, y) = (at.0.floor() as i32, at.1.floor() as i32);
        match self.tool {
            Tool::Select => {
                if self.outline().is_some_and(on) {
                    self.lift();
                    if let Some((_, p)) = &self.loose {
                        self.drag = Drag::Move(x - p.0, y - p.1);
                    }
                    return;
                }
                self.settle();
                self.chosen = None;
                self.drag = Drag::Select(at, at);
            }
            Tool::Pen | Tool::Marker | Tool::Eraser => self.drag = Drag::Stroke(vec![at]),
            Tool::Line | Tool::Arrow | Tool::Box | Tool::Oval => self.drag = Drag::Shape(at, at),
            Tool::Text => {
                self.settle();
                let half = self.letter_size() * 0.6; // the letters stand beside the pointer, not below it
                self.typing = Some(((at.0, at.1 - half), String::new()));
            }
            Tool::Fill => {
                let colour = self.colour;
                self.change(|p| p.pic.pour(x, y, colour));
            }
            Tool::Pick => {
                if let Some(c) = self.pic.get(x, y) {
                    self.colour = c | 0xFF00_0000;
                }
                self.tool = Tool::Pen;
            }
        }
    }

    /// `even`: Shift is held, for squares, circles and straight lines.
    pub(super) fn moved(&mut self, at: Dot, even: bool) {
        let line = matches!(self.tool, Tool::Line | Tool::Arrow);
        match &mut self.drag {
            Drag::None => {}
            Drag::Stroke(p) => {
                if p.last() != Some(&at) {
                    p.push(at);
                }
            }
            Drag::Shape(from, to) => *to = if even { evened(*from, at, line) } else { at },
            Drag::Select(_, to) => *to = at,
            Drag::Move(x, y) => {
                if let Some((_, p)) = &mut self.loose {
                    *p = (at.0.floor() as i32 - *x, at.1.floor() as i32 - *y);
                }
            }
        }
    }

    pub(super) fn release(&mut self) {
        let mark = self.now().filter(|_| self.typing.is_none());
        match std::mem::take(&mut self.drag) {
            Drag::Stroke(_) => if let Some(m) = mark { self.change(|p| gdip::mark(&mut p.pic, &m)) },
            Drag::Shape(a, b) if a != b => if let Some(m) = mark { self.change(|p| gdip::mark(&mut p.pic, &m)) },
            Drag::Select(a, b) => self.chosen = meet(pixels(a, b), self.pic.whole()).filter(|r| r.2 - r.0 > 1 && r.3 - r.1 > 1),
            _ => {}
        }
    }

    /// A letter for the text being written; true when it was taken.
    pub(super) fn letter(&mut self, c: char) -> bool {
        let Some((_, s)) = &mut self.typing else { return false };
        match c {
            '\u{8}' => _ = s.pop(),
            '\r' => s.push('\n'),
            c if !c.is_control() => s.push(c),
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paper() -> Paint {
        gdip::start();
        let mut p = Paint::new(Picture::new(100, 80, WHITE), Some("a.png".into()));
        p.colour = 0xFF00_0000;
        p
    }

    fn drag(p: &mut Paint, a: Dot, b: Dot) {
        p.press(a);
        p.moved(b, false);
        p.release();
    }

    #[test]
    fn a_part_is_moved_and_the_move_undone_in_one_step() {
        let mut p = paper();
        p.pic.clear((10, 10, 20, 20), 0xFF12_3456);
        let first = p.pic.clone();
        p.take(Tool::Select);
        drag(&mut p, (10.0, 10.0), (20.0, 20.0));
        assert_eq!(p.chosen, Some((10, 10, 20, 20)));
        drag(&mut p, (15.0, 15.0), (55.0, 45.0));
        assert_eq!((p.pic.get(15, 15), p.outline()), (Some(WHITE), Some((50, 40, 60, 50))));
        p.take(Tool::Pen);
        assert_eq!((p.pic.get(55, 45), p.pic.get(15, 15)), (Some(0xFF12_3456), Some(WHITE)));
        p.undo(true);
        assert!(p.pic == first && !p.history.dirty());
        p.undo(false);
        assert_eq!(p.pic.get(55, 45), Some(0xFF12_3456));
    }

    #[test]
    fn crop_delete_and_paste() {
        let mut p = paper();
        p.take(Tool::Select);
        p.chosen = Some((0, 0, 30, 20));
        p.crop();
        assert_eq!((p.pic.w, p.pic.h, p.chosen), (30, 20, None));
        p.paste(Picture::new(50, 10, 0xFF00_00FF), (0, 0));
        assert_eq!((p.pic.w, p.pic.h), (50, 20), "it grows for a larger one");
        p.settle();
        assert_eq!((p.pic.get(40, 5), p.pic.get(40, 15)), (Some(0xFF00_00FF), Some(WHITE)));
        p.chosen = Some((0, 0, 50, 20));
        p.delete();
        assert_eq!(p.pic, Picture::new(50, 20, WHITE));
        p.undo(true);
        p.undo(true);
        p.undo(true);
        assert_eq!((p.pic.w, p.pic.h), (100, 80));
        let mut fresh = Paint::new(Picture::new(9, 9, WHITE), None);
        fresh.paste(Picture::new(5, 4, 1), (0, 0));
        assert!((fresh.pic.w, fresh.pic.h) == (5, 4) && fresh.loose.is_none());
    }

    #[test]
    fn letters_and_shapes() {
        let mut p = paper();
        p.take(Tool::Text);
        p.press((5.0, 20.0));
        assert!("Hx\u{8}i\r!".chars().all(|c| p.letter(c)) && p.typing.as_ref().unwrap().1 == "Hi\n!");
        assert!(p.escape() && p.typing.is_none() && !p.history.dirty() && !p.letter('x') && !p.escape());
        p.take(Tool::Box);
        p.press((10.0, 10.0));
        p.moved((40.0, 25.0), true);
        assert!(matches!(p.drag, Drag::Shape(_, (40.0, 40.0))));
        p.release();
        assert_eq!((p.pic.get(10, 30), p.pic.get(25, 25)), (Some(0xFF00_0000), Some(WHITE)));
    }
}
