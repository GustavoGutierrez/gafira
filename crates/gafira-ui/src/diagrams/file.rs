//! A diagram as a file (spec 154): the `gafira.diagram` JSON of a saved
//! diagram and of the ones in a package, and the store of the person's own.
//!
//! It holds the nodes a project would, and it is read as one: into a page
//! of a scratch document that has to be valid. Nothing in it is run.

use std::collections::BTreeMap;
use std::sync::Arc;

use gafira_doc::{Document, Dpi, Node, NodeId, NodeKind, Page, PageId, PageSize, RichText};
use gafira_edit::NodeSpec;
use gafira_geom::{Length, Unit};
use gafira_ports::i18n::Locale;
use serde::{Deserialize, Serialize};

use super::{Group, sheet};
use crate::group;
use crate::packs::Localized;

const SCHEMA: &str = "gafira.diagram";
const VERSION: u32 = 1;
/// The largest file, in bytes.
pub(crate) const MOST_BYTES: usize = 2 * 1024 * 1024;
/// The most nodes a diagram has.
pub(crate) const MOST_NODES: usize = 400;

/// Where the diagrams the person saved are kept (spec 154): each a file, by
/// a name of its own.
pub trait DiagramStore {
    /// Every one of them, by the time it was saved.
    fn list(&self) -> Vec<(String, Vec<u8>)>;

    /// Keeps `bytes` as a new diagram.
    ///
    /// # Errors
    /// What failed on disk.
    fn add(&self, bytes: &[u8]) -> Result<(), String>;

    /// Deletes the diagram `id`.
    ///
    /// # Errors
    /// What failed on disk.
    fn remove(&self, id: &str) -> Result<(), String>;
}

/// The file, as it is written.
#[derive(Serialize, Deserialize)]
struct File {
    schema: String,
    version: u32,
    #[serde(default)]
    name: Localized,
    group: String,
    #[serde(default = "default_share")]
    share: f64,
    roots: Vec<NodeId>,
    /// As a project lists them.
    nodes: Vec<Arc<Node>>,
    /// What each paragraph says in another language, by its language and by
    /// what it says here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    words: Words,
}

type Words = BTreeMap<String, BTreeMap<String, String>>;

fn default_share() -> f64 {
    sheet::SHARE
}

/// A diagram that is not one of the built-in ones.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Saved {
    pub name: Localized,
    pub group: Group,
    /// The part of the page it takes at most.
    pub share: f64,
    /// Its parts, joined as [`sheet::placed`] wants them.
    pub parts: Vec<NodeSpec>,
    pub words: Words,
}

/// Whether what is in the diagram can be in one: groups, shapes, texts and
/// lines, without files of their own.
fn fits(node: &Node) -> bool {
    matches!(
        node.kind,
        NodeKind::Group(_) | NodeKind::Shape(_) | NodeKind::Text(_) | NodeKind::Line(_)
    ) && node.base.finish.assets().next().is_none()
        && node.base.data_link.is_none()
        && node.base.show_when.is_none()
}

/// Whether `nodes` of `page` can be saved as a diagram.
pub(crate) fn can_save(page: &Page, nodes: &[NodeId]) -> bool {
    let all: Vec<NodeId> = nodes
        .iter()
        .flat_map(|id| super::below(page, *id))
        .collect();
    let drawn = |id: &NodeId| {
        page.node(*id)
            .is_some_and(|n| !matches!(n.kind, NodeKind::Group(_)))
    };
    all.len() <= MOST_NODES
        && all.iter().any(drawn)
        && all.iter().all(|id| page.node(*id).is_some_and(fits))
}

/// `nodes` of `page` as a diagram; `None` when they cannot be one.
pub(crate) fn save(page: &Page, nodes: &[NodeId], name: &str, group: Group) -> Option<Saved> {
    if !can_save(page, nodes) {
        return None;
    }
    // A group alone is what the diagram is: it goes in as a group again.
    let children = match nodes {
        [one] => page
            .node(*one)
            .filter(|n| matches!(n.kind, NodeKind::Group(_)) && n.base.opacity >= 1.0)
            .map(|n| n.children.clone()),
        _ => None,
    };
    let parts = group::copies(page, children.as_deref().unwrap_or(nodes));
    let name = name.trim().to_owned();
    Some(Saved {
        name: Localized {
            es: name.clone(),
            en: name,
            ..Localized::default()
        },
        group,
        share: sheet::SHARE,
        parts: group::numbered(parts, 1),
        words: Words::new(),
    })
}

/// The page that holds `parts`, their ids from 1 in preorder.
pub(super) fn page_with(parts: &[NodeSpec]) -> Page {
    fn put(spec: &NodeSpec, next: &mut u64, page: &mut Page) -> NodeId {
        let id = NodeId::new(*next);
        *next += 1;
        let mut base = gafira_doc::ElementBase::new(id, spec.placement);
        base.name.clone_from(&spec.name);
        base.opacity = spec.opacity;
        base.blend = spec.blend;
        base.visible = spec.visible;
        base.locked = spec.locked;
        base.finish = spec.finish.clone();
        base.theme = spec.theme.clone();
        let mut node = Node::new(base, spec.kind.clone());
        node.children = spec
            .children
            .iter()
            .map(|child| put(child, next, page))
            .collect();
        page.nodes.insert(id, Arc::new(node));
        id
    }
    let px = |v| Length::new(v, Unit::Px);
    let size = PageSize {
        width: px(1920.0),
        height: px(1080.0),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let mut next = 1;
    page.roots = parts
        .iter()
        .map(|part| put(part, &mut next, &mut page))
        .collect();
    page
}

/// The bytes of the file of `diagram`.
pub(crate) fn write(diagram: &Saved) -> Option<Vec<u8>> {
    let page = page_with(&diagram.parts);
    let file = File {
        schema: SCHEMA.to_owned(),
        version: VERSION,
        name: diagram.name.clone(),
        group: diagram.group.code().to_owned(),
        share: diagram.share,
        roots: page.roots,
        nodes: page.nodes.into_values().collect(),
        words: diagram.words.clone(),
    };
    serde_json::to_vec(&file).ok()
}

/// The diagram in `bytes`; `None` for anything that is not a valid one.
pub(crate) fn read(bytes: &[u8]) -> Option<Saved> {
    if bytes.len() > MOST_BYTES {
        return None;
    }
    let file: File = serde_json::from_slice(bytes).ok()?;
    let group = Group::ALL.into_iter().find(|g| g.code() == file.group)?;
    if file.schema != SCHEMA
        || file.version != VERSION
        || !(0.05..=1.0).contains(&file.share)
        || !(1..=MOST_NODES).contains(&file.nodes.len())
        || !file.nodes.iter().all(|node| fits(node))
    {
        return None;
    }
    let count = file.nodes.len();
    let nodes: BTreeMap<NodeId, Arc<Node>> =
        file.nodes.into_iter().map(|n| (n.base.id, n)).collect();
    // What it is stuck to is in it, and is no line.
    let stuck = nodes.values().all(|node| match &node.kind {
        NodeKind::Line(line) => [&line.start, &line.end].into_iter().all(|end| {
            end.attached.is_none_or(|a| {
                a.at.iter().all(|v| v.is_finite())
                    && nodes
                        .get(&a.node)
                        .is_some_and(|n| !matches!(n.kind, NodeKind::Line(_)))
            })
        }),
        _ => true,
    });
    let next = nodes.keys().map(|id| id.get()).max()?.checked_add(1)?;
    if !stuck || nodes.len() != count {
        return None;
    }
    // Ids are one series in a document: the page takes the one after.
    let mut page = page_with(&[]);
    page.id = PageId::new(next);
    let last = next.checked_add(1)?;
    (page.roots, page.nodes) = (file.roots, nodes);
    let document = Document::from_parts(last, Dpi::new(96), vec![Arc::new(page)]).ok()?;
    let page = document.pages().first()?;
    let parts = group::numbered(group::copies(page, &page.roots), 1);
    let around = sheet::around(&parts);
    let sound = |v: f64| v.is_finite() && v > 0.0;
    (sound(around.width()) && sound(around.height())).then_some(Saved {
        name: file.name,
        group,
        share: file.share,
        parts,
        words: file.words,
    })
}

impl Saved {
    /// As a group on a page of `page_px` (see [`sheet::placed`]), with its
    /// words in the language of `locale` when it has them.
    pub(crate) fn spec(
        &self,
        locale: Locale,
        around: ((f64, f64), Option<(f64, f64)>),
        next: u64,
        name: String,
    ) -> NodeSpec {
        let mut parts = self.parts.clone();
        if let Some(words) = self.words.get(locale.tag()) {
            for part in &mut parts {
                say(part, words);
            }
        }
        sheet::placed(parts, self.share, around, next, name)
    }
}

/// Every paragraph of `spec` that `words` knows, in its other language.
fn say(spec: &mut NodeSpec, words: &BTreeMap<String, String>) {
    let change = |text: &mut RichText| {
        for paragraph in &mut text.paragraphs {
            let now: String = paragraph.spans.iter().map(|s| s.text.as_str()).collect();
            if let Some(other) = words.get(&now)
                && let Some(first) = paragraph.spans.first_mut()
            {
                first.text.clone_from(other);
                paragraph.spans.truncate(1);
            }
        }
    };
    match &mut spec.kind {
        NodeKind::Text(text) => change(&mut text.content),
        NodeKind::Shape(shape) => {
            if let Some(text) = &mut shape.text {
                change(&mut text.content);
            }
        }
        NodeKind::Line(line) => {
            if let Some(label) = &mut line.label {
                change(&mut label.content);
            }
        }
        _ => {}
    }
    for child in &mut spec.children {
        say(child, words);
    }
}
