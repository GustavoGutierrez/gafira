//! `EditSections`: what is done to the sections of a page (spec 177 I4).

use std::collections::BTreeMap;
use std::sync::Arc;

use gafira_color::Color;
use gafira_doc::flow::{Flow, Section};
use gafira_doc::msg::{CommandLabel, MessageKey};
use gafira_doc::{
    DocMut, ElementBase, Node, NodeId, NodeKind, Page, PageId, Placement, ShapeGeometry, ShapeNode,
};

use crate::{Applied, Command, CommandError, DirtySet};

/// One change of the sections of a page.
#[derive(Clone, Debug, PartialEq)]
pub enum SectionEdit {
    /// These sections, or none: what is on the page stays.
    Set(Option<Flow>),
    /// A new one at this place.
    Insert(usize, Section),
    /// A copy after it, with all it holds.
    Duplicate(usize),
    /// From one place to another.
    Move(usize, usize),
    /// It goes with all it holds.
    Remove(usize),
    /// The colour of its background, or none.
    Ground(usize, Option<Color>),
}

/// Changes the sections of a page. The history lays them out after it.
#[derive(Clone, Debug)]
pub struct EditSections {
    page: PageId,
    edit: SectionEdit,
    /// The id counter and the page before it.
    record: Option<(u64, Arc<Page>, Arc<Page>)>,
}

impl EditSections {
    #[must_use]
    pub fn new(page: PageId, edit: SectionEdit) -> Self {
        Self {
            page,
            edit,
            record: None,
        }
    }
}

/// `id` and every node below it.
fn below(page: &Page, id: NodeId) -> Vec<NodeId> {
    let mut found = vec![id];
    let mut at = 0;
    while let Some(id) = found.get(at) {
        let children = page.node(*id).map_or(&[][..], |n| &n.children);
        found.extend(children);
        at += 1;
    }
    found
}

fn copy_of(
    doc: &mut DocMut<'_>,
    page: &mut Page,
    section: &Section,
) -> Result<Section, CommandError> {
    let mut ids = BTreeMap::new();
    for id in section.members().flat_map(|id| below(page, id)) {
        let new = doc
            .alloc_node_id()
            .map_err(|_| CommandError::IdSpaceExhausted)?;
        ids.insert(id, new);
    }
    let map = |old: &NodeId| ids.get(old).copied().unwrap_or(*old);
    for (old, new) in &ids {
        let Some(node) = page.node(*old) else {
            continue;
        };
        let mut node = node.clone();
        node.base.id = *new;
        node.children = node.children.iter().map(map).collect();
        if let NodeKind::Line(line) = &mut node.kind {
            for end in [&mut line.start, &mut line.end] {
                if let Some(attached) = &mut end.attached {
                    attached.node = map(&attached.node);
                }
            }
        }
        page.nodes.insert(*new, Arc::new(node));
    }
    // Each copy right over what it is a copy of.
    let roots = std::mem::take(&mut page.roots);
    let held: Vec<NodeId> = section.members().collect();
    for id in roots {
        page.roots.push(id);
        if held.contains(&id) {
            page.roots.push(map(&id));
        }
    }
    let mut copy = section.clone();
    copy.ground = section.ground.as_ref().map(map);
    copy.nodes = section.nodes.iter().map(map).collect();
    Ok(copy)
}

fn remove(page: &mut Page, id: NodeId) {
    for id in below(page, id) {
        page.nodes.remove(&id);
    }
    page.roots.retain(|root| *root != id);
}

/// The background of `section` in `color`: a shape under everything else.
fn ground(
    doc: &mut DocMut<'_>,
    page: &mut Page,
    section: &mut Section,
    color: Option<Color>,
) -> Result<(), CommandError> {
    let now = section.ground.filter(|id| page.nodes.contains_key(id));
    match (now, color) {
        (Some(id), None) => {
            remove(page, id);
            section.ground = None;
        }
        (Some(id), Some(color)) => {
            if let Some(node) = page.nodes.get_mut(&id)
                && let NodeKind::Shape(shape) = &mut Arc::make_mut(node).kind
            {
                shape.fill = Some(color);
            }
        }
        (None, None) => section.ground = None,
        (None, Some(color)) => {
            let id = doc
                .alloc_node_id()
                .map_err(|_| CommandError::IdSpaceExhausted)?;
            // The history gives it its place.
            let place = Placement::new(0.0, section.top, 1.0, section.height);
            let mut base = ElementBase::new(id, place);
            base.locked = true;
            let mut shape = ShapeNode::new(ShapeGeometry::Rect);
            shape.fill = Some(color);
            let node = Node::new(base, NodeKind::Shape(shape));
            page.nodes.insert(id, Arc::new(node));
            page.roots.insert(0, id);
            section.ground = Some(id);
        }
    }
    Ok(())
}

fn edit(doc: &mut DocMut<'_>, page: &mut Page, edit: &SectionEdit) -> Result<(), CommandError> {
    if let SectionEdit::Set(flow) = edit {
        page.flow.clone_from(flow);
        return Ok(());
    }
    let mut flow = page
        .flow
        .take()
        .ok_or(CommandError::InvalidValue("a page without sections"))?;
    let len = flow.sections.len();
    let inside = |index: usize| {
        if index < len {
            Ok(index)
        } else {
            Err(CommandError::IndexOutOfRange { index, len })
        }
    };
    match edit {
        SectionEdit::Set(_) => {}
        SectionEdit::Insert(at, section) => {
            let mut section = section.clone();
            section.nodes.clear();
            section.ground = None;
            flow.sections.insert((*at).min(len), section);
        }
        SectionEdit::Duplicate(at) => {
            let copy = copy_of(doc, page, &flow.sections[inside(*at)?])?;
            flow.sections.insert(at + 1, copy);
        }
        SectionEdit::Move(from, to) => {
            let section = flow.sections.remove(inside(*from)?);
            flow.sections.insert(inside(*to)?, section);
        }
        SectionEdit::Remove(at) => {
            if len == 1 {
                return Err(CommandError::InvalidValue("the only section"));
            }
            let section = flow.sections.remove(inside(*at)?);
            for id in section.members() {
                remove(page, id);
            }
        }
        SectionEdit::Ground(at, color) => {
            ground(doc, page, &mut flow.sections[inside(*at)?], *color)?;
        }
    }
    page.flow = Some(flow);
    Ok(())
}

impl Command for EditSections {
    fn label(&self) -> CommandLabel {
        MessageKey(match self.edit {
            SectionEdit::Set(_) | SectionEdit::Ground(..) => "edit.set_sections",
            SectionEdit::Insert(..) => "edit.insert_section",
            SectionEdit::Duplicate(_) => "edit.duplicate_section",
            SectionEdit::Move(..) => "edit.move_section",
            SectionEdit::Remove(_) => "edit.remove_section",
        })
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        let view = doc.as_doc();
        let missing = CommandError::MissingPage(self.page);
        let at = view.pages().iter().position(|p| p.id == self.page);
        let at = at.ok_or(missing)?;
        let old = Arc::clone(&view.pages()[at]);
        let counter = view.next_id();
        let mut page = (*old).clone();
        let edited = edit(doc, &mut page, &self.edit);
        let valid = page.flow.as_ref().is_none_or(Flow::is_valid);
        if edited.is_err() || !valid {
            doc.restore_next_id(counter);
            edited?;
            return Err(CommandError::InvalidValue("the sections are not valid"));
        }
        let unchanged = page == *old;
        let new = Arc::new(page);
        self.record = Some((counter, old, Arc::clone(&new)));
        if unchanged {
            return Ok(Applied::Unchanged);
        }
        doc.pages_mut()[at] = new;
        Ok(Applied::Changed)
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        let (counter, old, new) = self.record.as_ref().ok_or(CommandError::NotApplied)?;
        let missing = CommandError::MissingPage(self.page);
        let at = doc.as_doc().pages().iter().position(|p| p.id == self.page);
        let at = at.ok_or(missing)?;
        if doc.as_doc().pages()[at] != *new {
            return Err(CommandError::InvalidValue("the page was changed"));
        }
        doc.pages_mut()[at] = Arc::clone(old);
        doc.restore_next_id(*counter);
        Ok(())
    }

    fn touches(&self) -> DirtySet {
        let mut dirty = DirtySet::default();
        dirty.pages.insert(self.page);
        if let Some((_, old, new)) = &self.record {
            for page in [old, new] {
                dirty.nodes.extend(page.nodes.keys().copied());
            }
        }
        dirty
    }
}
