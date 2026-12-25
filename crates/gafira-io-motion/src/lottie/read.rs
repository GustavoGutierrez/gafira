//! A Lottie file read into what is drawn, checked on the way.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use kurbo::Affine;
use serde_json::Value;

use super::Animation;
use super::prop::Prop;
use crate::{Blocker, MAX_PIXELS, MotionError, corrupt};

/// How deep compositions and groups go one inside another.
const DEEPEST: usize = 24;
/// The most layers and shapes of a file.
const MOST: usize = 50_000;

/// Where, how large and how turned something is.
#[derive(Clone, Debug)]
pub(crate) struct Place {
    anchor: Prop,
    position: Prop,
    /// Its height, when across and down go apart.
    down: Option<Prop>,
    scale: Prop,
    turn: Prop,
    skew: Prop,
    skew_axis: Prop,
    pub(crate) opacity: Prop,
    /// It turns to where it goes.
    follows: bool,
}

impl Place {
    fn read(value: Option<&Value>) -> Result<Self, MotionError> {
        let none = Value::Null;
        let ks = value.unwrap_or(&none);
        let p = ks.get("p").unwrap_or(&none);
        let apart = p.get("s").and_then(Value::as_bool) == Some(true);
        let (position, down) = if apart {
            let x = Prop::field(p, "x", &[0.0])?;
            (x, Some(Prop::field(p, "y", &[0.0])?))
        } else {
            (Prop::field(ks, "p", &[0.0, 0.0])?, None)
        };
        let turn = if ks.get("rz").is_some() { "rz" } else { "r" };
        for tilt in ["rx", "ry", "or"] {
            if ks.get(tilt).is_some() && !Prop::field(ks, tilt, &[0.0])?.is_always(0.0) {
                return Err(MotionError::Unsupported(Blocker::ThreeD));
            }
        }
        Ok(Self {
            anchor: Prop::field(ks, "a", &[0.0, 0.0])?,
            position,
            down,
            scale: Prop::field(ks, "s", &[100.0, 100.0])?,
            turn: Prop::field(ks, turn, &[0.0])?,
            skew: Prop::field(ks, "sk", &[0.0])?,
            skew_axis: Prop::field(ks, "sa", &[0.0])?,
            opacity: Prop::field(ks, "o", &[100.0])?,
            follows: false,
        })
    }

    fn position(&self, f: f64) -> (f64, f64) {
        match &self.down {
            Some(down) => (self.position.one(f), down.one(f)),
            None => self.position.two(f),
        }
    }

    pub(crate) fn at(&self, f: f64) -> Affine {
        let (px, py) = self.position(f);
        let (ax, ay) = self.anchor.two(f);
        let (sx, sy) = self.scale.two(f);
        let mut turn = self.turn.one(f);
        if self.follows {
            let (a, b) = (self.position(f - 0.01), self.position(f + 0.01));
            if a != b {
                turn += (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
            }
        }
        let skew = self.skew.one(f);
        let mut out = Affine::translate((px, py)) * Affine::rotate(turn.to_radians());
        if skew != 0.0 {
            let axis = Affine::rotate(self.skew_axis.one(f).to_radians());
            let lean = Affine::new([1.0, 0.0, (-skew).to_radians().tan(), 1.0, 0.0, 0.0]);
            out *= axis.inverse() * lean * axis;
        }
        out * Affine::scale_non_uniform(sx / 100.0, sy / 100.0) * Affine::translate((-ax, -ay))
    }

    /// The change a repeater makes `times` over: moved, and turned and sized
    /// about its anchor, that many times.
    pub(crate) fn repeated(&self, f: f64, times: f64) -> Affine {
        let (px, py) = self.position(f);
        let anchor = self.anchor.two(f);
        let (sx, sy) = self.scale.two(f);
        let sized = |v: f64| (v / 100.0).abs().powf(times);
        Affine::translate((px * times, py * times))
            * Affine::translate(anchor)
            * Affine::rotate((self.turn.one(f) * times).to_radians())
            * Affine::scale_non_uniform(sized(sx), sized(sy))
            * Affine::translate((-anchor.0, -anchor.1))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MaskMode {
    Add,
    Subtract,
    Intersect,
    Lighten,
    Darken,
}

#[derive(Clone, Debug)]
pub(crate) struct Mask {
    pub(crate) mode: MaskMode,
    pub(crate) path: Prop,
    pub(crate) opacity: Prop,
    pub(crate) inverted: bool,
}

/// How a layer is cut by the one over it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Matte {
    pub(crate) layer: usize,
    pub(crate) luma: bool,
    pub(crate) inverted: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum What {
    Nothing,
    Solid {
        size: (f64, f64),
        color: [f64; 3],
    },
    Shapes(Vec<Item>),
    Picture(usize),
    Comp {
        comp: usize,
        size: (f64, f64),
        /// The second of the composition that shows, when it is told.
        time: Option<Prop>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Layer {
    pub(crate) first: f64,
    pub(crate) last: f64,
    pub(crate) start: f64,
    pub(crate) stretch: f64,
    pub(crate) place: Place,
    pub(crate) parent: Option<usize>,
    pub(crate) masks: Vec<Mask>,
    pub(crate) matte: Option<Matte>,
    /// It only cuts another one, or is hidden.
    pub(crate) unseen: bool,
    pub(crate) blend: tiny_skia::BlendMode,
    pub(crate) what: What,
}

#[derive(Clone, Debug)]
pub(crate) struct Comp {
    pub(crate) layers: Vec<Layer>,
}

pub(crate) struct Embedded {
    pub(crate) size: (f64, f64),
    pub(crate) pixels: tiny_skia::Pixmap,
}

#[derive(Clone, Debug)]
pub(crate) enum Paint {
    Color(Prop),
    Gradient {
        radial: bool,
        from: Prop,
        to: Prop,
        /// How far the bright point of a radial one is, and which way.
        bright: Prop,
        bright_way: Prop,
        colors: usize,
        stops: Prop,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Pen {
    pub(crate) width: Prop,
    pub(crate) cap: tiny_skia::LineCap,
    pub(crate) join: tiny_skia::LineJoin,
    pub(crate) miter: f64,
    pub(crate) dashes: Vec<Prop>,
    pub(crate) dash_from: Option<Prop>,
}

#[derive(Clone, Debug)]
pub(crate) struct Style {
    pub(crate) paint: Paint,
    pub(crate) opacity: Prop,
    pub(crate) even_odd: bool,
    pub(crate) pen: Option<Pen>,
}

#[derive(Clone, Debug)]
pub(crate) enum Figure {
    Path(Prop),
    Ellipse {
        at: Prop,
        size: Prop,
    },
    Rect {
        at: Prop,
        size: Prop,
        round: Prop,
    },
    Star {
        at: Prop,
        points: Prop,
        turn: Prop,
        outer: Prop,
        outer_round: Prop,
        /// The inner points of a star; a polygon has none.
        inner: Option<(Prop, Prop)>,
    },
}

#[derive(Clone, Debug)]
pub(crate) enum Item {
    Group {
        items: Vec<Item>,
        place: Place,
    },
    Figure {
        figure: Figure,
        backwards: bool,
    },
    Style(Style),
    Trim {
        from: Prop,
        to: Prop,
        offset: Prop,
        one_by_one: bool,
    },
    Repeat {
        copies: Prop,
        offset: Prop,
        below: bool,
        place: Place,
        first_opacity: Prop,
        last_opacity: Prop,
    },
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
}

/// Whether a flag written as a number or a word is on.
fn on(value: &Value, key: &str) -> bool {
    match value.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|n| n != 0.0),
        _ => false,
    }
}

struct Reader<'a> {
    /// The compositions of the file by their name, not read yet.
    raw: BTreeMap<&'a str, &'a Value>,
    comps: Vec<Comp>,
    known: BTreeMap<String, usize>,
    pictures: BTreeMap<String, usize>,
    /// Those being read: one inside itself never ends.
    open: BTreeSet<String>,
    left: usize,
}

pub(crate) fn animation(
    bytes: &[u8],
    beside: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Animation, MotionError> {
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let root: Value = serde_json::from_slice(text).map_err(corrupt)?;
    // Any other JSON is not taken for one (spec 173 §4).
    let layers = root
        .get("layers")
        .and_then(Value::as_array)
        .ok_or(MotionError::Unknown)?;
    let want = |key: &str| number(&root, key).ok_or(MotionError::Unknown);
    let (width, height, rate) = (want("w")?, want("h")?, want("fr")?);
    let (first, last) = (want("ip")?, want("op")?);
    if !(width >= 1.0 && height >= 1.0 && rate > 0.0 && last > first) {
        return Err(corrupt("the Lottie has no size or no length"));
    }
    if width * height > MAX_PIXELS as f64 || (last - first) / rate > 86_400.0 {
        return Err(MotionError::TooLarge);
    }
    let mut reader = Reader {
        raw: BTreeMap::new(),
        comps: Vec::new(),
        known: BTreeMap::new(),
        pictures: BTreeMap::new(),
        open: BTreeSet::new(),
        left: MOST,
    };
    let mut pictures = Vec::new();
    for asset in root
        .get("assets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(id) = asset.get("id").and_then(Value::as_str) else {
            continue;
        };
        if asset.get("layers").is_some() {
            reader.raw.insert(id, asset);
        } else if asset.get("p").is_some() && asset.get("w").is_some() {
            reader.pictures.insert(id.to_owned(), pictures.len());
            pictures.push(picture(asset, beside)?);
        }
    }
    let layers = reader.layers(layers, 0)?;
    Ok(Animation {
        width,
        height,
        rate,
        first,
        last,
        layers,
        comps: reader.comps,
        pictures,
    })
}

/// A picture inside the file or beside it in its package; one kept anywhere
/// else is not looked for.
fn picture(
    asset: &Value,
    beside: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Embedded, MotionError> {
    let external = MotionError::Unsupported(Blocker::External);
    let name = asset.get("p").and_then(Value::as_str).unwrap_or_default();
    let bytes = if let Some(data) = name.strip_prefix("data:") {
        let (kind, data) = data.split_once(',').ok_or_else(|| external.clone())?;
        if !kind.ends_with(";base64") {
            return Err(external);
        }
        base64::engine::general_purpose::STANDARD
            .decode(data.trim())
            .map_err(corrupt)?
    } else {
        beside(name).ok_or(external)?
    };
    let mut reader = image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(corrupt)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(MAX_PIXELS * 8);
    reader.limits(limits);
    let decoded = reader.decode().map_err(corrupt)?.into_rgba8();
    let mut pixels = tiny_skia::Pixmap::new(decoded.width(), decoded.height())
        .ok_or_else(|| corrupt("a picture of the Lottie has no size"))?;
    for (to, from) in pixels.pixels_mut().iter_mut().zip(decoded.pixels()) {
        let [r, g, b, a] = from.0;
        *to = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
    }
    let side = |key: &str, own: u32| {
        number(asset, key)
            .filter(|v| *v > 0.0)
            .unwrap_or(f64::from(own))
    };
    Ok(Embedded {
        size: (side("w", decoded.width()), side("h", decoded.height())),
        pixels,
    })
}

fn color_of(text: &str) -> Option<[f64; 3]> {
    let hex = text.strip_prefix('#')?;
    let at = |i: usize| {
        let part = hex.get(i * 2..i * 2 + 2)?;
        Some(f64::from(u8::from_str_radix(part, 16).ok()?) / 255.0)
    };
    Some([at(0)?, at(1)?, at(2)?])
}

fn blend(value: &Value) -> Result<tiny_skia::BlendMode, MotionError> {
    use tiny_skia::BlendMode as B;
    let modes = [
        B::SourceOver,
        B::Multiply,
        B::Screen,
        B::Overlay,
        B::Darken,
        B::Lighten,
        B::ColorDodge,
        B::ColorBurn,
        B::HardLight,
        B::SoftLight,
        B::Difference,
        B::Exclusion,
        B::Hue,
        B::Saturation,
        B::Color,
        B::Luminosity,
        B::Plus,
    ];
    let mode = number(value, "bm").unwrap_or(0.0);
    // A small whole number or nothing known.
    modes
        .get(mode.max(0.0) as usize)
        .copied()
        .ok_or(MotionError::Unsupported(Blocker::Effects))
}

impl Reader<'_> {
    fn count(&mut self) -> Result<(), MotionError> {
        self.left = self.left.checked_sub(1).ok_or(MotionError::TooLarge)?;
        Ok(())
    }

    fn layers(&mut self, all: &[Value], depth: usize) -> Result<Vec<Layer>, MotionError> {
        if depth > DEEPEST {
            return Err(MotionError::TooLarge);
        }
        let index: BTreeMap<i64, usize> = all
            .iter()
            .enumerate()
            .filter_map(|(i, layer)| Some((number(layer, "ind")? as i64, i)))
            .collect();
        let mut out = Vec::with_capacity(all.len());
        for (i, layer) in all.iter().enumerate() {
            self.count()?;
            let read = self.layer(layer, i, &index, depth)?;
            out.push(read);
        }
        // A parent of itself never ends.
        for start in 0..out.len() {
            let mut at = out[start].parent;
            for _ in 0..=out.len() {
                let Some(parent) = at else { break };
                at = out[parent].parent;
            }
            if at.is_some() {
                return Err(corrupt("a layer of the Lottie hangs from itself"));
            }
        }
        Ok(out)
    }

    fn layer(
        &mut self,
        layer: &Value,
        i: usize,
        index: &BTreeMap<i64, usize>,
        depth: usize,
    ) -> Result<Layer, MotionError> {
        let kind = number(layer, "ty").unwrap_or(-1.0) as i64;
        let hidden = on(layer, "hd");
        let bad = |what: &str| corrupt(format!("a layer of the Lottie has no {what}"));
        if !hidden {
            if on(layer, "ddd") || kind == 13 {
                return Err(MotionError::Unsupported(Blocker::ThreeD));
            }
            let effects = layer.get("ef").and_then(Value::as_array);
            let draws = |e: &&Value| {
                // The kinds under 8 only hold values for expressions.
                number(e, "ty").is_none_or(|ty| ty >= 8.0) && number(e, "en") != Some(0.0)
            };
            let styles = layer.get("sy").and_then(Value::as_array);
            if effects.into_iter().flatten().any(|e| draws(&e))
                || styles.is_some_and(|all| !all.is_empty())
            {
                return Err(MotionError::Unsupported(Blocker::Effects));
            }
        }
        let what = match kind {
            _ if hidden => What::Nothing,
            0 => {
                let id = layer
                    .get("refId")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad("composition"))?;
                What::Comp {
                    comp: self.comp(id, depth)?,
                    size: (
                        number(layer, "w").ok_or_else(|| bad("width"))?,
                        number(layer, "h").ok_or_else(|| bad("height"))?,
                    ),
                    time: match layer.get("tm") {
                        Some(time) => Some(Prop::read(time, 1)?),
                        None => None,
                    },
                }
            }
            1 => What::Solid {
                size: (
                    number(layer, "sw").ok_or_else(|| bad("width"))?,
                    number(layer, "sh").ok_or_else(|| bad("height"))?,
                ),
                color: layer
                    .get("sc")
                    .and_then(Value::as_str)
                    .and_then(color_of)
                    .ok_or_else(|| bad("colour"))?,
            },
            2 => {
                let id = layer
                    .get("refId")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                What::Picture(*self.pictures.get(id).ok_or_else(|| bad("picture"))?)
            }
            4 => {
                let shapes = layer.get("shapes").and_then(Value::as_array);
                What::Shapes(self.items(shapes.map_or(&[], Vec::as_slice), depth)?)
            }
            5 => return Err(MotionError::Unsupported(Blocker::Text)),
            // What only holds others, and the sound, which is not played.
            3 | 6 => What::Nothing,
            _ => return Err(MotionError::Unsupported(Blocker::Shape)),
        };
        let mut place = Place::read(layer.get("ks"))?;
        place.follows = on(layer, "ao");
        let mut masks = Vec::new();
        for mask in layer
            .get("masksProperties")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let mode = match mask.get("mode").and_then(Value::as_str).unwrap_or("a") {
                "n" => continue,
                "a" => MaskMode::Add,
                "s" => MaskMode::Subtract,
                "i" => MaskMode::Intersect,
                "l" => MaskMode::Lighten,
                "d" => MaskMode::Darken,
                // The difference of two masks.
                _ => return Err(MotionError::Unsupported(Blocker::Shape)),
            };
            if !Prop::field(mask, "x", &[0.0])?.is_always(0.0) {
                return Err(MotionError::Unsupported(Blocker::Shape));
            }
            masks.push(Mask {
                mode,
                path: Prop::read(mask.get("pt").ok_or_else(|| bad("mask"))?, 1)?,
                opacity: Prop::field(mask, "o", &[100.0])?,
                inverted: on(mask, "inv"),
            });
        }
        let cut = number(layer, "tt").unwrap_or(0.0) as i64;
        let matte = if (1..=4).contains(&cut) {
            // The one it names, or the one just over it.
            let by = match number(layer, "tp") {
                Some(named) => index.get(&(named as i64)).copied(),
                None => i.checked_sub(1),
            };
            Some(Matte {
                layer: by.filter(|by| *by != i).ok_or_else(|| bad("matte"))?,
                luma: cut > 2,
                inverted: cut % 2 == 0,
            })
        } else {
            None
        };
        let parent = match number(layer, "parent") {
            Some(named) => Some(*index.get(&(named as i64)).ok_or_else(|| bad("parent"))?),
            None => None,
        };
        let stretch = number(layer, "sr").unwrap_or(1.0);
        Ok(Layer {
            first: number(layer, "ip").unwrap_or(f64::MIN),
            last: number(layer, "op").unwrap_or(f64::MAX),
            start: number(layer, "st").unwrap_or(0.0),
            stretch: if stretch == 0.0 { 1.0 } else { stretch },
            place,
            parent,
            masks,
            matte,
            unseen: hidden || on(layer, "td"),
            blend: blend(layer)?,
            what,
        })
    }

    fn comp(&mut self, id: &str, depth: usize) -> Result<usize, MotionError> {
        if let Some(known) = self.known.get(id) {
            return Ok(*known);
        }
        if !self.open.insert(id.to_owned()) {
            return Err(corrupt("a composition of the Lottie holds itself"));
        }
        let asset = *self
            .raw
            .get(id)
            .ok_or_else(|| corrupt("a composition of the Lottie is missing"))?;
        let layers = asset
            .get("layers")
            .and_then(Value::as_array)
            .ok_or_else(|| corrupt("a composition of the Lottie is empty"))?;
        let layers = self.layers(layers, depth + 1)?;
        self.open.remove(id);
        self.comps.push(Comp { layers });
        self.known.insert(id.to_owned(), self.comps.len() - 1);
        Ok(self.comps.len() - 1)
    }

    fn items(&mut self, all: &[Value], depth: usize) -> Result<Vec<Item>, MotionError> {
        if depth > DEEPEST {
            return Err(MotionError::TooLarge);
        }
        let mut out = Vec::new();
        for item in all {
            self.count()?;
            if on(item, "hd") {
                continue;
            }
            let backwards = number(item, "d") == Some(3.0);
            let figure = |figure| Item::Figure { figure, backwards };
            let read = |key: &str, fallback: &[f64]| Prop::field(item, key, fallback);
            out.push(match item.get("ty").and_then(Value::as_str).unwrap_or("") {
                "gr" => {
                    let inside = item.get("it").and_then(Value::as_array);
                    let inside = inside.map_or(&[][..], Vec::as_slice);
                    let is_place = |v: &&Value| v.get("ty").and_then(Value::as_str) == Some("tr");
                    Item::Group {
                        place: Place::read(inside.iter().find(is_place))?,
                        items: self.items(inside, depth + 1)?,
                    }
                }
                // Read with its group.
                "tr" => continue,
                "sh" => figure(Figure::Path(Prop::read(
                    item.get("ks").ok_or_else(|| corrupt("a path is empty"))?,
                    1,
                )?)),
                "el" => figure(Figure::Ellipse {
                    at: read("p", &[0.0, 0.0])?,
                    size: read("s", &[0.0, 0.0])?,
                }),
                "rc" => figure(Figure::Rect {
                    at: read("p", &[0.0, 0.0])?,
                    size: read("s", &[0.0, 0.0])?,
                    round: read("r", &[0.0])?,
                }),
                "sr" => figure(Figure::Star {
                    at: read("p", &[0.0, 0.0])?,
                    points: read("pt", &[5.0])?,
                    turn: read("r", &[0.0])?,
                    outer: read("or", &[0.0])?,
                    outer_round: read("os", &[0.0])?,
                    inner: if number(item, "sy") == Some(1.0) {
                        Some((read("ir", &[0.0])?, read("is", &[0.0])?))
                    } else {
                        None
                    },
                }),
                "fl" | "st" | "gf" | "gs" => Item::Style(style(item)?),
                "tm" => Item::Trim {
                    from: read("s", &[0.0])?,
                    to: read("e", &[100.0])?,
                    offset: read("o", &[0.0])?,
                    one_by_one: number(item, "m") == Some(2.0),
                },
                "rp" => {
                    let place = item.get("tr").unwrap_or(&Value::Null);
                    Item::Repeat {
                        copies: read("c", &[1.0])?,
                        offset: read("o", &[0.0])?,
                        below: number(item, "m") == Some(2.0),
                        place: Place::read(Some(place))?,
                        first_opacity: Prop::field(place, "so", &[100.0])?,
                        last_opacity: Prop::field(place, "eo", &[100.0])?,
                    }
                }
                // Paths drawn together: that is what is done with them anyway.
                "mm" if number(item, "mm").unwrap_or(1.0) == 1.0 => continue,
                // No name: nothing to draw.
                "no" => continue,
                _ => return Err(MotionError::Unsupported(Blocker::Shape)),
            });
        }
        Ok(out)
    }
}

fn style(item: &Value) -> Result<Style, MotionError> {
    let kind = item.get("ty").and_then(Value::as_str).unwrap_or("");
    let bad = || corrupt("a colour of the Lottie cannot be read");
    // Mixed on its own: only as it is.
    if number(item, "bm").is_some_and(|bm| bm != 0.0) {
        return Err(MotionError::Unsupported(Blocker::Effects));
    }
    let paint = if kind == "fl" || kind == "st" {
        Paint::Color(Prop::read(item.get("c").ok_or_else(bad)?, 3)?)
    } else {
        let g = item.get("g").ok_or_else(bad)?;
        let colors = number(g, "p")
            .filter(|n| (1.0..=256.0).contains(n))
            .ok_or_else(bad)?;
        let colors = colors as usize;
        Paint::Gradient {
            radial: number(item, "t") == Some(2.0),
            from: Prop::field(item, "s", &[0.0, 0.0])?,
            to: Prop::field(item, "e", &[0.0, 0.0])?,
            bright: Prop::field(item, "h", &[0.0])?,
            bright_way: Prop::field(item, "a", &[0.0])?,
            colors,
            stops: Prop::read(g.get("k").ok_or_else(bad)?, colors * 4)?,
        }
    };
    let pen = if kind == "st" || kind == "gs" {
        let mut dashes = Vec::new();
        let mut dash_from = None;
        for part in item
            .get("d")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let value = Prop::field(part, "v", &[0.0])?;
            if part.get("n").and_then(Value::as_str) == Some("o") {
                dash_from = Some(value);
            } else {
                dashes.push(value);
            }
        }
        Some(Pen {
            width: Prop::field(item, "w", &[1.0])?,
            cap: match number(item, "lc").unwrap_or(2.0) as i64 {
                1 => tiny_skia::LineCap::Butt,
                3 => tiny_skia::LineCap::Square,
                _ => tiny_skia::LineCap::Round,
            },
            join: match number(item, "lj").unwrap_or(2.0) as i64 {
                1 => tiny_skia::LineJoin::Miter,
                3 => tiny_skia::LineJoin::Bevel,
                _ => tiny_skia::LineJoin::Round,
            },
            miter: number(item, "ml").unwrap_or(4.0),
            dashes,
            dash_from,
        })
    } else {
        None
    };
    Ok(Style {
        paint,
        opacity: Prop::field(item, "o", &[100.0])?,
        even_odd: number(item, "r") == Some(2.0),
        pen,
    })
}
