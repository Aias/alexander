//! The photos the user has opened, which of them are selected, and the look each one has.
//! Pure bookkeeping: no pixels and no GPU, so it can be tested on its own.

use crate::film::{FilmKind, Filter};
use crate::frame::Area;
use crate::params::{Crop, Frame, Settings};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Ids grow with every photo added and are never used again.
pub type Id = u64;

/// Milliseconds since the start of 1970.
pub type Time = i64;

pub fn now() -> Time {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as Time)
}

/// When a photo was taken, when its look last changed and when it came into the library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dates {
    pub created: Time,
    pub edited: Time,
    pub imported: Time,
}

/// What the photos shown are ordered by. `Manual` is the order they were added in, as moving them has left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortKey {
    #[default]
    Manual,
    Created,
    Edited,
    Imported,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sort {
    pub by: SortKey,
    pub ascending: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Loading,
    Ready,
    Failed(String),
}

/// A small copy of the photo, 8-bit sRGB with four bytes a pixel.
pub struct Proxy {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Median and 98th percentile of the photo as each film and filter sees it, for automatic
/// exposure. Indexed by film (in `FilmKind::ALL` order) and filter.
pub type Levels = [[(f64, f64); 4]; 3];

pub fn film_index(k: FilmKind) -> usize {
    FilmKind::ALL.iter().position(|&f| f == k).unwrap_or(0)
}

#[derive(Clone)]
pub struct Item {
    pub id: Id,
    /// 0 for the photo itself; 1 and up for its virtual copies, numbered as they were made.
    pub copy: u32,
    pub path: PathBuf,
    pub name: String,
    pub status: Status,
    /// Pixel size of the file once turned upright.
    pub original: (u32, u32),
    pub proxy: Option<Arc<Proxy>>,
    pub levels: Option<Levels>,
    /// The picture inside a uniform border, when the photo has one, and its levels.
    pub frame: Option<(Area, Levels)>,
    /// The film settings the photo is shown with.
    pub look: Settings,
    /// Bumped whenever `look` changes, so renders can tell they are stale without comparing settings.
    pub gen: u64,
    pub starred: bool,
    pub dates: Dates,
}

impl Item {
    fn changed(&mut self) {
        self.gen += 1;
        self.dates.edited = now();
    }

    pub fn auto_ev(&self, s: &Settings) -> f64 {
        let levels = match (&self.frame, s.frame) {
            (Some((_, inside)), Frame::Keep | Frame::Strip) => Some(inside),
            _ => self.levels.as_ref(),
        };
        match levels {
            Some(l) => {
                let (median, top) = l[film_index(s.film)][s.filter as usize];
                crate::tone::auto_ev(median, top, s.auto_ev_target)
            }
            None => 0.0,
        }
    }

    /// The picture area the look measures inside, if any.
    pub fn area(&self, s: &Settings) -> Option<Area> {
        match (&self.frame, s.frame) {
            (Some((a, _)), Frame::Keep | Frame::Strip) => Some(*a),
            _ => None,
        }
    }

    /// The part of the photo shown and exported: the look's crop, else the picture inside the
    /// border when the look strips it, otherwise None for the whole.
    pub fn crop(&self) -> Option<Crop> {
        let look = &self.look;
        let strip = self.area(look).filter(|_| look.frame == Frame::Strip);
        look.crop.or(strip.map(|a| Crop { left: a.left, top: a.top, right: a.right, bottom: a.bottom, angle: 0.0 }))
    }

    pub fn ready(&self) -> bool {
        self.status == Status::Ready
    }

    /// The file's name, and which copy this is for a virtual copy.
    pub fn title(&self) -> String {
        if self.copy == 0 {
            self.name.clone()
        } else {
            format!("{} · Copy {}", self.name, self.copy)
        }
    }
}

/// The looks of some photos before a change, for undo.
pub type Snapshot = Vec<(Id, Settings)>;

/// A change undo and redo take back.
enum Step {
    /// The looks of some photos before a change.
    Looks(Snapshot),
    /// Photos taken out of the library, each with its place in it.
    Removed(Vec<(usize, Item)>),
    /// Photos put back into the library.
    Restored(Vec<Id>),
    /// The order the photos had before some were moved.
    Order(Vec<Id>),
}

#[derive(Default)]
pub struct Library {
    items: Vec<Item>,
    index: HashMap<Id, usize>,
    by_path: HashMap<PathBuf, Id>,
    /// Bumped by every change that can alter what the views show or count, so the app
    /// can keep figures over the selection without walking it each frame.
    rev: u64,
    next_id: Id,
    selected: BTreeSet<Id>,
    pub focus: Option<Id>,
    anchor: Option<Id>,
    starred_only: bool,
    sort: Sort,
    /// The photos the views show, in the order the sort gives: every photo, or only the starred ones.
    shown: Vec<Id>,
    shown_index: HashMap<Id, usize>,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl Library {
    pub fn new() -> Library {
        Library { next_id: 1, ..Default::default() }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn at(&self, i: usize) -> &Item {
        &self.items[i]
    }

    pub fn position(&self, id: Id) -> Option<usize> {
        self.index.get(&id).copied()
    }

    pub fn get(&self, id: Id) -> Option<&Item> {
        self.index.get(&id).map(|&i| &self.items[i])
    }

    pub fn get_mut(&mut self, id: Id) -> Option<&mut Item> {
        self.rev += 1;
        self.index.get(&id).map(|&i| &mut self.items[i])
    }

    pub fn find_path(&self, path: &Path) -> Option<Id> {
        self.by_path.get(path).copied()
    }

    /// Point a photo at another file (an export found to stand for its original).
    pub fn set_path(&mut self, id: Id, path: PathBuf) {
        let Some(&i) = self.index.get(&id) else { return };
        self.rev += 1;
        let it = &mut self.items[i];
        self.by_path.remove(&it.path);
        it.name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        it.path = path.clone();
        self.by_path.insert(path, id);
    }

    /// Changes with every edit to the library, its selection or its looks.
    pub fn revision(&self) -> u64 {
        self.rev
    }

    /// Add a photo unless the same file is already in the library. Returns the new id.
    pub fn add(&mut self, path: PathBuf) -> Option<Id> {
        if self.find_path(&path).is_some() {
            return None;
        }
        let at = self.stamp();
        Some(self.restore(path, 0, Settings::default(), false, Dates { created: 0, edited: at, imported: at }))
    }

    /// The time now, made later than the time any photo came in, so that photos added
    /// together sort by that time in the order they were added.
    fn stamp(&self) -> Time {
        now().max(self.items.iter().map(|it| it.dates.imported + 1).max().unwrap_or(0))
    }

    /// Add a photo remembered from an earlier session, with its copy number, its looks and
    /// its star, at the end of the library. It opens like a photo just added.
    pub fn restore(&mut self, path: PathBuf, copy: u32, look: Settings, starred: bool, dates: Dates) -> Id {
        let id = self.next_id;
        self.next_id += 1;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.rev += 1;
        self.by_path.entry(path.clone()).or_insert(id);
        self.index.insert(id, self.items.len());
        if starred || !self.starred_only {
            self.shown_index.insert(id, self.shown.len());
            self.shown.push(id);
        }
        self.items.push(Item { id, copy, path, name, status: Status::Loading, original: (0, 0), proxy: None, levels: None, frame: None, look, gen: 0, starred, dates });
        if self.sort.by != SortKey::Manual {
            self.reindex();
        }
        id
    }

    /// Take photos out of the library (never off the disk) so that undo can put them back.
    pub fn remove(&mut self, ids: &BTreeSet<Id>) {
        let taken = self.take_out(ids);
        if !taken.is_empty() {
            self.push_undo(Step::Removed(taken));
        }
    }

    /// Take photos out of the library, giving each with the place it had. Their pixels are
    /// let go of, so a photo put back is opened again. Focus moves to the photo after the
    /// first one taken out.
    pub fn take_out(&mut self, ids: &BTreeSet<Id>) -> Vec<(usize, Item)> {
        if ids.is_empty() {
            return Vec::new();
        }
        let first = ids.iter().filter_map(|id| self.shown_position(*id)).min();
        self.rev += 1;
        let mut taken = Vec::new();
        for (i, mut it) in std::mem::take(&mut self.items).into_iter().enumerate() {
            if ids.contains(&it.id) {
                it.proxy = None;
                it.status = Status::Loading;
                taken.push((i, it));
            } else {
                self.items.push(it);
            }
        }
        self.reindex();
        self.selected.retain(|id| !ids.contains(id));
        if self.focus.is_some_and(|f| ids.contains(&f)) {
            self.focus = None;
            if self.selected.is_empty() {
                if let Some(i) = first {
                    if let Some(&id) = self.shown.get(i.min(self.shown.len().saturating_sub(1))) {
                        self.selected.insert(id);
                        self.focus = Some(id);
                    }
                }
            } else {
                self.focus = self.first_selected();
            }
        }
        if self.anchor.is_some_and(|a| ids.contains(&a)) {
            self.anchor = self.focus;
        }
        taken
    }

    /// Put photos taken out back at their places, selected.
    fn put_back(&mut self, items: Vec<(usize, Item)>) {
        self.rev += 1;
        self.selected.clear();
        for (i, it) in items {
            self.selected.insert(it.id);
            self.items.insert(i.min(self.items.len()), it);
        }
        self.reindex();
        self.focus = self.first_selected();
        self.anchor = self.focus;
        self.drop_hidden();
    }

    /// Index the photos by id and by file, the photo itself standing for its copies, and order the photos shown.
    fn reindex(&mut self) {
        self.index = self.items.iter().enumerate().map(|(i, it)| (it.id, i)).collect();
        let mut by_copy: Vec<&Item> = self.items.iter().collect();
        by_copy.sort_by_key(|it| Reverse(it.copy));
        self.by_path = by_copy.into_iter().map(|it| (it.path.clone(), it.id)).collect();
        let mut shown: Vec<&Item> = self.items.iter().filter(|it| it.starred || !self.starred_only).collect();
        shown.sort_by_key(|it| match self.sort.by {
            SortKey::Manual => 0,
            SortKey::Created => it.dates.created,
            SortKey::Edited => it.dates.edited,
            SortKey::Imported => it.dates.imported,
        });
        if self.sort.by != SortKey::Manual && !self.sort.ascending {
            shown.reverse();
        }
        self.shown = shown.into_iter().map(|it| it.id).collect();
        self.shown_index = self.shown.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    }

    /// Take the photos the views do not show out of the selection, the focus and the anchor.
    fn drop_hidden(&mut self) {
        self.selected.retain(|id| self.shown_index.contains_key(id));
        if self.focus.is_some_and(|f| !self.shown_index.contains_key(&f)) {
            self.focus = self.first_selected();
        }
        if self.anchor.is_some_and(|a| !self.shown_index.contains_key(&a)) {
            self.anchor = self.focus;
        }
    }

    /// The photos the views show, in the order the sort gives.
    pub fn shown(&self) -> &[Id] {
        &self.shown
    }

    pub fn shown_position(&self, id: Id) -> Option<usize> {
        self.shown_index.get(&id).copied()
    }

    pub fn starred_only(&self) -> bool {
        self.starred_only
    }

    pub fn sort(&self) -> Sort {
        self.sort
    }

    pub fn set_sort(&mut self, sort: Sort) {
        self.rev += 1;
        self.sort = sort;
        self.reindex();
    }

    /// Record when a photo was taken.
    pub fn set_created(&mut self, id: Id, at: Time) {
        if let Some(it) = self.get_mut(id) {
            it.dates.created = at;
        }
        if self.sort.by == SortKey::Created {
            self.reindex();
        }
    }

    /// Show only the starred photos, or every photo. Photos hidden leave the selection.
    pub fn set_starred_only(&mut self, on: bool) {
        self.rev += 1;
        self.starred_only = on;
        self.reindex();
        self.drop_hidden();
    }

    /// Star the photos, or take their stars away when every one of them has a star.
    pub fn toggle_starred(&mut self, ids: &[Id]) {
        let on = ids.iter().any(|&id| self.get(id).is_some_and(|it| !it.starred));
        for &id in ids {
            if let Some(it) = self.get_mut(id) {
                it.starred = on;
            }
        }
        self.reindex();
        self.drop_hidden();
    }

    // ---------- selection ----------------------------------------------------------------

    /// A plain click: this photo alone.
    pub fn click(&mut self, id: Id) {
        self.rev += 1;
        if self.position(id).is_none() {
            return;
        }
        self.selected.clear();
        self.selected.insert(id);
        self.focus = Some(id);
        self.anchor = Some(id);
    }

    /// A click that leaves the selection it lands in as it is: a selected photo takes the
    /// focus, and any other photo is selected alone.
    pub fn focus_on(&mut self, id: Id) {
        if self.selected.contains(&id) {
            self.rev += 1;
            self.focus = Some(id);
        } else {
            self.click(id);
        }
    }

    /// Command-click: add or take away one photo.
    pub fn toggle(&mut self, id: Id) {
        self.rev += 1;
        if self.position(id).is_none() {
            return;
        }
        if self.selected.remove(&id) {
            if self.focus == Some(id) {
                self.focus = self.nearest_selected(id);
            }
        } else {
            self.selected.insert(id);
            self.focus = Some(id);
        }
        self.anchor = Some(id);
    }

    /// Shift-click: everything from the anchor to this photo.
    pub fn extend(&mut self, id: Id) {
        self.rev += 1;
        let Some(to) = self.shown_position(id) else { return };
        let from = self.anchor.and_then(|a| self.shown_position(a)).unwrap_or(to);
        let (a, b) = (from.min(to), from.max(to));
        self.selected = self.shown[a..=b].iter().copied().collect();
        self.focus = Some(id);
    }

    pub fn select_all(&mut self) {
        self.rev += 1;
        self.selected = self.shown.iter().copied().collect();
        if self.focus.is_none() {
            self.focus = self.shown.first().copied();
            self.anchor = self.focus;
        }
    }

    /// Select `ids` among the photos shown, with the focus on `focus`.
    pub fn set_selection(&mut self, ids: &[Id], focus: Option<Id>) {
        self.rev += 1;
        self.selected = ids.iter().copied().filter(|id| self.shown_index.contains_key(id)).collect();
        self.focus = focus.filter(|f| self.selected.contains(f)).or_else(|| self.first_selected());
        self.anchor = self.focus;
    }

    pub fn select_none(&mut self) {
        self.rev += 1;
        self.selected.clear();
    }

    fn first_selected(&self) -> Option<Id> {
        self.shown.iter().copied().find(|id| self.selected.contains(id))
    }

    fn nearest_selected(&self, id: Id) -> Option<Id> {
        let at = self.shown_position(id)?;
        let selected = |id: &&Id| self.selected.contains(id);
        self.shown[at..].iter().find(selected).or_else(|| self.shown[..at].iter().rev().find(selected)).copied()
    }

    /// Move the focus `delta` places through the photos shown. With `extend` the selection
    /// grows from the anchor as with shift-click; otherwise the new photo is selected alone.
    pub fn step(&mut self, delta: isize, extend: bool) {
        if self.shown.is_empty() {
            return;
        }
        let cur = self.focus.and_then(|f| self.shown_position(f));
        let next = match cur {
            None => 0,
            Some(i) => (i as isize + delta).clamp(0, self.shown.len() as isize - 1) as usize,
        };
        let id = self.shown[next];
        if extend {
            if self.anchor.is_none() {
                self.anchor = self.focus.or(Some(id));
            }
            self.extend(id);
        } else {
            self.click(id);
        }
    }

    /// Move the focus within the selection, leaving the selection as it is.
    pub fn step_in_selection(&mut self, delta: isize) {
        self.rev += 1;
        let ids = self.selection();
        if ids.is_empty() {
            return;
        }
        let i = self.focus.and_then(|f| ids.iter().position(|&x| x == f)).unwrap_or(0);
        let j = (i as isize + delta).clamp(0, ids.len() as isize - 1) as usize;
        self.focus = Some(ids[j]);
    }

    pub fn selected(&self) -> &BTreeSet<Id> {
        &self.selected
    }

    /// Selected photos in the order they are shown.
    pub fn selection(&self) -> Vec<Id> {
        let mut ids: Vec<Id> = self.selected.iter().copied().collect();
        ids.sort_by_key(|&id| self.shown_position(id));
        ids
    }

    /// Make a virtual copy of each photo, with its look, after the photo and its other
    /// copies, and select the copies. Undo takes them away. Returns the copies.
    pub fn duplicate(&mut self, ids: &[Id]) -> Vec<Id> {
        let mut made = Vec::new();
        for &id in ids {
            let Some(it) = self.items.iter().find(|it| it.id == id && it.ready()) else { continue };
            let path = it.path.clone();
            let mut copy = it.clone();
            copy.id = self.next_id;
            copy.copy = self.items.iter().filter(|o| o.path == path).map(|o| o.copy).max().unwrap_or(0) + 1;
            copy.starred = false;
            copy.dates.imported = self.stamp();
            copy.dates.edited = copy.dates.imported;
            self.next_id += 1;
            let after = self.items.iter().rposition(|o| o.path == path).unwrap_or(self.items.len() - 1);
            made.push(copy.id);
            self.items.insert(after + 1, copy);
        }
        if made.is_empty() {
            return made;
        }
        self.rev += 1;
        self.reindex();
        self.selected = made.iter().copied().collect();
        self.focus = made.first().copied();
        self.anchor = self.focus;
        self.push_undo(Step::Restored(made.clone()));
        made
    }

    /// Show `look` on the photo `id` or a copy of it, as when an export of it is opened: on
    /// the copy that has that look already, on the photo itself when it has the default
    /// look, or else on a new virtual copy. Returns the photo that shows it.
    pub fn give_look(&mut self, id: Id, look: Settings) -> Id {
        let Some(path) = self.get(id).map(|it| it.path.clone()) else { return id };
        if let Some(same) = self.items.iter().find(|it| it.path == path && it.look == look) {
            return same.id;
        }
        let target = if self.get(id).is_some_and(|it| it.look == Settings::default()) { id } else { self.duplicate(&[id]).first().copied().unwrap_or(id) };
        self.checkpoint(&[target]);
        self.set_look(&[target], look);
        target
    }

    // ---------- looks ----------------------------------------------------------------------

    fn snapshot(&self, ids: &[Id]) -> Snapshot {
        ids.iter().filter_map(|&id| self.get(id).map(|it| (id, it.look.clone()))).collect()
    }

    /// Remember the looks of `ids` so the change about to be made can be undone.
    pub fn checkpoint(&mut self, ids: &[Id]) {
        let snap = self.snapshot(ids);
        if !snap.is_empty() {
            self.push_undo(Step::Looks(snap));
        }
    }

    fn push_undo(&mut self, step: Step) {
        self.undo.push(step);
        self.redo.clear();
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
    }

    fn restore_looks(&mut self, snap: Snapshot) -> Snapshot {
        self.rev += 1;
        let ids: Vec<Id> = snap.iter().map(|s| s.0).collect();
        let inverse = self.snapshot(&ids);
        for (id, look) in snap {
            if let Some(it) = self.get_mut(id) {
                it.look = look;
                it.changed();
            }
        }
        self.resort_edited();
        inverse
    }

    fn resort_edited(&mut self) {
        if self.sort.by == SortKey::Edited {
            self.reindex();
        }
    }

    /// Take a step back: returns the step that makes it again and the photos it touched.
    fn apply(&mut self, step: Step) -> (Step, Vec<Id>) {
        match step {
            Step::Looks(s) => {
                let ids = s.iter().map(|x| x.0).collect();
                (Step::Looks(self.restore_looks(s)), ids)
            }
            Step::Removed(items) => {
                let ids: Vec<Id> = items.iter().map(|(_, it)| it.id).collect();
                self.put_back(items);
                (Step::Restored(ids.clone()), ids)
            }
            Step::Restored(ids) => (Step::Removed(self.take_out(&ids.iter().copied().collect())), ids),
            Step::Order(order) => {
                let replaced = self.items.iter().map(|it| it.id).collect();
                let rank: HashMap<Id, usize> = order.iter().enumerate().map(|(i, &id)| (id, i)).collect();
                self.items.sort_by_key(|it| rank.get(&it.id).copied().unwrap_or(usize::MAX));
                self.rev += 1;
                self.reindex();
                (Step::Order(replaced), Vec::new())
            }
        }
    }

    /// Returns the photos whose looks changed or that came back or went.
    pub fn undo(&mut self) -> Vec<Id> {
        let Some(s) = self.undo.pop() else { return Vec::new() };
        let (inv, ids) = self.apply(s);
        self.redo.push(inv);
        ids
    }

    pub fn redo(&mut self) -> Vec<Id> {
        let Some(s) = self.redo.pop() else { return Vec::new() };
        let (inv, ids) = self.apply(s);
        self.undo.push(inv);
        ids
    }

    pub fn set_look(&mut self, ids: &[Id], look: Settings) {
        self.rev += 1;
        for &id in ids {
            if let Some(it) = self.get_mut(id) {
                if it.look != look {
                    it.look = look.clone();
                    it.changed();
                }
            }
        }
        self.resort_edited();
    }

    /// Put the film settings of photos back to the defaults.
    pub fn reset_looks(&mut self, ids: &[Id]) {
        self.set_look(ids, Settings::default());
    }

    /// Carry the knobs that differ between `before` and `after` over to every photo in
    /// `ids`, leaving their other knobs alone.
    pub fn apply_change(&mut self, ids: &[Id], before: &Settings, after: &Settings) {
        self.rev += 1;
        for &id in ids {
            if let Some(it) = self.get_mut(id) {
                sync_changed(before, after, &mut it.look);
                it.changed();
            }
        }
        self.resort_edited();
    }

    /// Move photos to the gap before the photo at `slot` among those shown, or to the end when
    /// `slot` is past the last, keeping the order they have among themselves. Undo puts them back.
    pub fn move_to(&mut self, ids: &BTreeSet<Id>, slot: usize) {
        let before = self.shown[slot.min(self.shown.len())..].iter().find(|id| !ids.contains(id)).copied();
        let old: Vec<Id> = self.items.iter().map(|it| it.id).collect();
        let (moved, mut rest): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items).into_iter().partition(|it| ids.contains(&it.id));
        let at = before.and_then(|b| rest.iter().position(|it| it.id == b)).unwrap_or(rest.len());
        rest.splice(at..at, moved);
        self.items = rest;
        if self.items.iter().map(|it| it.id).eq(old.iter().copied()) {
            return;
        }
        self.rev += 1;
        self.reindex();
        self.push_undo(Step::Order(old));
    }
}

macro_rules! sync_fields {
    ($before:ident, $after:ident, $target:ident; $($f:ident),* $(,)?) => {
        $( if $before.$f != $after.$f { $target.$f = $after.$f.clone(); } )*
    };
}

/// Copy onto `target` each knob that differs between `before` and `after`.
pub fn sync_changed(before: &Settings, after: &Settings, target: &mut Settings) {
    // keep this list in step with `Settings`: tests/library check every field
    sync_fields!(before, after, target;
        detail_px, seed, film, frame, crop, film_mm, filter, lens_um, lens_exponent, halation, halation_um,
        ev, auto_ev, auto_ev_target, dev, grain, grain_um, grain_light, grain_dev, edge, edge_density, no_edge,
        grade, print_ev, print_grey, enlarger_um, house, tone_mode, tone_lightness, tone_chroma, tone_hue,
        copy_blur, copy_gain, copy_drop, copy_fill, copy_ink,
        repro, page_mm, ppi, lpi, ink_density, dot_gain, min_dot, copy_blur_mm, paper_scatter_mm,
        view, scan_black, scan_white);
}

pub fn all_weightings() -> impl Iterator<Item = (FilmKind, Filter)> {
    FilmKind::ALL.into_iter().flat_map(|f| Filter::ALL.into_iter().map(move |x| (f, x)))
}
