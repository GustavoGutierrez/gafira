//! Every core command runs the six 02 §10 laws (ARQ-81).

use std::sync::Arc;

use gafira_color::{Color, Rgba};
use gafira_doc::msg::{CommandLabel, MessageKey};
use gafira_doc::{
    AssetEntry, AssetRef, AssetStorage, BlendMode, ContentHash, DocMut, Document, Dpi, FinishStack,
    GroupNode, NodeId, NodeKind, Page, PageId, PageSize, Placement, ReliefFinish, ShadowFinish,
    ShapeGeometry, ShapeNode,
};
use gafira_edit::{
    Applied, ApplyTemplate, AssignRoles, Command, CommandError, DirtySet, DuplicatePage, GestureId,
    InsertAsset, InsertNodes, InsertPage, NodeSpec, Property, Relinked, RemoveNodes, RemovePage,
    Reorder, ReorderPage, Reparent, ResizePages, RestoreVersion, SetData, SetPageThemes,
    SetProperty, SetTables, Transaction,
};
use gafira_geom::{Length, Unit};
use gafira_testkit::prop_command;
use proptest::prelude::*;

fn placement() -> impl Strategy<Value = Placement> {
    (
        -1.0e6..1.0e6_f64,
        -1.0e6..1.0e6_f64,
        0.0..1.0e6_f64,
        0.0..1.0e6_f64,
        -720.0..720.0_f64,
        -89.9..89.9_f64,
    )
        .prop_map(|(x, y, w, h, rotation_deg, skew)| Placement {
            rotation_deg,
            skew,
            skew_y: -skew / 2.0,
            ..Placement::new(x, y, w, h)
        })
}

fn fill() -> impl Strategy<Value = Option<Color>> {
    prop_oneof![
        Just(None),
        ([-4.0..4.0_f32, -4.0..4.0, -4.0..4.0], 0.0..=1.0_f32)
            .prop_map(|(c, a)| Some(Color::Srgb(Rgba::new(c[0], c[1], c[2], a)))),
    ]
}

/// Mostly valid values, plus a few the command must refuse.
fn property() -> impl Strategy<Value = Property> {
    prop_oneof![
        prop_oneof![Just(None), "[a-z]{0,6}".prop_map(Some)].prop_map(Property::Name),
        placement().prop_map(Property::Placement),
        prop_oneof![Just(0.0_f32), Just(1.0), Just(0.5), 0.0..=1.0_f32].prop_map(Property::Opacity),
        prop_oneof![Just(f32::NAN), Just(1.5_f32), Just(-0.5)].prop_map(Property::Opacity),
        prop_oneof![Just(BlendMode::Normal), Just(BlendMode::Multiply)].prop_map(Property::Blend),
        any::<bool>().prop_map(Property::Visible),
        any::<bool>().prop_map(Property::Locked),
        // S143-08: valid keys, and one the command must refuse.
        prop_oneof![
            Just(None),
            "[a-z]{1,6}".prop_map(Some),
            Just(Some("1 x".to_owned()))
        ]
        .prop_map(Property::DataLink),
        // S144-07: a rule, none, and one the command must refuse.
        prop_oneof![
            Just(None),
            "[a-z]{1,6}".prop_map(Some),
            Just(Some("1 x".to_owned()))
        ]
        .prop_map(|column| {
            Property::ShowWhen(column.map(|column| {
                Box::new(gafira_doc::ShowWhen {
                    all: true,
                    conditions: vec![gafira_doc::Condition {
                        column,
                        compare: gafira_doc::Compare::Greater,
                        value: "9".to_owned(),
                        upto: String::new(),
                    }],
                    otherwise: None,
                })
            }))
        }),
        fill().prop_map(Property::Fill),
        // S147-03: an outline gradient, none, and one with a single stop
        // the command must refuse.
        (1..=3_usize, -360.0..360.0_f64).prop_map(|(stops, angle_deg)| {
            Property::StrokeGradient((stops > 0).then(|| {
                gafira_doc::Gradient {
                    kind: gafira_doc::GradientKind::Linear { angle_deg },
                    stops: (0..stops)
                        .map(|i| gafira_doc::GradientStop {
                            offset: i as f32 / 2.0,
                            color: Color::Srgb(Rgba::new(0.2, 0.4, 0.6, 1.0)),
                        })
                        .collect(),
                }
            }))
        }),
        Just(Property::StrokeGradient(None)),
        prop_oneof![Just(ShapeGeometry::Rect), Just(ShapeGeometry::Ellipse)]
            .prop_map(Property::Geometry),
        finish().prop_map(|stack| Property::Finish(Box::new(stack))),
        // A path's box and points together (spec 128), and a path out of
        // the unit box's range, which the command must refuse.
        (
            placement(),
            0.0..=1.0_f64,
            prop_oneof![Just(1.0_f64), Just(9.0)]
        )
            .prop_map(|(at, y, far)| {
                use gafira_doc::{PathCommand, ShapePath};
                let path = ShapePath {
                    commands: vec![
                        PathCommand::MoveTo([0.0, y]),
                        PathCommand::CubicTo([0.3, 0.0], [0.6, 1.0], [far, 1.0 - y]),
                    ],
                };
                Property::Reshape(at, ShapeGeometry::Path(path))
            }),
        // S171-12: a text on a path, none, and one moved too far, which the
        // command must refuse.
        (
            placement(),
            prop_oneof![Just(None), Just(Some(0.5_f64)), Just(Some(9.0))]
        )
            .prop_map(|(at, shift)| {
                use gafira_doc::{PathCommand, ShapePath, TextPath};
                Property::TextPath(
                    at,
                    shift.map(|shift| {
                        let commands = vec![
                            PathCommand::MoveTo([0.0, 0.5]),
                            PathCommand::LineTo([1.0, 0.5]),
                        ];
                        Box::new(TextPath {
                            shift,
                            ..TextPath::new(ShapePath { commands })
                        })
                    }),
                )
            }),
    ]
}

/// No finish, a relief or a shadow, and one the command must refuse
/// (spec 117).
fn finish() -> impl Strategy<Value = FinishStack> {
    prop_oneof![
        Just(FinishStack::default()),
        (0.0..=200.0_f64).prop_map(|width| FinishStack {
            relief: Some(ReliefFinish {
                width,
                ..ReliefFinish::default()
            }),
            ..FinishStack::default()
        }),
        (0.0..=1.0_f64).prop_map(|opacity| FinishStack {
            shadow: Some(ShadowFinish {
                opacity,
                ..ShadowFinish::default()
            }),
            ..FinishStack::default()
        }),
        // Spec 125: people on an element that is not a photo, with a mask
        // that is not in the document: refused.
        (1..=3_u32).prop_map(|found| FinishStack {
            people: Some(gafira_doc::PeopleOutline::new(
                gafira_doc::AssetRef::new(gafira_doc::ContentHash([3; 32])),
                found,
            )),
            ..FinishStack::default()
        }),
        Just(FinishStack {
            relief: Some(ReliefFinish {
                width: f64::NAN,
                ..ReliefFinish::default()
            }),
            ..FinishStack::default()
        }),
    ]
}

/// Targets one page of `doc` (sometimes a missing one) and a few of its
/// nodes (sometimes a missing one). Small choices make merges likely.
fn set_property(doc: &Document) -> BoxedStrategy<SetProperty> {
    let pages: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    let ids: Vec<Vec<NodeId>> = doc
        .pages()
        .iter()
        .map(|p| p.nodes.keys().copied().collect())
        .collect();
    let page_index = prop_oneof![
        9 => 0..pages.len().max(1),
        1 => Just(pages.len()),
    ];
    let target = page_index.prop_flat_map(move |i| {
        let page = pages.get(i).copied().unwrap_or(PageId::new(u64::MAX));
        let present = ids.get(i).cloned().unwrap_or_default();
        // A missing node is the rare case, so most commands reach the
        // success path and law 6 gets to run.
        let node = if present.is_empty() {
            Just(NodeId::new(u64::MAX)).boxed()
        } else {
            prop_oneof![
                9 => prop::sample::select(present),
                1 => Just(NodeId::new(u64::MAX)),
            ]
            .boxed()
        };
        (Just(page), prop::collection::vec(node, 1..=2))
    });
    let gesture = prop_oneof![Just(None), (0..2_u64).prop_map(|g| Some(GestureId(g)))];
    (target, property(), gesture)
        .prop_map(|((page, nodes), value, gesture)| SetProperty::new(page, nodes, value, gesture))
        .boxed()
}

#[test]
fn set_property_obeys_the_command_laws() {
    prop_command(set_property);
}

/// Always the same page, node and gesture, so every pair of commands can
/// merge and law 6 runs on almost every case.
fn drag(doc: &Document) -> BoxedStrategy<SetProperty> {
    let target = doc
        .pages()
        .iter()
        .find_map(|p| p.nodes.keys().next().map(|n| (p.id, *n)));
    let Some((page, node)) = target else {
        return Just(SetProperty::new(
            PageId::new(1),
            vec![],
            Property::Visible(true),
            None,
        ))
        .boxed();
    };
    prop_oneof![
        placement().prop_map(Property::Placement),
        (0.0..=1.0_f32).prop_map(Property::Opacity)
    ]
    .prop_map(move |value| SetProperty::new(page, vec![node], value, Some(GestureId(0))))
    .boxed()
}

#[test]
fn merged_set_property_drags_obey_the_command_laws() {
    prop_command(drag);
}

/// A page of `doc` (sometimes a missing one) with a pool of its node ids.
fn page_and_pool(doc: &Document) -> BoxedStrategy<(PageId, Vec<NodeId>)> {
    let pages: Vec<(PageId, Vec<NodeId>)> = doc
        .pages()
        .iter()
        .map(|p| (p.id, p.nodes.keys().copied().collect()))
        .collect();
    (0..=pages.len())
        .prop_map(move |i| {
            pages
                .get(i)
                .cloned()
                .unwrap_or((PageId::new(u64::MAX), Vec::new()))
        })
        .boxed()
}

/// Small trees of shapes and groups; one case in twenty has an opacity
/// `validate()` refuses.
fn node_spec() -> impl Strategy<Value = NodeSpec> {
    let leaf = (
        placement(),
        prop_oneof![19 => Just(1.0_f32), 1 => Just(1.5_f32)],
    )
        .prop_map(|(at, opacity)| NodeSpec {
            opacity,
            ..NodeSpec::new(NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)), at)
        });
    leaf.prop_recursive(2, 6, 3, |inner| {
        (placement(), prop::collection::vec(inner, 0..=3)).prop_map(|(at, kids)| {
            NodeSpec::new(NodeKind::Group(GroupNode::default()), at).with_children(kids)
        })
    })
}

/// A page id, its root count, and each node id with its child count.
type PageShape = (PageId, usize, Vec<(NodeId, usize)>);

/// A page, a parent (a root insert, a node of the page, or a missing one) and
/// an index that is mostly inside `0..=len` and sometimes past it.
fn insert_nodes(doc: &Document) -> BoxedStrategy<InsertNodes> {
    let sizes: Vec<PageShape> = doc
        .pages()
        .iter()
        .map(|p| {
            let kids = p.nodes.values().map(|n| (n.base.id, n.children.len()));
            (p.id, p.roots.len(), kids.collect())
        })
        .collect();
    let target = (0..=sizes.len(), any::<prop::sample::Index>()).prop_flat_map(move |(i, pick)| {
        let Some((page, roots, nodes)) = sizes.get(i).cloned() else {
            return Just((PageId::new(u64::MAX), None, 0)).boxed();
        };
        let mut parents: Vec<(Option<NodeId>, usize)> = vec![(None, roots)];
        parents.extend(nodes.iter().map(|(id, len)| (Some(*id), *len)));
        parents.push((Some(NodeId::new(u64::MAX)), 0));
        let (parent, len) = parents[pick.index(parents.len())];
        Just((page, parent, len)).boxed()
    });
    (
        target,
        0..=6_usize,
        prop::collection::vec(node_spec(), 0..=2),
    )
        .prop_map(|((page, parent, len), over, specs)| {
            let index = if over == 6 { len + 1 } else { over.min(len) };
            InsertNodes::new(page, parent, index, specs)
        })
        .boxed()
}

#[test]
fn insert_nodes_obeys_the_command_laws() {
    prop_command(insert_nodes);
}

/// One to three nodes of one page, sometimes a missing one.
fn remove_nodes(doc: &Document) -> BoxedStrategy<RemoveNodes> {
    page_and_pool(doc)
        .prop_flat_map(|(page, mut pool)| {
            pool.push(NodeId::new(u64::MAX));
            let nodes = prop::collection::vec(prop::sample::select(pool), 0..=3);
            (Just(page), nodes)
        })
        .prop_map(|(page, nodes)| RemoveNodes::new(page, nodes))
        .boxed()
}

#[test]
fn remove_nodes_obeys_the_command_laws() {
    prop_command(remove_nodes);
}

/// A node of `doc` (sometimes a missing one) with its sibling count; the
/// index runs one past it now and then, which the command must refuse.
fn reorder(doc: &Document) -> BoxedStrategy<Reorder> {
    let mut targets: Vec<(PageId, NodeId, usize)> = Vec::new();
    for page in doc.pages() {
        targets.extend(page.roots.iter().map(|id| (page.id, *id, page.roots.len())));
        for node in page.nodes.values() {
            let kids = node.children.len();
            targets.extend(node.children.iter().map(|id| (page.id, *id, kids)));
        }
    }
    targets.push((PageId::new(u64::MAX), NodeId::new(u64::MAX), 0));
    prop::sample::select(targets)
        .prop_flat_map(|(page, node, siblings)| (Just(page), Just(node), 0..=siblings))
        .prop_map(|(page, node, index)| Reorder::new(page, node, index))
        .boxed()
}

#[test]
fn reorder_obeys_the_command_laws() {
    prop_command(reorder);
}

/// One to three nodes of one page (sometimes a missing one) under the roots,
/// a node of the page (shape or group, so cycles and non-containers come up)
/// or a missing node, at a small index.
fn reparent(doc: &Document) -> BoxedStrategy<Reparent> {
    page_and_pool(doc)
        .prop_flat_map(|(page, mut pool)| {
            pool.push(NodeId::new(u64::MAX));
            let nodes = prop::collection::vec(prop::sample::select(pool.clone()), 1..=3);
            let mut parents: Vec<Option<NodeId>> = vec![None];
            parents.extend(pool.iter().map(|id| Some(*id)));
            (
                Just(page),
                nodes,
                prop::sample::select(parents),
                0..=3_usize,
            )
        })
        .prop_map(|(page, nodes, parent, index)| Reparent::new(page, nodes, parent, index))
        .boxed()
}

#[test]
fn reparent_obeys_the_command_laws() {
    prop_command(reparent);
}

/// A page size in any unit, mostly inside the pixel limits and sometimes not.
fn page_size() -> impl Strategy<Value = PageSize> {
    let unit = prop_oneof![
        Just(Unit::Px),
        Just(Unit::Mm),
        Just(Unit::Cm),
        Just(Unit::In),
        Just(Unit::Pt)
    ];
    let side = (
        prop_oneof![9 => 1.0..2_000.0_f64, 1 => 0.0..40_000.0_f64],
        unit,
    )
        .prop_map(|(v, u)| Length::new(v, u));
    (side.clone(), side).prop_map(|(width, height)| PageSize { width, height })
}

/// No transition or one of any kind, its duration sometimes out of range.
fn page_transition() -> impl Strategy<Value = Option<gafira_doc::PageTransition>> {
    prop::option::of(
        (
            prop::sample::select(gafira_doc::TransitionKind::ALL.to_vec()),
            prop::sample::select(gafira_doc::TransitionDirection::ALL.to_vec()),
            0.0..3.3_f64,
        )
            .prop_map(|(kind, direction, seconds)| gafira_doc::PageTransition {
                kind,
                direction,
                seconds,
                colors: None,
                corner: gafira_doc::TransitionCorner::default(),
            }),
    )
}

/// A page field or the DPI. DPI values reach past both ends of the valid
/// range, and the pages the generator builds make some of them overflow.
fn page_property() -> impl Strategy<Value = Property> {
    prop_oneof![
        "[a-z]{0,6}".prop_map(Property::PageName),
        page_size().prop_map(Property::PageSize),
        any::<bool>().prop_map(Property::PageLocked),
        any::<bool>().prop_map(Property::PageHidden),
        page_transition().prop_map(Property::PageTransition),
        prop_oneof![
            8 => 1..=10_000_u32,
            1 => Just(0_u32),
            1 => Just(10_001_u32),
        ]
        .prop_map(|dpi| Property::Dpi(Dpi::new(dpi))),
    ]
}

/// A page of `doc` (sometimes a missing one), a page property and a gesture
/// out of two, so equal keys, and law 6, come up.
fn set_page_property(doc: &Document) -> BoxedStrategy<SetProperty> {
    let mut pages: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    pages.push(PageId::new(u64::MAX));
    let gesture = prop_oneof![Just(None), (0..2_u64).prop_map(|g| Some(GestureId(g)))];
    (prop::sample::select(pages), page_property(), gesture)
        .prop_map(|(page, value, gesture)| match value {
            Property::Dpi(_) => SetProperty::document(value, gesture),
            _ => SetProperty::page(page, value, gesture),
        })
        .boxed()
}

#[test]
fn set_property_on_pages_and_dpi_obeys_the_command_laws() {
    prop_command(set_page_property);
}

/// An index that is mostly inside `0..=len` and sometimes past it, a name and
/// a size that is sometimes outside the pixel limits.
fn insert_page(doc: &Document) -> BoxedStrategy<InsertPage> {
    let len = doc.pages().len();
    (0..=len + 1, "[a-z]{0,6}", page_size())
        .prop_map(|(index, name, size)| InsertPage::new(index, name, size))
        .boxed()
}

#[test]
fn insert_page_obeys_the_command_laws() {
    prop_command(insert_page);
}

/// A page of `doc`, or a missing one now and then.
fn remove_page(doc: &Document) -> BoxedStrategy<RemovePage> {
    let mut pages: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    pages.push(PageId::new(u64::MAX));
    prop::sample::select(pages)
        .prop_map(RemovePage::new)
        .boxed()
}

#[test]
fn remove_page_obeys_the_command_laws() {
    prop_command(remove_page);
}

/// A page of `doc` (or a missing one now and then) and an index that is
/// sometimes past the end.
fn reorder_page(doc: &Document) -> BoxedStrategy<ReorderPage> {
    let mut pages: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    let len = pages.len();
    pages.push(PageId::new(u64::MAX));
    (prop::sample::select(pages), 0..=len)
        .prop_map(|(page, index)| ReorderPage::new(page, index))
        .boxed()
}

#[test]
fn reorder_page_obeys_the_command_laws() {
    prop_command(reorder_page);
}

/// A page of `doc`, or a missing one now and then.
fn duplicate_page(doc: &Document) -> BoxedStrategy<DuplicatePage> {
    let mut pages: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    pages.push(PageId::new(u64::MAX));
    prop::sample::select(pages)
        .prop_map(DuplicatePage::new)
        .boxed()
}

#[test]
fn duplicate_page_obeys_the_command_laws() {
    prop_command(duplicate_page);
}

/// A connected table of up to three rows of words, an invalid one (a bad
/// key), or none (spec 104).
fn set_data(_doc: &Document) -> BoxedStrategy<SetData> {
    let table = (
        prop::collection::vec("[a-zA-Z0-9 ]{0,6}", 0..4),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(values, valid, none)| {
            if none {
                return SetData::new(None);
            }
            let key = if valid { "nombre" } else { "1 mal" };
            let rows = values
                .into_iter()
                .enumerate()
                .map(|(k, v)| Arc::new(gafira_doc::DataRow::new(2 + k as u64, vec![v])))
                .collect();
            SetData::new(Some(Arc::new(gafira_doc::DataSet {
                columns: vec![gafira_doc::DataColumn::new(1, "Nombre", key)],
                rows,
                next_id: 10,
                ..gafira_doc::DataSet::default()
            })))
        });
    table.boxed()
}

/// None, a table or two with the same id, which is refused (spec 177).
fn set_tables(_doc: &Document) -> BoxedStrategy<SetTables> {
    (0..4_usize, "[a-z0-9]{0,6}")
        .prop_map(|(count, value)| {
            let table = Arc::new(gafira_doc::DataTable {
                id: 7,
                header: 1,
                fields: vec![gafira_doc::TableField {
                    name: "region".to_owned(),
                    ..gafira_doc::TableField::default()
                }],
                records: vec![gafira_doc::TableRecord {
                    row: 2,
                    cells: vec![value],
                }],
                ..gafira_doc::DataTable::default()
            });
            SetTables::new(vec![table; count.min(2)])
        })
        .boxed()
}

/// The sections of a page and a change of them, as one command.
#[derive(Clone, Debug)]
struct OnSections(gafira_edit::EditSections, gafira_edit::EditSections);

impl Command for OnSections {
    fn label(&self) -> gafira_doc::msg::CommandLabel {
        self.1.label()
    }

    fn apply(
        &mut self,
        doc: &mut gafira_doc::DocMut<'_>,
    ) -> Result<gafira_edit::Applied, gafira_edit::CommandError> {
        let first = self.0.apply(doc)?;
        match self.1.apply(doc) {
            Ok(gafira_edit::Applied::Unchanged) => Ok(first),
            Ok(changed) => Ok(changed),
            Err(error) => {
                self.0.revert(doc)?;
                Err(error)
            }
        }
    }

    fn revert(
        &mut self,
        doc: &mut gafira_doc::DocMut<'_>,
    ) -> Result<(), gafira_edit::CommandError> {
        self.1.revert(doc)?;
        self.0.revert(doc)
    }

    fn touches(&self) -> gafira_edit::DirtySet {
        self.1.touches()
    }
}

/// Any change of the sections of a page of the document, that has none or is
/// cut in two first, or of a missing page (spec 177).
fn edit_sections(doc: &Document) -> BoxedStrategy<OnSections> {
    use gafira_edit::{EditSections, SectionEdit};
    let page = doc.pages().first().map_or(PageId::new(9_999), |p| p.id);
    let flow = doc.pages().first().map(|p| {
        let name = |i: usize| format!("Section {i}");
        gafira_doc::flow::divided(p, &[40.0], &name, doc.dpi())
    });
    (0..6_usize, 0..3_usize, 0..3_usize, any::<bool>())
        .prop_map(move |(which, a, b, cut)| {
            let white = Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0));
            let new = gafira_doc::flow::Section::new(String::new(), 50.0);
            let edit = match which {
                0 => SectionEdit::Set(None),
                1 => SectionEdit::Insert(a, new),
                2 => SectionEdit::Duplicate(a),
                3 => SectionEdit::Move(a, b),
                4 => SectionEdit::Remove(a),
                _ => SectionEdit::Ground(a, (b > 0).then_some(white)),
            };
            let first = SectionEdit::Set(flow.clone().filter(|_| cut));
            OnSections(
                EditSections::new(page, first),
                EditSections::new(page, edit),
            )
        })
        .boxed()
}

#[test]
fn edit_sections_obeys_the_command_laws() {
    prop_command(edit_sections);
}

#[test]
fn set_tables_obeys_the_command_laws() {
    prop_command(set_tables);
}

#[test]
fn set_data_obeys_the_command_laws() {
    prop_command(set_data);
}

/// A page of the document, or a missing one, and up to three of its own
/// pages as the template, none now and then (spec 091).
fn apply_template(doc: &Document) -> BoxedStrategy<ApplyTemplate> {
    let mut targets: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    targets.push(PageId::new(u64::MAX));
    let pages: Vec<Page> = doc.pages().iter().map(|p| (**p).clone()).collect();
    let most = pages.len().min(3);
    (prop::sample::select(targets), 0..=most)
        .prop_map(move |(target, n)| ApplyTemplate::new(target, pages[..n].to_vec()))
        .boxed()
}

#[test]
fn apply_template_obeys_the_command_laws() {
    prop_command(apply_template);
}

/// Up to every page of the document at a new size, now and then with a page
/// the document lacks or none at all, so the refusals run too (spec 108).
fn resize_pages(doc: &Document) -> BoxedStrategy<ResizePages> {
    let pages: Vec<Page> = doc.pages().iter().map(|p| (**p).clone()).collect();
    let most = pages.len();
    (0..=most, page_size(), prop::bool::weighted(0.15))
        .prop_map(move |(n, size, stranger)| {
            let mut chosen: Vec<Page> = pages[..n]
                .iter()
                .cloned()
                .map(|mut page| {
                    page.size = size;
                    page
                })
                .collect();
            if stranger {
                chosen.push(Page::new(PageId::new(u64::MAX), String::new(), size));
            }
            ResizePages::new(chosen)
        })
        .boxed()
}

#[test]
fn resize_pages_obeys_the_command_laws() {
    prop_command(resize_pages);
}

/// A reference the document already has now and then, so the `Unchanged`
/// path runs too, and otherwise a new one; either storage (spec 011).
fn insert_asset(doc: &Document) -> BoxedStrategy<InsertAsset> {
    let mut known: Vec<AssetRef> = doc.assets().keys().copied().collect();
    known.push(AssetRef::new(ContentHash([7; 32])));
    let reference = prop_oneof![
        prop::sample::select(known),
        any::<[u8; 32]>().prop_map(|bytes| AssetRef::new(ContentHash(bytes))),
    ];
    let storage = prop_oneof![Just(AssetStorage::Embedded), Just(AssetStorage::Linked)];
    (reference, "[a-z]{0,8}", storage)
        .prop_map(|(reference, name, storage)| {
            InsertAsset::new(reference, AssetEntry { name, storage })
        })
        .boxed()
}

#[test]
fn insert_asset_obeys_the_command_laws() {
    prop_command(insert_asset);
}

/// A version of `doc` (spec 031): now and then the same content, so the
/// `Unchanged` path runs, otherwise a subset of its pages under a counter
/// at or above its own.
fn restore_version(doc: &Document) -> BoxedStrategy<RestoreVersion> {
    let same = RestoreVersion::new(doc);
    let pages = doc.pages().to_vec();
    let (next_id, dpi) = (doc.next_id(), doc.dpi());
    let subset = (prop::collection::vec(any::<bool>(), pages.len()), 0..3_u64).prop_map(
        move |(keep, extra)| {
            let kept = pages
                .iter()
                .zip(&keep)
                .filter(|(_, keep)| **keep)
                .map(|(page, _)| Arc::clone(page))
                .collect();
            let version = Document::from_parts(next_id + extra, dpi, kept)
                .expect("a subset of valid pages is a valid document");
            RestoreVersion::new(&version)
        },
    );
    prop_oneof![1 => Just(same), 4 => subset].boxed()
}

#[test]
fn restore_version_obeys_the_command_laws() {
    prop_command(restore_version);
}

/// One child of a generated transaction. Every step is valid on any
/// document the transaction can start from, whatever ran before it: a
/// failing child would roll back to equal but not pointer-equal pages, which
/// law 5 cannot accept (the rollback is covered by the `Transaction` unit tests).
#[derive(Clone, Debug)]
enum Step {
    Set(Box<SetProperty>),
    Insert(InsertPage),
}

fn step(first: Option<PageId>) -> BoxedStrategy<Step> {
    let size = |w: f64| PageSize {
        width: Length::new(w, Unit::Px),
        height: Length::new(50.0, Unit::Px),
    };
    let insert = ("[a-z]{0,6}", 100.0..=800.0_f64)
        .prop_map(move |(name, w)| Step::Insert(InsertPage::new(0, name, size(w))));
    let Some(page) = first else {
        return insert.boxed();
    };
    let rename = "[a-z]{0,6}".prop_map(move |n| {
        Step::Set(Box::new(SetProperty::page(
            page,
            Property::PageName(n),
            None,
        )))
    });
    let hide = any::<bool>().prop_map(move |h| {
        Step::Set(Box::new(SetProperty::page(
            page,
            Property::PageHidden(h),
            None,
        )))
    });
    prop_oneof![insert, rename, hide].boxed()
}

/// A `Transaction` that the harness can clone: it keeps the clonable steps
/// and rebuilds the transaction from them (a clone is always taken before the
/// first apply).
#[derive(Debug)]
struct Batch {
    steps: Vec<Step>,
    tx: Transaction,
}

impl Batch {
    fn new(steps: Vec<Step>) -> Self {
        let boxed = steps
            .iter()
            .map(|s| match s {
                Step::Set(c) => Box::new((**c).clone()) as Box<dyn Command>,
                Step::Insert(c) => Box::new(c.clone()),
            })
            .collect();
        let tx = Transaction::new(MessageKey("test.batch"), boxed);
        Self { steps, tx }
    }
}

impl Clone for Batch {
    fn clone(&self) -> Self {
        Self::new(self.steps.clone())
    }
}

impl Command for Batch {
    fn label(&self) -> CommandLabel {
        self.tx.label()
    }
    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        self.tx.apply(doc)
    }
    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        self.tx.revert(doc)
    }
    fn touches(&self) -> DirtySet {
        self.tx.touches()
    }
}

/// Up to three steps; the empty transaction is one of the cases.
fn batch(doc: &Document) -> BoxedStrategy<Batch> {
    let first = doc.pages().first().map(|p| p.id);
    prop::collection::vec(step(first), 0..=3)
        .prop_map(Batch::new)
        .boxed()
}

#[test]
fn transaction_obeys_the_command_laws() {
    prop_command(batch);
}

/// A theme with a colour for a few roles, or none (spec 136).
fn page_theme() -> impl Strategy<Value = Option<gafira_doc::PageTheme>> {
    prop_oneof![
        Just(None),
        (fill(), fill(), "[a-z]{0,6}").prop_map(|(first, second, id)| {
            let mut theme = gafira_doc::PageTheme {
                id,
                version: 1,
                ..Default::default()
            };
            if let Some(color) = first {
                theme.colors.insert(gafira_doc::ColorRole::Accent1, color);
            }
            if let Some(color) = second {
                theme.colors.insert(gafira_doc::ColorRole::Canvas, color);
            }
            Some(theme)
        }),
    ]
}

/// A theme for some pages of the document, now and then for one it lacks
/// or for none, so the refusals run too.
fn set_page_themes(doc: &Document) -> BoxedStrategy<SetPageThemes> {
    let ids: Vec<PageId> = doc.pages().iter().map(|p| p.id).collect();
    let most = ids.len();
    (0..=most, page_theme(), prop::bool::weighted(0.15))
        .prop_map(move |(n, theme, stranger)| {
            let mut themes: Vec<_> = ids[..n].iter().map(|id| (*id, theme.clone())).collect();
            if stranger {
                themes.push((PageId::new(u64::MAX), theme));
            }
            SetPageThemes::new(themes)
        })
        .boxed()
}

#[test]
fn set_page_themes_obeys_the_command_laws() {
    prop_command(set_page_themes);
}

/// Links for some elements of the first page and for its background, now
/// and then for an element it lacks.
fn assign_roles(doc: &Document) -> BoxedStrategy<AssignRoles> {
    // A design without pages gets a page it lacks: the refusal runs.
    let first = doc.pages().first();
    let page = first.map_or(PageId::new(u64::MAX), |page| page.id);
    let ids: Vec<NodeId> = first
        .map(|page| page.nodes.keys().copied().collect())
        .unwrap_or_default();
    let most = ids.len();
    (
        0..=most,
        fill(),
        prop::option::of(fill()),
        prop::bool::weighted(0.15),
    )
        .prop_map(move |(n, at, ground, stranger)| {
            let links = gafira_doc::ThemeLinks {
                colors: at
                    .map(|at| gafira_doc::ColorLink {
                        slot: gafira_doc::PaintSlot::Fill,
                        role: gafira_doc::ColorRole::Accent1,
                        at,
                    })
                    .into_iter()
                    .collect(),
                font: None,
            };
            let mut nodes: Vec<_> = ids[..n].iter().map(|id| (*id, links.clone())).collect();
            if stranger {
                nodes.push((NodeId::new(u64::MAX - 1), links));
            }
            AssignRoles::new(page, nodes, ground)
        })
        .boxed()
}

#[test]
fn assign_roles_obeys_the_command_laws() {
    prop_command(assign_roles);
}

/// A [`Relinked`] the harness can clone: it keeps the resize it wraps.
#[derive(Debug)]
struct Kept {
    resize: ResizePages,
    relinked: Relinked,
}

impl Kept {
    fn new(resize: ResizePages) -> Self {
        let relinked = Relinked::new(Box::new(resize.clone()));
        Self { resize, relinked }
    }
}

impl Clone for Kept {
    fn clone(&self) -> Self {
        Self::new(self.resize.clone())
    }
}

impl Command for Kept {
    fn label(&self) -> CommandLabel {
        self.relinked.label()
    }
    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        self.relinked.apply(doc)
    }
    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        self.relinked.revert(doc)
    }
    fn touches(&self) -> DirtySet {
        self.relinked.touches()
    }
}

/// Any resize, kept with the links it brings up to date (spec 136).
fn relinked(doc: &Document) -> BoxedStrategy<Kept> {
    resize_pages(doc).prop_map(Kept::new).boxed()
}

#[test]
fn relinked_obeys_the_command_laws() {
    prop_command(relinked);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// `Flowed` wraps every command the history runs: whatever the edit does
    /// to the sections goes and comes back with it, with its snapshots kept
    /// and without them.
    #[test]
    fn flowed_undoes_and_redoes_the_edit_and_its_sections_as_one(
        (doc, cut, edits) in gafira_testkit::document().prop_flat_map(|doc| {
            let edits = proptest::collection::vec(
                (any::<prop::sample::Index>(), -200.0..900.0_f64, 1.0..600.0_f64, any::<bool>()),
                1..4,
            );
            (Just(doc), 20.0..300.0_f64, edits)
        }),
        budget in prop_oneof![Just(0_usize), Just(usize::MAX)],
    ) {
        use gafira_edit::{EditSections, History, SectionEdit};
        let mut history = History::with_budget(doc, budget).expect("a valid document");
        let Some(page) = history.document().pages().first().cloned() else {
            return Ok(());
        };
        let name = |i: usize| format!("Section {i}");
        let flow = gafira_doc::flow::divided(&page, &[cut], &name, history.document().dpi());
        let set = EditSections::new(page.id, SectionEdit::Set(Some(flow)));
        let mut seen = vec![history.document().to_json().expect("json")];
        let mut commands: Vec<Box<dyn Command>> = vec![Box::new(set)];
        let nodes: Vec<NodeId> = page.roots.clone();
        for (which, y, h, remove) in edits {
            if nodes.is_empty() {
                break;
            }
            let node = nodes[which.index(nodes.len())];
            commands.push(if remove {
                Box::new(RemoveNodes::new(page.id, vec![node]))
            } else {
                let to = Placement::new(10.0, y, 50.0, h);
                Box::new(SetProperty::new(
 page.id, vec![node], Property::Placement(to), None))
            });
        }
        for (i, command) in commands.into_iter().enumerate() {
            // Far apart, so no two merge; one that is refused changes nothing.
            let before = history.document().to_json().expect("json");
            let at = std::time::Duration::from_secs(i as u64 * 10);
            let done = history.execute(command, at);
            let now = history.document().to_json().expect("json");
            if matches!(done, Ok(Applied::Changed)) {
                seen.push(now);
            } else {
                prop_assert_eq!(before, now);
            }
        }
        for was in seen.iter().rev().skip(1) {
            prop_assert!(history.undo().expect("undoes").is_some());
            prop_assert_eq!(&history.document().to_json().expect("json"), was);
        }
        for then in seen.iter().skip(1) {
            prop_assert!(history.redo().expect("redoes").is_some());
            prop_assert_eq!(&history.document().to_json().expect("json"), then);
        }
    }
}
