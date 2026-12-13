// SPDX-License-Identifier: AGPL-3.0-or-later
//! ZaraCut's first, deliberately restricted live compound: a sequence of
//! stills on one lane, with no children that require the GPU or audio mixer.
//! Refuse unsupported edits instead of silently dropping pictures on export.
use crate::model::{Background, Blend, Color, ColorSpace, Content, Item, ItemId, MediaKind,
    Model, Nest, Sequence, SequenceId, Take, TimeMap};
use crate::time::Tick;
use super::{CommandError, Ed, place::Stack, refuse};

/// The exact supported child contract, shared by creation and rendering.
pub fn supported_still(model: &Model, item: &Item) -> bool {
    let Content::Media(cut) = &item.content else { return false; };
    cut.take == Take::Whole && cut.enhanced.is_none()
        && model.media.get(cut.media).is_some_and(|m| {
            m.kind == MediaKind::Image && m.color == ColorSpace::Sdr && !m.has_sound && !m.placeholder
                && !m.path.is_empty() && m.size.is_some()
        })
        && item.effects.is_empty() && item.filters.is_empty()
        && item.cut_in.is_none() && item.link.is_none()
        && item.heard.is_none() && item.unheard.is_empty()
        && item.picture.cutout.is_none() && item.picture.stabilize.is_none()
        && item.picture.blend == Blend::Normal
        && item.picture.background.as_ref().is_none_or(|b| b == &Background::None)
}

/// A compound is a transparent SDR sequence with exactly one ordinary lane.
/// Its contents can be edited in a tab; every render rechecks the contract.
pub fn supported_sequence(model: &Model, id: SequenceId) -> Result<(), String> {
    let seq = model.sequences.get(id).ok_or("Compound timeline is missing.")?;
    if seq.frame.color != ColorSpace::Sdr || seq.frame.canvas.a != 0
        || seq.background != Background::None {
        return Err("Compound timeline must remain SDR with a transparent canvas and no background.".into());
    }
    let lanes: Vec<_> = model.lanes.index().of(id).map(|(lane, _)| lane).collect();
    if lanes.len() != 1 { return Err("Compound v0.1 supports one image track inside.".into()); }
    let lane = model.lanes.get(lanes[0]).ok_or("Compound track is missing.")?;
    if lane.captions.is_some() { return Err("Compound cannot contain a caption track yet.".into()); }
    for (id, _, _) in model.items.index().on_lane(lanes[0]) {
        let item = model.items.get(id).ok_or("Compound image is missing.")?;
        if !supported_still(model, item) {
            return Err(format!("Unsupported content inside compound: {}. Use still images with no effects, transitions or backgrounds.", item.name));
        }
    }
    Ok(())
}

/// Selection validation does not modify the document.
pub fn selection(model: &Model, ids: &[ItemId]) -> Result<Vec<ItemId>, String> {
    if ids.len() < 2 { return Err("Select at least two still images on one track.".into()); }
    let mut pieces = Vec::new();
    for id in ids {
        if pieces.iter().any(|(held, _)| held == id) { return Err("Select distinct images.".into()); }
        let item = model.items.get(*id).ok_or("Selected image is missing.")?;
        if !supported_still(model, item) || model.items.index().tied_to(*id).next().is_some() {
            return Err("Compound v0.1 supports unlinked still images without effects, transitions or backgrounds.".into());
        }
        pieces.push((*id, item));
    }
    pieces.sort_by_key(|(_, item)| item.start);
    let lane = pieces[0].1.lane;
    let track = model.lanes.get(lane).ok_or("Selected track is missing.")?;
    let seq = model.sequences.get(track.sequence).ok_or("Timeline is missing.")?;
    if Some(track.sequence) != model.view.showing || !track.visible || track.captions.is_some()
        || seq.frame.color != ColorSpace::Sdr || model.items.index().nesting(track.sequence).next().is_some()
        || pieces.iter().any(|(_, item)| item.lane != lane) {
        return Err("Select images on one visible track of an SDR main timeline (not inside a compound).".into());
    }
    // On the ground lane, a background could be part of the original look.
    if seq.background != Background::None {
        return Err("Compound v0.1 requires the timeline background setting to be None; a background clip on another track is fine.".into());
    }
    let start = pieces[0].1.start;
    if seq.frame.rate.frame_at(start).and_then(|k| seq.frame.rate.frame_start(k)) != Some(start) {
        return Err("Snap the first selected image to a frame boundary before creating a compound.".into());
    }
    let end = pieces.last().unwrap().1.end().ok_or("Invalid clip end.")?;
    let ordered: Vec<_> = pieces.iter().map(|(id, _)| *id).collect();
    for (id, a, b) in model.items.index().on_lane(lane) {
        if !ordered.contains(&id) && a < end && b > start {
            return Err("Select all clips in this track's compound span.".into());
        }
        if a == end && model.items.get(id).is_some_and(|i| i.cut_in.is_some()) {
            return Err("Remove the transition immediately after the selection first.".into());
        }
    }
    Ok(ordered)
}

impl Ed<'_> {
    pub(crate) fn create_compound(&mut self, ids: &[ItemId]) -> Result<(), CommandError> {
        let ordered = match selection(self.d, ids) { Ok(ids) => ids, Err(why) => return refuse(&why) };
        let first = self.item(ordered[0])?;
        let last = self.item(*ordered.last().unwrap())?;
        let start = first.start;
        let Some(end) = last.end() else { return refuse("Invalid clip end."); };
        let Some(len) = (end - start).to_len() else { return refuse("Invalid compound length."); };
        let parent = self.sequence_of(first.lane)?;
        let mut frame = self.d.sequences.get(parent).unwrap().frame.clone();
        frame.canvas = Color { r: 0, g: 0, b: 0, a: 0 };
        let nested: SequenceId = self.mint()?;
        let name = format!("Compound {nested}");
        let mut sequence = Sequence::new(name.clone(), frame);
        sequence.linkage = false;
        self.d.sequences.insert(nested, sequence)?;
        let child_lane = self.new_lane(nested, Stack::Top)?;
        for id in ordered {
            self.update(id, |item| {
                item.lane = child_lane;
                item.start = Tick::new((item.start - start).get());
            })?;
        }
        let id: ItemId = self.mint()?;
        let mut compound = Item::new(first.lane, start, len, Content::Nest(Nest {
            sequence: nested, time: TimeMap::from_in(Tick::ZERO),
        }));
        compound.name = name;
        self.d.items.insert(id, compound)?;
        // Tab is available without switching away from the main edit.
        self.d.view.tabs.push(nested);
        self.created_item(id);
        Ok(())
    }
}
