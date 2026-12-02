//! The commands of themes (spec 136).
//!
//! - [`SetPageThemes`] changes the table of colours and families of pages.
//!   It reads and writes nothing of their elements.
//! - [`AssignRoles`] says which paints and letters of elements follow a
//!   role. It is the person's own step, apart from choosing a theme.
//! - [`Relinked`] wraps any other command: the editor works on the page as
//!   its theme shows it, so an edit may write a theme colour back into an
//!   element. Such a paint still follows its role; one given another
//!   colour is from then on its own.

use std::any::Any;

use gafira_color::Color;
use gafira_doc::msg::{CommandLabel, MessageKey};
use gafira_doc::{
    DocMut, Document, NodeId, PageBackground, PageId, PageTheme, ThemeLinks, text_family,
};

use crate::{Applied, Command, CommandError, DirtySet, MergeKey};

/// Gives each page its theme, or none.
#[derive(Clone, Debug)]
pub struct SetPageThemes {
    themes: Vec<(PageId, Option<PageTheme>)>,
    /// What `apply` replaced, for `revert`.
    old: Vec<(PageId, Option<PageTheme>)>,
    /// Whether `apply` ran, even when it found nothing to change.
    applied: bool,
}

impl SetPageThemes {
    /// Each page of `themes` takes its theme.
    #[must_use]
    pub fn new(themes: Vec<(PageId, Option<PageTheme>)>) -> Self {
        Self {
            themes,
            old: Vec::new(),
            applied: false,
        }
    }
}

impl Command for SetPageThemes {
    fn label(&self) -> CommandLabel {
        MessageKey("edit.set_theme")
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        if self.themes.is_empty() {
            return Err(CommandError::InvalidValue("pages to theme"));
        }
        let view = doc.as_doc();
        let mut old = Vec::with_capacity(self.themes.len());
        for (id, _) in &self.themes {
            let page = view.page(*id).ok_or(CommandError::MissingPage(*id))?;
            old.push((*id, page.theme.clone()));
        }
        self.applied = true;
        if old == self.themes {
            self.old.clear();
            return Ok(Applied::Unchanged);
        }
        for (id, theme) in &self.themes {
            if let Some(page) = doc.page_mut(*id) {
                page.theme.clone_from(theme);
            }
        }
        self.old = old;
        Ok(Applied::Changed)
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        if !self.applied {
            return Err(CommandError::NotApplied);
        }
        for (id, theme) in std::mem::take(&mut self.old).into_iter().rev() {
            if let Some(page) = doc.page_mut(id) {
                page.theme = theme;
            }
        }
        self.applied = false;
        Ok(())
    }

    /// The pages: their look changes, their elements do not.
    fn touches(&self) -> DirtySet {
        DirtySet {
            pages: self.themes.iter().map(|(id, _)| *id).collect(),
            nodes: Default::default(),
        }
    }
}

/// Says what of the elements of a page follows the theme, and whether its
/// solid background does.
#[derive(Clone, Debug)]
pub struct AssignRoles {
    page: PageId,
    nodes: Vec<(NodeId, ThemeLinks)>,
    /// `Some` changes the link of the background: the colour it is linked
    /// with, or none.
    ground: Option<Option<Color>>,
    old_nodes: Vec<(NodeId, ThemeLinks)>,
    old_ground: Option<Option<Color>>,
    applied: bool,
}

impl AssignRoles {
    /// Each element of `nodes` on `page` takes its links; with `ground`,
    /// the background takes its own.
    #[must_use]
    pub fn new(
        page: PageId,
        nodes: Vec<(NodeId, ThemeLinks)>,
        ground: Option<Option<Color>>,
    ) -> Self {
        Self {
            page,
            nodes,
            ground,
            old_nodes: Vec::new(),
            old_ground: None,
            applied: false,
        }
    }
}

impl Command for AssignRoles {
    fn label(&self) -> CommandLabel {
        MessageKey("edit.assign_roles")
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        let view = doc.as_doc();
        let page = view
            .page(self.page)
            .ok_or(CommandError::MissingPage(self.page))?;
        let mut old_nodes = Vec::with_capacity(self.nodes.len());
        for (id, _) in &self.nodes {
            let node = page.node(*id).ok_or(CommandError::MissingNode(*id))?;
            old_nodes.push((*id, node.base.theme.clone()));
        }
        let old_ground = self.ground.map(|_| page.ground_link);
        self.applied = true;
        if old_nodes == self.nodes && old_ground == self.ground {
            self.old_nodes.clear();
            self.old_ground = None;
            return Ok(Applied::Unchanged);
        }
        for (id, links) in &self.nodes {
            if let Some(node) = doc.node_mut(self.page, *id) {
                node.base.theme.clone_from(links);
            }
        }
        if let (Some(ground), Some(page)) = (self.ground, doc.page_mut(self.page)) {
            page.ground_link = ground;
        }
        self.old_nodes = old_nodes;
        self.old_ground = old_ground;
        Ok(Applied::Changed)
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        if !self.applied {
            return Err(CommandError::NotApplied);
        }
        for (id, links) in std::mem::take(&mut self.old_nodes) {
            if let Some(node) = doc.node_mut(self.page, id) {
                node.base.theme = links;
            }
        }
        if let (Some(ground), Some(page)) = (self.old_ground.take(), doc.page_mut(self.page)) {
            page.ground_link = ground;
        }
        self.applied = false;
        Ok(())
    }

    fn touches(&self) -> DirtySet {
        DirtySet {
            pages: std::iter::once(self.page).collect(),
            nodes: self.nodes.iter().map(|(id, _)| *id).collect(),
        }
    }
}

/// A link brought up to date, and what it held before.
#[derive(Clone, Debug)]
enum Synced {
    Color(PageId, NodeId, usize, Color),
    Font(PageId, NodeId, String),
    Ground(PageId, Color),
}

/// The links whose paint now holds the colour of its role instead of the
/// colour it was linked with: the edit wrote the colour shown back.
fn stale(doc: &Document) -> Vec<(Synced, Synced)> {
    let mut out = Vec::new();
    for page in doc.pages() {
        let Some(theme) = &page.theme else {
            continue;
        };
        if let Some(at) = page.ground_link
            && let Some(PageBackground::Solid(now)) = page.background
            && now != at
            && theme.colors.get(&gafira_doc::ColorRole::Canvas) == Some(&now)
        {
            out.push((Synced::Ground(page.id, at), Synced::Ground(page.id, now)));
        }
        for (id, node) in &page.nodes {
            for (index, link) in node.base.theme.colors.iter().enumerate() {
                if let Some(now) = link.slot.color(node)
                    && now != link.at
                    && theme.colors.get(&link.role) == Some(&now)
                {
                    out.push((
                        Synced::Color(page.id, *id, index, link.at),
                        Synced::Color(page.id, *id, index, now),
                    ));
                }
            }
            if let Some(link) = &node.base.theme.font
                && let Some(now) = text_family(node)
                && now != link.at
                && theme.fonts.get(&link.role).map(String::as_str) == Some(now)
            {
                out.push((
                    Synced::Font(page.id, *id, link.at.clone()),
                    Synced::Font(page.id, *id, now.to_owned()),
                ));
            }
        }
    }
    out
}

/// Writes what `link` holds into the link it names.
fn write(doc: &mut DocMut<'_>, link: &Synced) {
    match link {
        Synced::Color(page, node, index, at) => {
            if let Some(link) = doc
                .node_mut(*page, *node)
                .and_then(|node| node.base.theme.colors.get_mut(*index))
            {
                link.at = *at;
            }
        }
        Synced::Font(page, node, at) => {
            if let Some(link) = doc
                .node_mut(*page, *node)
                .and_then(|node| node.base.theme.font.as_mut())
            {
                link.at.clone_from(at);
            }
        }
        Synced::Ground(page, at) => {
            if let Some(page) = doc.page_mut(*page) {
                page.ground_link = Some(*at);
            }
        }
    }
}

/// A command and the links it leaves to bring up to date: one undo step.
#[derive(Debug)]
pub struct Relinked {
    inner: Box<dyn Command>,
    /// The links brought up to date, as they were, in order.
    old: Vec<Synced>,
}

impl Relinked {
    #[must_use]
    pub fn new(inner: Box<dyn Command>) -> Self {
        Self {
            inner,
            old: Vec::new(),
        }
    }
}

impl Command for Relinked {
    fn label(&self) -> CommandLabel {
        self.inner.label()
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        let applied = self.inner.apply(doc)?;
        if applied == Applied::Changed {
            for (old, new) in stale(doc.as_doc()) {
                write(doc, &new);
                self.old.push(old);
            }
        }
        Ok(applied)
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        // The links first: the command's own revert checks nothing of them.
        let old = std::mem::take(&mut self.old);
        match self.inner.revert(doc) {
            Ok(()) => {
                for link in old.iter().rev() {
                    write(doc, link);
                }
                Ok(())
            }
            Err(error) => {
                self.old = old;
                Err(error)
            }
        }
    }

    fn merge_key(&self) -> Option<MergeKey> {
        self.inner.merge_key()
    }

    fn merge(&mut self, next: Box<dyn Command>) -> Result<(), Box<dyn Command>> {
        if !(&*next as &dyn Any).is::<Self>() {
            return self.inner.merge(next);
        }
        let any: Box<dyn Any + Send + Sync> = next;
        let Ok(other) = any.downcast::<Self>() else {
            unreachable!("probed above");
        };
        let Self { inner, old } = *other;
        match self.inner.merge(inner) {
            Ok(()) => {
                self.old.extend(old);
                Ok(())
            }
            Err(inner) => Err(Box::new(Self { inner, old })),
        }
    }

    fn touches(&self) -> DirtySet {
        self.inner.touches()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_color::Rgba;
    use gafira_doc::{
        ColorLink, ColorRole, Dpi, ElementBase, Node, NodeKind, Page, PageSize, PaintSlot,
        Placement, ShapeGeometry, ShapeNode,
    };
    use gafira_geom::{Length, Unit};

    use super::*;
    use crate::{History, Property, SetProperty};

    fn rgb(r: f32, g: f32, b: f32) -> Color {
        Color::Srgb(Rgba::new(r, g, b, 1.0))
    }

    const PAGE: PageId = PageId::new(1);
    const SHAPE: NodeId = NodeId::new(2);

    /// A page with a red rectangle on a red background.
    fn document() -> Document {
        let size = PageSize {
            width: Length::new(100.0, Unit::Px),
            height: Length::new(100.0, Unit::Px),
        };
        let mut page = Page::new(PAGE, String::new(), size);
        page.background = Some(PageBackground::Solid(rgb(1.0, 0.0, 0.0)));
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.fill = Some(rgb(1.0, 0.0, 0.0));
        page.nodes.insert(
            SHAPE,
            Arc::new(Node::new(
                ElementBase::new(SHAPE, Placement::new(0.0, 0.0, 10.0, 10.0)),
                NodeKind::Shape(shape),
            )),
        );
        page.roots = vec![SHAPE];
        Document::from_parts(10, Dpi::new(96), vec![Arc::new(page)]).expect("valid")
    }

    fn links() -> ThemeLinks {
        ThemeLinks {
            colors: vec![ColorLink {
                slot: PaintSlot::Fill,
                role: ColorRole::Accent1,
                at: rgb(1.0, 0.0, 0.0),
            }],
            font: None,
        }
    }

    fn theme(accent: Color) -> PageTheme {
        PageTheme {
            id: "test".to_owned(),
            version: 1,
            variant: None,
            colors: [
                (ColorRole::Accent1, accent),
                (ColorRole::Canvas, rgb(0.0, 0.0, 0.0)),
            ]
            .into_iter()
            .collect(),
            fonts: Default::default(),
        }
    }

    fn run(history: &mut History, command: impl Command + 'static) -> Applied {
        history
            .execute(
                Box::new(Relinked::new(Box::new(command))),
                Default::default(),
            )
            .expect("applies")
    }

    fn fill(doc: &Document) -> Option<Color> {
        PaintSlot::Fill.color(doc.page(PAGE)?.node(SHAPE)?)
    }

    // CA-01: giving a page a theme changes its table and nothing of its
    // elements; the same theme again is no edit; undo gives the page back.
    #[test]
    fn s136_10_a_theme_changes_the_page_not_its_elements() {
        let mut history = History::new(document()).expect("valid");
        assert_eq!(
            run(
                &mut history,
                AssignRoles::new(PAGE, vec![(SHAPE, links())], Some(Some(rgb(1.0, 0.0, 0.0))))
            ),
            Applied::Changed
        );
        let linked = history.document().clone();
        let green = rgb(0.0, 1.0, 0.0);
        let set = || SetPageThemes::new(vec![(PAGE, Some(theme(green)))]);
        assert_eq!(run(&mut history, set()), Applied::Changed);
        let themed = history.document().clone();
        assert_eq!(
            themed.pages()[0].nodes,
            linked.pages()[0].nodes,
            "the elements"
        );
        assert_eq!(themed.pages()[0].background, linked.pages()[0].background);
        assert_eq!(
            fill(&themed.themed()),
            Some(green),
            "shown in the role's colour"
        );
        assert_eq!(run(&mut history, set()), Applied::Unchanged);
        history.undo().expect("undo");
        assert_eq!(history.document().pages(), linked.pages());
        history.redo().expect("redo");
        assert_eq!(history.document().pages(), themed.pages());
        // A page the design lacks, or no page at all.
        let stranger = SetPageThemes::new(vec![(PageId::new(9), None)]);
        assert!(
            history
                .execute(Box::new(stranger), Default::default())
                .is_err()
        );
        let none = SetPageThemes::new(Vec::new());
        assert!(history.execute(Box::new(none), Default::default()).is_err());
        assert_eq!(history.document().pages(), themed.pages());
    }

    // RF-07, §3.1: assigning roles is its own step and changes no colour;
    // undo takes the links away.
    #[test]
    fn s136_11_roles_are_assigned_in_their_own_step() {
        let before = document();
        let mut history = History::new(before.clone()).expect("valid");
        let assign =
            || AssignRoles::new(PAGE, vec![(SHAPE, links())], Some(Some(rgb(1.0, 0.0, 0.0))));
        assert_eq!(run(&mut history, assign()), Applied::Changed);
        let after = history.document().clone();
        let page = &after.pages()[0];
        assert_eq!(page.node(SHAPE).expect("shape").base.theme, links());
        assert_eq!(page.ground_link, Some(rgb(1.0, 0.0, 0.0)));
        assert_eq!(fill(&after), fill(&before), "no colour changes");
        assert_eq!(run(&mut history, assign()), Applied::Unchanged);
        history.undo().expect("undo");
        assert_eq!(history.document().pages(), before.pages());
        let missing = AssignRoles::new(PAGE, vec![(NodeId::new(99), links())], None);
        assert!(
            history
                .execute(Box::new(missing), Default::default())
                .is_err()
        );
        assert_eq!(history.document().pages(), before.pages());
    }

    // §3.1: the editor edits the page as its theme shows it. An edit that
    // writes the colour shown back keeps the paint on its role, so the
    // next theme still changes it; a colour set by hand is the person's.
    #[test]
    fn s136_12_an_edit_keeps_the_links_it_does_not_change() {
        let (green, blue, pink) = (rgb(0.0, 1.0, 0.0), rgb(0.0, 0.0, 1.0), rgb(1.0, 0.5, 0.5));
        let mut history = History::new(document()).expect("valid");
        run(
            &mut history,
            AssignRoles::new(PAGE, vec![(SHAPE, links())], None),
        );
        run(
            &mut history,
            SetPageThemes::new(vec![(PAGE, Some(theme(green)))]),
        );
        let themed = history.document().clone();
        // The editor writes the fill it sees, green, with another edit.
        let seen = SetProperty::new(PAGE, vec![SHAPE], Property::Fill(Some(green)), None);
        run(&mut history, seen);
        assert_eq!(fill(&history.document().themed()), Some(green));
        run(
            &mut history,
            SetPageThemes::new(vec![(PAGE, Some(theme(blue)))]),
        );
        assert_eq!(
            fill(&history.document().themed()),
            Some(blue),
            "still on its role"
        );
        // Undo of the edit gives the link back as it was.
        history.undo().expect("undo the theme");
        history.undo().expect("undo the edit");
        assert_eq!(history.document().pages(), themed.pages());
        // A colour of the person's own.
        let own = SetProperty::new(PAGE, vec![SHAPE], Property::Fill(Some(pink)), None);
        run(&mut history, own);
        run(
            &mut history,
            SetPageThemes::new(vec![(PAGE, Some(theme(blue)))]),
        );
        assert_eq!(fill(&history.document().themed()), Some(pink), "kept");
    }
}
