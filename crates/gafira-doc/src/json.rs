//! Wire entry points: bytes to document and back.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::timeline::{AssetTable, Sequence};
use crate::{Document, Dpi, Page, ProjectId, ValidationError};

/// Why a document could not be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    /// Syntax, shape or encoding error.
    Json(serde_json::Error),
    /// Well-formed JSON that breaks a document rule.
    Invalid(ValidationError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Json(e) => write!(f, "invalid document JSON: {e}"),
            LoadError::Invalid(e) => write!(f, "invalid document: {e}"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Json(e) => Some(e),
            LoadError::Invalid(e) => Some(e),
        }
    }
}

/// The unchecked wire shape of a [`Document`].
///
/// `sequences` and `assets` are the fields the timeline joined schema 1 with:
/// they are read with a default, so a document written before them loads with
/// an empty timeline and an empty table (ADR 0006 rule 1), and they are always
/// written back (rule 3).
#[derive(Deserialize)]
pub(crate) struct DocumentWire {
    schema_version: u32,
    next_id: u64,
    #[serde(default)]
    project_id: ProjectId,
    #[serde(default)]
    dpi: Dpi,
    pages: Vec<Arc<Page>>,
    #[serde(default)]
    sequences: Vec<Arc<Sequence>>,
    #[serde(default)]
    assets: AssetTable,
    /// Spec 104: additive, written only when there is a table.
    #[serde(default)]
    connected_data: Option<Arc<crate::DataSet>>,
    /// Spec 177: additive, written only when there are tables.
    #[serde(default)]
    project_tables: Vec<Arc<crate::DataTable>>,
    /// Spec 167: additive, written only when the document has its own.
    #[serde(default)]
    language: Option<String>,
}

impl TryFrom<DocumentWire> for Document {
    type Error = ValidationError;

    fn try_from(w: DocumentWire) -> Result<Self, Self::Error> {
        let doc = Document {
            schema_version: w.schema_version,
            next_id: w.next_id,
            project_id: w.project_id,
            dpi: w.dpi,
            pages: w.pages,
            sequences: w.sequences,
            assets: w.assets,
            data: w.connected_data,
            tables: w.project_tables,
            language: w.language,
        };
        doc.validate()?;
        Ok(doc)
    }
}

impl Document {
    /// Reads a document from UTF-8 JSON bytes.
    pub fn from_json(bytes: &[u8]) -> Result<Document, LoadError> {
        let wire: DocumentWire = serde_json::from_slice(bytes).map_err(LoadError::Json)?;
        Document::try_from(wire).map_err(LoadError::Invalid)
    }

    /// Writes the compact canonical JSON form (no trailing newline).
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

impl Serialize for Document {
    // Every field is written, the empty timeline and the empty table included
    // (ADR 0006 rule 3), in one order: the header, the pages, the sequences
    // and the asset table their clips name (02 §7.1 lists them in this order).
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let fields = 7
            + usize::from(self.data.is_some())
            + usize::from(!self.tables.is_empty())
            + usize::from(self.language.is_some());
        let mut out = serializer.serialize_struct("Document", fields)?;
        out.serialize_field("schema_version", &self.schema_version)?;
        out.serialize_field("next_id", &self.next_id)?;
        out.serialize_field("project_id", &self.project_id)?;
        out.serialize_field("dpi", &self.dpi)?;
        out.serialize_field("pages", &self.pages)?;
        out.serialize_field("sequences", &self.sequences)?;
        out.serialize_field("assets", &self.assets)?;
        // Spec 104: only a document with connected data carries the block,
        // so every other document keeps its bytes.
        if let Some(data) = &self.data {
            out.serialize_field("connected_data", data)?;
        }
        if !self.tables.is_empty() {
            out.serialize_field("project_tables", &self.tables)?;
        }
        if let Some(language) = &self.language {
            out.serialize_field("language", language)?;
        }
        out.end()
    }
}

impl<'de> Deserialize<'de> for Document {
    // The validate-while-loading rule of ARQ-13 keeps its shape: the wire read
    // validates the same way the derive's `try_from` did, now over the
    // timeline too. The derive left the struct, so this manual pair keeps the
    // wire bytes identical to the field order of `Serialize`.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = DocumentWire::deserialize(deserializer)?;
        Document::try_from(wire).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_color::{Color, Rgba};
    use gafira_geom::{Length, Unit};

    use crate::document::test_document;
    use crate::{
        Document, Dpi, ElementBase, ExtensionNode, GridStyle, GroupNode, Guide, GuideAxis,
        GuideSet, LoadError, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement,
        ShapeGeometry, ShapeNode, ValidationError,
    };

    fn px(w: f64, h: f64) -> PageSize {
        PageSize {
            width: Length::new(w, Unit::Px),
            height: Length::new(h, Unit::Px),
        }
    }

    fn node(id: u64, kind: NodeKind) -> Arc<Node> {
        let base = ElementBase::new(NodeId::new(id), Placement::new(0.0, 0.0, 1.0, 1.0));
        Arc::new(Node::new(base, kind))
    }

    fn doc_with(nodes: Vec<Arc<Node>>) -> Document {
        let mut p = Page::new(PageId::new(1), "P".to_string(), px(100.0, 200.0));
        for n in nodes {
            p.roots.push(n.base.id);
            p.nodes.insert(n.base.id, n);
        }
        p.roots.sort();
        test_document(20, Dpi::default(), vec![Arc::new(p)])
    }

    fn group(id: u64) -> Arc<Node> {
        node(id, NodeKind::Group(GroupNode::default()))
    }

    // Spec 012, S12-02: the identity is always written, in the header, and a
    // document written before the field loads with the nil id (ADR 0006).
    #[test]
    fn s12_02_project_id_is_written_in_the_header_and_defaults_to_nil() {
        let id = crate::ProjectId::from_u128(0x0123_abcd_4567_89ef_0a1b_2c3d_4e5f_6789);
        let d = test_document(3, Dpi::new(96), Vec::new()).with_project_id(id);
        let json = d.to_json().unwrap();
        assert!(json.starts_with(concat!(
            r#"{"schema_version":1,"next_id":3,"#,
            r#""project_id":"0123abcd-4567-89ef-0a1b-2c3d4e5f6789","dpi":96,"#
        )));
        let back = Document::from_json(json.as_bytes()).unwrap();
        assert_eq!(back.project_id(), id);
        assert_eq!(back, d);

        let old = Document::from_json(br#"{"schema_version":1,"next_id":3,"pages":[]}"#).unwrap();
        assert!(old.project_id().is_nil());
        let bad = br#"{"schema_version":1,"next_id":3,"project_id":"x","pages":[]}"#;
        assert!(matches!(Document::from_json(bad), Err(LoadError::Json(_))));
    }

    #[test]
    fn minimal_document_has_exact_bytes() {
        let p = Page::new(PageId::new(1), "P".to_string(), px(100.0, 200.0));
        let d = test_document(3, Dpi::new(96), vec![Arc::new(p)]);
        assert_eq!(
            d.to_json().unwrap(),
            concat!(
                r#"{"schema_version":1,"next_id":3,"#,
                r#""project_id":"00000000-0000-0000-0000-000000000000","#,
                r#""dpi":96,"pages":[{"id":1,"name":"P","#,
                r#""size":{"width":{"value":100.0,"unit":"px"},"height":{"value":200.0,"unit":"px"}},"#,
                r#""bleed":{"value":0.0,"unit":"mm"},"margins":{"top":{"value":0.0,"unit":"px"},"#,
                r#""right":{"value":0.0,"unit":"px"},"bottom":{"value":0.0,"unit":"px"},"#,
                r#""left":{"value":0.0,"unit":"px"},"linked":true},"guides":[],"#,
                r#""grid":{"visible":false,"step":{"value":10.0,"unit":"px"},"subdivisions":1,"#,
                r#""style":"lines","snap":true},"#,
                r#""locked":false,"hidden":false,"roots":[],"nodes":[]}],"sequences":[],"assets":{}}"#
            )
        );
    }

    #[test]
    fn round_trip_is_idempotent_and_independent_of_build_order() {
        let a = doc_with(vec![group(10), group(2), group(7)]);
        let b = doc_with(vec![group(7), group(10), group(2)]);
        let bytes = a.to_json().unwrap();
        assert_eq!(bytes, b.to_json().unwrap());
        let back = Document::from_json(bytes.as_bytes()).unwrap();
        assert_eq!(back, a);
        assert_eq!(back.to_json().unwrap(), bytes);
        let order = |d: &Document| {
            d.pages()[0]
                .nodes
                .keys()
                .map(|k| k.get())
                .collect::<Vec<_>>()
        };
        assert_eq!(order(&a), order(&b));
        assert_eq!(order(&a), [2, 7, 10]);
    }

    #[test]
    fn numbers_keep_their_bits_through_a_document() {
        let mut n = Node::new(
            ElementBase::new(NodeId::new(2), Placement::new(-0.0, 0.0, f64::MAX, 1.0)),
            NodeKind::Group(GroupNode::default()),
        );
        n.base.opacity = 1e-45;
        n.base.placement.rotation_deg = 5e-324;
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.fill = Some(Color::Srgb(Rgba::new(f32::MAX, 1e-45, -0.0, 1.0)));
        let s = node(3, NodeKind::Shape(shape));
        let d = doc_with(vec![Arc::new(n), s]);
        let back = Document::from_json(d.to_json().unwrap().as_bytes()).unwrap();
        let (a, b) = (&d.pages()[0], &back.pages()[0]);
        let (a, b) = (
            &a.nodes[&NodeId::new(2)].base,
            &b.nodes[&NodeId::new(2)].base,
        );
        assert_eq!(a.opacity.to_bits(), b.opacity.to_bits());
        assert!(b.placement.x.is_sign_negative());
        assert_eq!(a.placement.w.to_bits(), b.placement.w.to_bits());
        assert_eq!(
            a.placement.rotation_deg.to_bits(),
            b.placement.rotation_deg.to_bits()
        );
        let fill = |d: &Document| match &d.pages()[0].nodes[&NodeId::new(3)].kind {
            NodeKind::Shape(ShapeNode {
                fill: Some(Color::Srgb(c)),
                ..
            }) => [c.r, c.g, c.b, c.a].map(f32::to_bits),
            _ => panic!("not an sRGB shape"),
        };
        assert_eq!(fill(&back), fill(&d));
        assert!(f32::from_bits(fill(&back)[2]).is_sign_negative());
        assert_eq!(back, d);
    }

    #[test]
    fn non_finite_numbers_serialize_as_null_and_do_not_load() {
        let with = |f: &dyn Fn(&mut Node)| {
            let mut n = Arc::try_unwrap(group(2)).unwrap();
            f(&mut n);
            doc_with(vec![Arc::new(n)])
        };
        let mut docs = vec![
            (with(&|n| n.base.opacity = f32::NAN), r#""opacity":null"#),
            (with(&|n| n.base.placement.x = f64::INFINITY), r#""x":null"#),
            (
                with(&|n| n.base.placement.rotation_deg = f64::NEG_INFINITY),
                r#""rotation_deg":null"#,
            ),
            (
                with(&|n| {
                    let mut s = ShapeNode::new(ShapeGeometry::Rect);
                    s.fill = Some(Color::Srgb(Rgba::new(f32::NAN, 0.0, 0.0, 1.0)));
                    n.kind = NodeKind::Shape(s);
                }),
                r#""space":"srgb","r":null,"g":0.0"#,
            ),
        ];
        let mut page = Page::new(PageId::new(1), String::new(), px(f64::NAN, 1.0));
        page.roots.clear();
        docs.push((
            test_document(2, Dpi::default(), vec![Arc::new(page)]),
            r#""width":{"value":null,"unit":"px"}"#,
        ));
        for (d, field) in docs {
            let json = d.to_json().unwrap();
            assert!(json.contains(field), "{field} not in {json}");
            assert!(matches!(
                Document::from_json(json.as_bytes()),
                Err(LoadError::Json(_))
            ));
        }
    }

    #[test]
    fn extension_fields_survive_and_stay_separate_from_the_document_version() {
        let ext = ExtensionNode {
            type_id: "com.example.sticker".to_string(),
            schema_version: 2,
            payload: serde_json::json!({"b": [1, 2.5, null], "a": "é"}),
        };
        let d = doc_with(vec![node(2, NodeKind::Extension(ext))]);
        let json = d.to_json().unwrap();
        assert!(json.contains(r#""schema_version":2,"payload":{"a":"é","b":[1,2.5,null]}"#));
        let back = Document::from_json(json.as_bytes()).unwrap();
        assert_eq!(back, d);
        assert_eq!(back.schema_version(), 1);
    }

    #[test]
    fn unreadable_bytes_are_json_errors_with_a_source() {
        let good = doc_with(vec![group(2)]).to_json().unwrap();
        let mut cases: Vec<Vec<u8>> = vec![Vec::new(), format!("{good}x").into_bytes()];
        cases.push(vec![0xff, 0xfe, b'{']);
        cases.push([&[0xef, 0xbb, 0xbf][..], good.as_bytes()].concat());
        cases.push(good.replace(r#""P""#, r#""\ud800""#).into_bytes());
        cases.extend((0..good.len()).map(|n| good.as_bytes()[..n].to_vec()));
        for c in cases {
            let err = Document::from_json(&c).unwrap_err();
            assert!(matches!(err, LoadError::Json(_)));
            assert!(std::error::Error::source(&err).is_some());
            assert!(err.to_string().starts_with("invalid document JSON"));
        }
        assert!(Document::from_json(good.as_bytes()).is_ok());
    }

    #[test]
    fn defaults_are_applied_and_rewritten_explicitly() {
        let json = r#"{"schema_version":1,"next_id":9,"pages":[{"id":1,"size":{"width":{"value":1,"unit":"px"},"height":{"value":1,"unit":"px"}},"roots":[2],"nodes":[{"base":{"id":2,"placement":{"x":0,"y":0,"w":1,"h":1}},"kind":{"type":"group"}}]}]}"#;
        let d = Document::from_json(json.as_bytes()).unwrap();
        assert_eq!(d.dpi(), Dpi::default());
        let out = d.to_json().unwrap();
        assert!(
            out.contains(r#""dpi":96"#)
                && out.contains(r#""opacity":1.0,"blend":"normal","visible":true"#)
        );
        assert!(out.contains(r#""name":null"#) && out.contains(r#""children":[]"#));
        assert_eq!(Document::from_json(out.as_bytes()).unwrap(), d);
    }

    #[test]
    fn full_golden_equals_the_built_document() {
        let mut group = Node::new(
            ElementBase::new(NodeId::new(2), Placement::new(1.0, 2.0, 30.0, 40.0)),
            NodeKind::Group(GroupNode::default()),
        );
        group.children.push(NodeId::new(5));
        group.base.name = Some("Group".to_string());
        let mut ellipse = ShapeNode::new(ShapeGeometry::Ellipse);
        ellipse.fill = Some(Color::Srgb(Rgba::new(1.0, 0.5, 0.25, 1.0)));
        let mut shaded = Node::new(
            ElementBase::new(NodeId::new(3), Placement::new(-0.0, 0.0, 5.5, 6.5)),
            NodeKind::Shape(ellipse),
        );
        shaded.base.opacity = 0.5;
        shaded.base.visible = false;
        shaded.base.placement.rotation_deg = 45.0;
        let ext = ExtensionNode {
            type_id: "com.example.sticker".to_string(),
            schema_version: 2,
            payload: serde_json::json!({"b": [1, 2.5, null], "a": "é"}),
        };
        let mut page = Page::new(PageId::new(1), "Cover".to_string(), px(100.0, 200.0));
        page.bleed = Length::new(3.0, Unit::Mm);
        page.margins.linked = false;
        page.margins.left = Length::new(12.5, Unit::Mm);
        page.guides = GuideSet(vec![
            Guide {
                axis: GuideAxis::Vertical,
                position: Length::new(50.0, Unit::Px),
                locked: false,
            },
            Guide {
                axis: GuideAxis::Horizontal,
                position: Length::new(-2.5, Unit::Cm),
                locked: true,
            },
        ]);
        page.grid.visible = true;
        page.grid.style = GridStyle::Dots;
        page.grid.subdivisions = 4;
        let nodes = [
            Arc::new(group),
            Arc::new(shaded),
            node(4, NodeKind::Extension(ext)),
            node(5, NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect))),
        ];
        page.roots = vec![NodeId::new(2), NodeId::new(3), NodeId::new(4)];
        for n in nodes {
            page.nodes.insert(n.base.id, n);
        }
        let a4 = PageSize {
            width: Length::new(21.0, Unit::Cm),
            height: Length::new(29.7, Unit::Cm),
        };
        let mut second = Page::new(PageId::new(10), String::new(), a4);
        second.hidden = true;
        // The duration is written when the page has one, in its canonical
        // position: after the grid and before `locked` (ADR 0006 rule 3).
        // The type is not named here: the domain names the time types only in
        // the data of the timeline (ARQ-136).
        second.duration = Some(
            serde_json::from_value(serde_json::Value::from(3_528_000_000_i64))
                .expect("the duration fits"),
        );
        let d = test_document(20, Dpi::new(300), vec![Arc::new(page), Arc::new(second)]);
        let golden = include_str!("../tests/golden/full.json");
        assert_eq!(d.to_json().unwrap(), golden);
        assert_eq!(Document::from_json(golden.as_bytes()).unwrap(), d);
    }

    #[test]
    fn dpi_survives_the_wire_conversion() {
        let d = test_document(3, Dpi::new(300), Vec::new());
        let json = d.to_json().unwrap();
        assert!(json.contains(r#""dpi":300"#), "{json}");
        let back = Document::from_json(json.as_bytes()).unwrap();
        assert_eq!(back.dpi().get(), 300);
        assert_eq!(back, d);
    }

    #[test]
    fn load_errors_name_their_cause_and_expose_the_inner_error() {
        let json = r#"{"schema_version":2,"next_id":3,"dpi":96,"pages":[]}"#;
        let err = Document::from_json(json.as_bytes()).unwrap_err();
        assert!(matches!(
            err,
            LoadError::Invalid(ValidationError::UnsupportedSchemaVersion { found: 2 })
        ));
        assert!(!err.to_string().is_empty());
        let inner = std::error::Error::source(&err).unwrap();
        assert_eq!(
            inner.downcast_ref::<ValidationError>(),
            Some(&ValidationError::UnsupportedSchemaVersion { found: 2 })
        );
        let truncated = Document::from_json(&json.as_bytes()[..10]).unwrap_err();
        assert!(matches!(truncated, LoadError::Json(_)));
    }
}
