//! A value of a Lottie file, fixed or changing in time.

use kurbo::{CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point};
use serde_json::Value;

use crate::{Blocker, MotionError, corrupt};

/// Numbers that may change in time. A path is kept as numbers too: whether
/// it is closed, then its points, then the handles of each one.
#[derive(Clone, Debug)]
pub(crate) struct Prop(Vec<Key>);

#[derive(Clone, Debug)]
struct Key {
    t: f64,
    value: Vec<f64>,
    /// What it reaches by the next key, when it is not the value of that one.
    end: Option<Vec<f64>>,
    /// The curve to the next key for each number, or one for all.
    ease: Vec<[f64; 4]>,
    hold: bool,
    /// The handles of a position that goes along a curve.
    out: Vec<f64>,
    into: Vec<f64>,
}

fn numbers(value: &Value) -> Option<Vec<f64>> {
    let numbers = match value {
        Value::Number(n) => vec![n.as_f64()?],
        Value::Array(all) if all.first().is_some_and(Value::is_object) => {
            return all.first().and_then(numbers);
        }
        Value::Array(all) => all.iter().map(Value::as_f64).collect::<Option<Vec<_>>>()?,
        Value::Object(path) => {
            let closed = match path.get("c") {
                Some(Value::Bool(c)) => *c,
                Some(Value::Number(n)) => n.as_f64() != Some(0.0),
                _ => false,
            };
            let mut out = vec![f64::from(u8::from(closed))];
            let points = path.get("v")?.as_array()?.len();
            for key in ["v", "i", "o"] {
                let list = path.get(key)?.as_array()?;
                if list.len() != points {
                    return None;
                }
                for point in list {
                    out.push(point.get(0)?.as_f64()?);
                    out.push(point.get(1)?.as_f64()?);
                }
            }
            out
        }
        _ => return None,
    };
    numbers.iter().all(|n| n.is_finite()).then_some(numbers)
}

fn list(value: Option<&Value>) -> Vec<f64> {
    value.and_then(numbers).unwrap_or_default()
}

impl Prop {
    pub(crate) fn fixed(value: Vec<f64>) -> Self {
        Self(vec![Key {
            t: 0.0,
            value,
            end: None,
            ease: Vec::new(),
            hold: true,
            out: Vec::new(),
            into: Vec::new(),
        }])
    }

    /// The property `value` with at least `least` numbers.
    pub(crate) fn read(value: &Value, least: usize) -> Result<Self, MotionError> {
        if value.get("x").is_some_and(Value::is_string) {
            return Err(MotionError::Unsupported(Blocker::Expressions));
        }
        let bad = || corrupt("a value of the Lottie cannot be read");
        let k = value.get("k").ok_or_else(bad)?;
        let keyed = k
            .as_array()
            .and_then(|all| all.first())
            .is_some_and(|first| first.get("t").is_some());
        let read = if keyed {
            let mut keys: Vec<Key> = Vec::new();
            for key in k.as_array().into_iter().flatten() {
                let t = key.get("t").and_then(Value::as_f64).ok_or_else(bad)?;
                // The last key of older files has no value: the one the key
                // before it reaches.
                let value = match key.get("s").and_then(numbers) {
                    Some(value) => value,
                    None => match keys.last() {
                        Some(before) => before.end.clone().unwrap_or_else(|| before.value.clone()),
                        None => return Err(bad()),
                    },
                };
                let part = |side: &str, axis: &str| list(key.get(side).and_then(|s| s.get(axis)));
                let (ox, oy, ix, iy) = (
                    part("o", "x"),
                    part("o", "y"),
                    part("i", "x"),
                    part("i", "y"),
                );
                let curves = [&ox, &oy, &ix, &iy]
                    .map(Vec::len)
                    .into_iter()
                    .min()
                    .unwrap_or(0);
                keys.push(Key {
                    t,
                    value,
                    end: key.get("e").and_then(numbers),
                    ease: (0..curves).map(|i| [ox[i], oy[i], ix[i], iy[i]]).collect(),
                    hold: key.get("h").and_then(Value::as_f64) == Some(1.0),
                    out: list(key.get("to")),
                    into: list(key.get("ti")),
                });
            }
            keys.sort_by(|a, b| a.t.total_cmp(&b.t));
            Self(keys)
        } else {
            Self::fixed(numbers(k).ok_or_else(bad)?)
        };
        if read.0.iter().any(|key| key.value.len() < least) {
            return Err(bad());
        }
        Ok(read)
    }

    /// [`Self::read`] of `parent[key]`, or `fallback` without it.
    pub(crate) fn field(parent: &Value, key: &str, fallback: &[f64]) -> Result<Self, MotionError> {
        match parent.get(key) {
            Some(value) if !value.is_null() => Self::read(value, fallback.len().min(2)),
            _ => Ok(Self::fixed(fallback.to_vec())),
        }
    }

    /// Its numbers at the frame `f`.
    pub(crate) fn at(&self, f: f64) -> Vec<f64> {
        let next = self.0.partition_point(|key| key.t <= f);
        let Some(key) = next.checked_sub(1).map(|i| &self.0[i]) else {
            return self.0.first().map(|k| k.value.clone()).unwrap_or_default();
        };
        let Some(after) = self.0.get(next).filter(|_| !key.hold) else {
            return key.value.clone();
        };
        let end = key.end.as_ref().unwrap_or(&after.value);
        // Paths of different points do not turn into each other.
        if end.len() != key.value.len() {
            return key.value.clone();
        }
        let u = ((f - key.t) / (after.t - key.t)).clamp(0.0, 1.0);
        let eased = |i: usize| {
            let curve = key.ease.get(i).or_else(|| key.ease.first());
            curve.map_or(u, |curve| ease(*curve, u))
        };
        let mut out: Vec<f64> = key
            .value
            .iter()
            .zip(end)
            .enumerate()
            .map(|(i, (a, b))| a + (b - a) * eased(i))
            .collect();
        if let Some(at) = along(key, end, eased(0)) {
            (out[0], out[1]) = (at.x, at.y);
        }
        out
    }

    pub(crate) fn one(&self, f: f64) -> f64 {
        self.at(f).first().copied().unwrap_or(0.0)
    }

    pub(crate) fn two(&self, f: f64) -> (f64, f64) {
        let v = self.at(f);
        let x = v.first().copied().unwrap_or(0.0);
        (x, v.get(1).copied().unwrap_or(x))
    }

    /// Whether it is never other than `value`.
    pub(crate) fn is_always(&self, value: f64) -> bool {
        self.0.iter().all(|key| {
            let same = |all: &Vec<f64>| all.iter().all(|v| (v - value).abs() < 1e-9);
            same(&key.value) && key.end.as_ref().is_none_or(same)
        })
    }
}

/// How far along `[x1, y1, x2, y2]` time `u` is.
fn ease([x1, y1, x2, y2]: [f64; 4], u: f64) -> f64 {
    let (x1, x2) = (x1.clamp(0.0, 1.0), x2.clamp(0.0, 1.0));
    let curve = |a: f64, b: f64, s: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
    };
    // It only goes forward in time, so halving finds it.
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        if curve(x1, x2, middle) < u {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve(y1, y2, (low + high) / 2.0)
}

/// Where a position that goes along a curve is, `u` of its length.
fn along(key: &Key, end: &[f64], u: f64) -> Option<Point> {
    let bent = |v: &[f64]| v.len() >= 2 && (v[0] != 0.0 || v[1] != 0.0);
    if key.value.len() < 2 || !(bent(&key.out) || bent(&key.into)) {
        return None;
    }
    let point = |v: &[f64]| Point::new(v[0], v[1]);
    let by = |v: &[f64]| {
        let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
        kurbo::Vec2::new(at(0), at(1))
    };
    let (a, b) = (point(&key.value), point(end));
    let curve = CubicBez::new(a, a + by(&key.out), b + by(&key.into), b);
    // Past its ends it goes on straight.
    if !(0.0..=1.0).contains(&u) {
        let (edge, over) = if u < 0.0 { (0.0, u) } else { (1.0, u - 1.0) };
        let way = curve.deriv().eval(edge).to_vec2();
        return Some(curve.eval(edge) + way * over);
    }
    let length = curve.arclen(1e-3);
    Some(curve.eval(curve.inv_arclen(length * u, 1e-3)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(value: Value) -> Prop {
        Prop::read(&value, 1).expect("a value")
    }

    // §4: straight, eased and held keys.
    #[test]
    fn s173_p1_keys_go_from_one_to_the_next() {
        let line = json!({"x": [0.33], "y": [0.33]});
        let to = json!({"x": [0.67], "y": [0.67]});
        let p = read(json!({"a": 1, "k": [
            {"t": 0, "s": [0], "e": [360], "o": line, "i": to},
            {"t": 48, "s": [360]}]}));
        for (f, want) in [
            (0.0, 0.0),
            (12.0, 90.0),
            (24.0, 180.0),
            (48.0, 360.0),
            (90.0, 360.0),
        ] {
            assert!((p.one(f) - want).abs() < 1e-6, "{f}: {}", p.one(f));
        }
        let slow = read(json!({"k": [
            {"t": 0, "s": [0], "o": {"x": 0.42, "y": 0}, "i": {"x": 1, "y": 1}},
            {"t": 10, "s": [1]}]}));
        assert!(slow.one(2.0) < 0.1 && slow.one(8.0) < 0.75);
        let held = read(json!({"k": [{"t": 0, "s": [5], "h": 1}, {"t": 10, "s": [9]}]}));
        assert_eq!((held.one(9.99), held.one(10.0)), (5.0, 9.0));
        // The last key of older files has no value of its own.
        let old = read(json!({"k": [{"t": 0, "s": [1], "e": [3]}, {"t": 10}]}));
        assert!((old.one(10.0) - 3.0).abs() < 1e-9 && (old.one(5.0) - 2.0).abs() < 1e-9);
    }

    // A position along a curve goes at an even pace over it.
    #[test]
    fn s173_p1_a_position_follows_its_curve() {
        let p = read(json!({"k": [
            {"t": 0, "s": [0, 0], "to": [0, 50], "ti": [0, 50]},
            {"t": 10, "s": [100, 0]}]}));
        let middle = p.two(5.0);
        assert!(
            (middle.0 - 50.0).abs() < 0.1 && middle.1 > 30.0,
            "{middle:?}"
        );
        assert_eq!(p.two(10.0), (100.0, 0.0));
    }

    // Expressions never run: they are named.
    #[test]
    fn s173_p1_an_expression_is_refused() {
        let value = json!({"a": 0, "k": 1, "x": "var $bm_rt = time * 10;"});
        assert!(matches!(
            Prop::read(&value, 1),
            Err(MotionError::Unsupported(Blocker::Expressions))
        ));
    }
}
