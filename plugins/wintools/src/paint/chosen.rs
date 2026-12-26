//! The chosen part of the picture: lifted, moved, pasted, deleted, cropped to.
use super::{picture::*, state::{Drag, Paint, Tool}, view::pixels};

impl Paint {
    /// The chosen part comes off the picture.
    pub(super) fn lift(&mut self) {
        let Some(a) = self.chosen.take() else { return };
        let Some(part) = self.pic.cut(a) else { return };
        self.before = Some(self.pic.clone());
        let ground = self.ground();
        self.pic.clear(a, ground);
        self.loose = Some((part, (a.0.max(0), a.1.max(0))));
        self.count += 1;
    }

    /// A pasted picture lies loose at `at`. Paper that nobody drew on takes its size, a small picture grows.
    pub(super) fn paste(&mut self, part: Picture, at: (i32, i32)) {
        self.settle();
        self.chosen = None;
        if self.file.is_none() && !self.history.dirty() {
            let before = std::mem::replace(&mut self.pic, part);
            self.see_through = self.pic.see_through();
            return self.note(before);
        }
        self.before = Some(self.pic.clone());
        let at = (at.0.min(self.pic.w - part.w).max(0), at.1.min(self.pic.h - part.h).max(0));
        if part.w > self.pic.w || part.h > self.pic.h {
            let mut larger = Picture::new(self.pic.w.max(part.w), self.pic.h.max(part.h), self.ground());
            larger.put(&self.pic, (0, 0));
            self.pic = larger;
            self.count += 1;
        }
        self.loose = Some((part, at));
        self.tool = Tool::Select;
    }

    /// The part that Copy takes: the loose or the chosen one, else everything.
    pub(super) fn part(&self) -> Picture {
        match (&self.loose, self.chosen) {
            (Some((p, _)), _) => p.clone(),
            (None, Some(a)) => self.pic.cut(a).unwrap_or_else(|| self.pic.clone()),
            _ => self.pic.clone(),
        }
    }

    pub(super) fn delete(&mut self) {
        if self.loose.take().is_some() {
            self.count += 1;
            if let Some(b) = self.before.take() {
                self.note(b);
            }
        } else if let Some(a) = self.chosen.take() {
            let ground = self.ground();
            self.change(|p| p.pic.clear(a, ground));
        }
    }

    /// The outline to show: of the loose part, of the chosen one, or of the one being chosen.
    pub(super) fn outline(&self) -> Option<Area> {
        if let Some((p, at)) = &self.loose {
            return Some((at.0, at.1, at.0 + p.w, at.1 + p.h));
        }
        match self.drag {
            Drag::Select(a, b) => Some(pixels(a, b)),
            _ => self.chosen,
        }
    }

    pub(super) fn crop(&mut self) {
        let Some(a) = self.outline() else { return };
        self.change(|p| if let Some(part) = p.pic.cut(a) { p.pic = part });
        self.chosen = None;
        self.fitted = true;
    }

    pub(super) fn turn(&mut self, f: impl FnOnce(&Picture) -> Picture) {
        self.change(|p| p.pic = f(&p.pic));
        self.chosen = None;
        self.fitted = true;
    }
}
