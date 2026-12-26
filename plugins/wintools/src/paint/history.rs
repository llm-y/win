//! Undo and redo. A step keeps only the area it changed, so that a large photo does not fill the memory.
use super::picture::Picture;

const MOST_STEPS: usize = 200;
const MOST_PIXELS: usize = 64 << 20; // 256 MB

enum Step {
    /// What stood at this place before.
    Part((i32, i32), Picture),
    /// The size changed: the whole picture before.
    Whole(Picture),
}

impl Step {
    fn weight(&self) -> usize {
        let (Step::Part(_, p) | Step::Whole(p)) = self;
        p.px.len()
    }

    /// Takes the step back and returns the way forward again.
    fn swap(self, now: &mut Picture) -> Step {
        match self {
            Step::Part(at, before) => {
                let after = now.cut((at.0, at.1, at.0 + before.w, at.1 + before.h));
                now.put(&before, at);
                Step::Part(at, after.unwrap_or(before))
            }
            Step::Whole(before) => Step::Whole(std::mem::replace(now, before)),
        }
    }
}

#[derive(Default)]
pub(super) struct History {
    back: Vec<Step>,
    forth: Vec<Step>,
    /// Counts up with every change; `saved` is the count the file has.
    at: i64,
    saved: Option<i64>,
}

impl History {
    /// A picture as it is in a file.
    pub(super) fn of_file() -> History {
        History { saved: Some(0), ..History::default() }
    }

    /// Takes note of a change. False when nothing changed.
    pub(super) fn note(&mut self, before: Picture, now: &Picture) -> bool {
        let step = if (before.w, before.h) != (now.w, now.h) {
            Step::Whole(before)
        } else {
            let Some(a) = before.changed(now) else { return false };
            let Some(part) = before.cut(a) else { return false };
            Step::Part((a.0, a.1), part)
        };
        if !self.forth.is_empty() && self.saved.is_some_and(|s| s > self.at) {
            self.saved = None; // the saved state can no longer be reached
        }
        self.forth.clear();
        self.back.push(step);
        self.at += 1;
        while self.back.len() > MOST_STEPS || self.back.len() > 1 && self.back.iter().map(Step::weight).sum::<usize>() > MOST_PIXELS {
            self.back.remove(0);
        }
        true
    }

    pub(super) fn undo(&mut self, now: &mut Picture) -> bool {
        let Some(s) = self.back.pop() else { return false };
        self.forth.push(s.swap(now));
        self.at -= 1;
        true
    }

    pub(super) fn redo(&mut self, now: &mut Picture) -> bool {
        let Some(s) = self.forth.pop() else { return false };
        self.back.push(s.swap(now));
        self.at += 1;
        true
    }

    pub(super) fn can(&self) -> (bool, bool) {
        (!self.back.is_empty(), !self.forth.is_empty())
    }

    pub(super) fn saved(&mut self) {
        self.saved = Some(self.at);
    }

    pub(super) fn dirty(&self) -> bool {
        self.saved != Some(self.at)
    }
}

#[cfg(test)]
#[test]
fn back_and_forth() {
    let first = Picture::new(4, 4, 1);
    let (mut p, mut h) = (first.clone(), History::of_file());
    assert!(!h.note(p.clone(), &p) && !h.dirty());
    p.clear((1, 1, 2, 2), 9);
    let second = p.clone();
    assert!(h.note(first.clone(), &p) && h.dirty());
    let third = Picture::new(2, 7, 3);
    p = third.clone();
    h.note(second.clone(), &p);
    assert!(h.undo(&mut p) && p == second);
    assert!(h.undo(&mut p) && p == first && !h.dirty() && !h.undo(&mut p));
    assert!(h.redo(&mut p) && h.redo(&mut p) && p == third && !h.redo(&mut p));
    h.saved();
    h.undo(&mut p);
    assert!(h.dirty());
    let before = p.clone();
    p.clear((0, 0, 1, 1), 5);
    h.note(before, &p); // another way: the saved picture is out of reach
    assert!(h.dirty() && h.can() == (true, false));
}
