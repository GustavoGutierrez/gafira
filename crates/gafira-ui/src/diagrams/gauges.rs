//! Gauges (spec 153): arcs of colour with a needle and a hub, every piece
//! a shape of its own.

use kurbo::BezPath;

use super::boards::arc;
use super::sheet::{Look, NONE, Sheet, Words};
use crate::shapes::Piece;

const INK: u32 = 0x1E_293B;
const WHITE: u32 = 0xFF_FFFF;

/// Where a gauge is and the turn it covers, in degrees from the right,
/// clockwise.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dial {
    pub at: (f64, f64),
    pub outer: f64,
    pub inner: f64,
    pub from: f64,
    pub to: f64,
    /// The gap between two pieces, in degrees.
    pub gap: f64,
}

impl Dial {
    /// Half a turn, from the left over the top.
    const fn half(at: (f64, f64), outer: f64, inner: f64, gap: f64) -> Self {
        Self {
            at,
            outer,
            inner,
            from: 180.0,
            to: 360.0,
            gap,
        }
    }

    /// Where the pieces of a dial in `n` equal parts start and end.
    pub(super) fn pieces(&self, n: usize) -> Vec<(f64, f64)> {
        let side = (self.to - self.from - self.gap * (n as f64 - 1.0)) / n as f64;
        (0..n)
            .map(|i| self.from + (side + self.gap) * i as f64)
            .map(|from| (from, from + side))
            .collect()
    }

    fn point(&self, r: f64, turn: f64) -> (f64, f64) {
        let t = turn.to_radians();
        (self.at.0 + r * t.cos(), self.at.1 + r * t.sin())
    }

    /// The turn of a value from 0 to 1.
    fn turn(&self, value: f64) -> f64 {
        self.from + (self.to - self.from) * value
    }
}

/// A piece of the arc of `dial`.
fn piece(s: &mut Sheet, dial: Dial, (from, to): (f64, f64), look: Look) {
    let mut path = BezPath::new();
    path.move_to(dial.point(dial.outer, from));
    arc(&mut path, dial.at, dial.outer, from, to);
    path.line_to(dial.point(dial.inner, to));
    arc(&mut path, dial.at, dial.inner, to, from);
    path.close_path();
    s.path(path, NONE, look);
}

fn scale(s: &mut Sheet, dial: Dial, colors: &[u32], edge: Option<u32>) {
    for (at, color) in dial.pieces(colors.len()).into_iter().zip(colors) {
        let look = Look::new(*color, INK);
        let look = edge.map_or(look, |edge| look.edge(edge, 3.0));
        piece(s, dial, at, look);
    }
}

/// The needle at `value` (0 to 1), `reach` long, and its hub.
fn needle(s: &mut Sheet, dial: Dial, value: f64, reach: f64, color: u32) {
    let turn = dial.turn(value);
    let wide = dial.outer * 0.045;
    let points = [
        dial.point(reach, turn),
        dial.point(wide, turn + 90.0),
        dial.point(wide * 1.6, turn + 180.0),
        dial.point(wide, turn - 90.0),
    ];
    s.poly(&points, NONE, Look::new(color, WHITE));
    let hub = dial.outer * 0.15;
    s.put(
        Piece::Circle,
        (dial.at.0, dial.at.1, hub, hub),
        NONE,
        Look::new(color, WHITE),
    );
    s.put(
        Piece::Circle,
        (dial.at.0, dial.at.1, hub * 0.4, hub * 0.4),
        NONE,
        Look::new(WHITE, INK),
    );
}

/// Words around a dial, past its pieces.
fn around(s: &mut Sheet, dial: Dial, names: &[Words], r: f64, wide: f64, look: Look) {
    for ((from, to), name) in dial.pieces(names.len()).into_iter().zip(names) {
        let (x, y) = dial.point(r, (from + to) / 2.0);
        s.text((x, y, wide), *name, look);
    }
}

pub(super) fn three(s: &mut Sheet) {
    let dial = Dial::half((300.0, 300.0), 280.0, 180.0, 2.0);
    scale(s, dial, &[0xEF_4444, 0xFB_BF24, 0x22_C55E], None);
    needle(s, dial, 0.78, 215.0, INK);
    let look = Look::words(INK).font("Montserrat").size(20.0).bold();
    s.text((70.0, 325.0, 120.0), ("Bajo", "Low"), look);
    s.text((530.0, 325.0, 120.0), ("Alto", "High"), look);
    s.text(
        (300.0, 370.0, 420.0),
        ("Satisfacción: 78 %", "Satisfaction: 78%"),
        look.size(30.0),
    );
}

pub(super) fn five(s: &mut Sheet) {
    let dial = Dial::half((400.0, 380.0), 280.0, 150.0, 0.0);
    scale(
        s,
        dial,
        &[0xDC_2626, 0xF9_7316, 0xFA_CC15, 0x84_CC16, 0x16_A34A],
        Some(0x17_1717),
    );
    needle(s, dial, 0.5, 235.0, 0x17_1717);
    let names = [
        ("Muy mal", "Very bad"),
        ("Mal", "Bad"),
        ("Regular", "Fair"),
        ("Bien", "Good"),
        ("Muy bien", "Very good"),
    ];
    around(
        s,
        dial,
        &names,
        335.0,
        110.0,
        Look::words(0x17_1717).font("Poppins").size(20.0).bold(),
    );
}

/// Many thin pieces that go from one colour to another, on a dark board.
pub(super) fn speed(s: &mut Sheet) {
    const COLORS: [u32; 15] = [
        0x22_D3EE, 0x22_D3EE, 0x2D_D4BF, 0x34_D399, 0x4A_DE80, 0x86_EFAC, 0xA3_E635, 0xD9_F99D,
        0xFD_E047, 0xFA_CC15, 0xFB_BF24, 0xFB_923C, 0xF9_7316, 0xF8_7171, 0xEF_4444,
    ];
    s.card(
        (320.0, 310.0, 640.0, 620.0),
        NONE,
        Look::new(0x0B_1120, WHITE).round(32.0),
    );
    let dial = Dial {
        at: (320.0, 310.0),
        outer: 260.0,
        inner: 215.0,
        from: 140.0,
        to: 400.0,
        gap: 3.0,
    };
    scale(s, dial, &COLORS, None);
    needle(s, dial, 0.64, 190.0, 0xF8_FAFC);
    let look = Look::words(0xF8_FAFC).font("Manrope").bold();
    s.text((320.0, 440.0, 200.0), ("128", "128"), look.size(64.0));
    s.text(
        (320.0, 495.0, 200.0),
        ("km/h", "km/h"),
        look.ink(0x94_A3B8).size(24.0),
    );
    s.text((165.0, 530.0, 80.0), ("0", "0"), look.size(22.0));
    s.text((475.0, 530.0, 80.0), ("200", "200"), look.size(22.0));
    s.text(
        (320.0, 575.0, 400.0),
        ("Velocidad", "Speed"),
        look.size(28.0),
    );
}

/// A whole ring, filled up to a share.
pub(super) fn ring(s: &mut Sheet) {
    let whole = Dial {
        at: (250.0, 250.0),
        outer: 230.0,
        inner: 170.0,
        from: -90.0,
        to: 270.0,
        gap: 0.0,
    };
    s.put(
        Piece::Circle,
        (250.0, 250.0, 460.0, 460.0),
        NONE,
        Look::new(0xE0_E7FF, INK),
    );
    piece(
        s,
        whole,
        (whole.turn(0.0), whole.turn(0.72)),
        Look::new(0x4F_46E5, WHITE),
    );
    s.put(
        Piece::Circle,
        (250.0, 250.0, 340.0, 340.0),
        NONE,
        Look::new(WHITE, INK),
    );
    let look = Look::words(INK).font("Montserrat").bold();
    s.text((250.0, 230.0, 280.0), ("72 %", "72%"), look.size(76.0));
    s.text(
        (250.0, 305.0, 260.0),
        ("Meta del mes", "Goal of the month"),
        look.ink(0x47_5569).size(22.0),
    );
}

pub(super) fn risk(s: &mut Sheet) {
    let dial = Dial::half((340.0, 360.0), 320.0, 130.0, 1.5);
    scale(s, dial, &[0xBB_F7D0, 0xFE_F08A, 0xFE_D7AA, 0xFE_CACA], None);
    let edge = Dial {
        inner: 320.0,
        outer: 340.0,
        ..dial
    };
    scale(s, edge, &[0x16_A34A, 0xCA_8A04, 0xEA_580C, 0xDC_2626], None);
    let names = [
        ("Bajo", "Low"),
        ("Medio", "Medium"),
        ("Alto", "High"),
        ("Crítico", "Critical"),
    ];
    around(
        s,
        dial,
        &names,
        262.0,
        110.0,
        Look::words(INK).font("DM Sans").size(23.0).bold(),
    );
    needle(s, dial, 0.6, 205.0, 0x33_4155);
    s.text(
        (340.0, 430.0, 420.0),
        ("Nivel de riesgo", "Risk level"),
        Look::words(INK).font("DM Sans").size(32.0).bold(),
    );
}

/// Three small gauges side by side.
pub(super) fn trio(s: &mut Sheet) {
    let dials: [(Words, &'static str, f64, u32, u32); 3] = [
        (("Ventas", "Sales"), "85", 0.85, 0x0D_9488, 0xCC_FBF1),
        (("Calidad", "Quality"), "64", 0.64, 0xD9_7706, 0xFE_F3C7),
        (("Entregas", "Deliveries"), "38", 0.38, 0xDB_2777, 0xFC_E7F3),
    ];
    for (i, (name, value, share, dark, light)) in dials.into_iter().enumerate() {
        let x = 160.0 + 350.0 * i as f64;
        s.card(
            (x, 150.0, 330.0, 300.0),
            NONE,
            Look::new(WHITE, INK).edge(0xE2_E8F0, 3.0).round(24.0),
        );
        let dial = Dial::half((x, 180.0), 125.0, 90.0, 0.0);
        let turn = dial.turn(share);
        piece(s, dial, (dial.from, turn), Look::new(dark, WHITE));
        piece(s, dial, (turn, dial.to), Look::new(light, INK));
        let look = Look::words(INK).font("Manrope").bold();
        s.text((x, 155.0, 150.0), (value, value), look.size(52.0));
        s.text((x, 245.0, 280.0), name, look.ink(dark).size(26.0));
    }
}
