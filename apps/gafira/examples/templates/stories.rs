//! Instagram stories (1080 × 1920 px): greetings, a travel diary, a new
//! collection, a reminder, an album, the deals of the day, a quote and a
//! new month. What matters stays clear of the top and the bottom of the
//! page, where the app draws over a story.

use super::kit::*;
use super::*;

const STORY: (f64, f64, &str) = (1080.0, 1920.0, "px");
/// The width of a story.
const W: f64 = 1080.0;

/// A text centred across the whole page, from `y`.
fn centred(d: &mut Doc, p: &mut Page, y: f64, text: &str, f: Font) {
    d.text(p, (60.0, y, W - 120.0), text, f.center());
}

/// A locked shape of the Formas panel, `h` tall and centred on `(cx, cy)`.
fn ornament_at(d: &mut Doc, p: &mut Page, (cx, cy, h): (f64, f64, f64), key: &str, fill: &str) {
    let (_, aspect) = gafira_ui::piece_geometry(key).expect("a shape of the panel");
    ornament(d, p, (cx - h * aspect / 2.0, cy - h / 2.0, h), key, fill);
}

/// Where a point `(dx, dy)` from the centre `(cx, cy)` lies once what it
/// belongs to is turned by `degrees` about that centre.
fn around((cx, cy): (f64, f64), (dx, dy): (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
}

/// An instant photo: a sheet of `paper` `w` × `h` centred on `(cx, cy)`
/// and turned by `degrees`, its shadow, the photo in it and a line
/// written under the photo. Every part turns about the same centre, so
/// the photo and the line stay square with the sheet.
fn instant(
    d: &mut Doc,
    p: &mut Page,
    (cx, cy, w, h): (f64, f64, f64, f64),
    degrees: f64,
    paper: &str,
    (photo, offset): (&str, (f64, f64)),
    (caption, f): (&str, Font),
) {
    veil(
        d,
        p,
        (cx - w / 2.0 + 14.0, cy - h / 2.0 + 20.0, w, h),
        "#000000",
        0.22,
    );
    Doc::turn_last(p, degrees);
    block(d, p, (cx - w / 2.0, cy - h / 2.0, w, h), paper, 6.0);
    Doc::turn_last(p, degrees);
    let margin = w * 0.055;
    let foot = h * 0.19;
    let (pw, ph) = (w - 2.0 * margin, h - margin - foot);
    let (x, y) = around((cx, cy), (0.0, -h / 2.0 + margin + ph / 2.0), degrees);
    d.photo(
        p,
        (x - pw / 2.0, y - ph / 2.0, pw, ph),
        rect_clip(0.0),
        photo,
        offset,
    );
    Doc::turn_last(p, degrees);
    let f = f.center().line(1.0);
    let th = f.size * 1.35;
    let (x, y) = around((cx, cy), (0.0, h / 2.0 - foot / 2.0), degrees);
    d.text(p, (x - pw / 2.0, y - th / 2.0, pw), caption, f);
    Doc::turn_last(p, degrees);
}

pub(super) fn story_good_morning(l: Lang) -> Document {
    const CREAM: &str = "#F6EDE1";
    const LATTE: &str = "#EAD5BB";
    const BROWN: &str = "#4A2E1F";
    const CARAMEL: &str = "#A9682F";
    let mut d = Doc::new();
    d.page(STORY, solid(CREAM), |d, p| {
        disc(d, p, (140.0, 700.0, 800.0, 800.0), LATTE);
        ornament_at(d, p, (176.0, 640.0, 64.0), "pieces.star4", CARAMEL);
        ornament_at(d, p, (912.0, 1500.0, 44.0), "pieces.star4", CARAMEL);
        centred(
            d,
            p,
            280.0,
            l.pick("LUNES · 7:00 AM", "MONDAY · 7:00 AM"),
            font("Montserrat", 28.0, CARAMEL).bold().spaced(400.0),
        );
        centred(
            d,
            p,
            340.0,
            l.pick("Buenos\ndías", "Good\nmorning"),
            font("DM Serif Display", 150.0, BROWN).line(0.9),
        );
        // The cup, in the middle of the disc.
        d.image(p, (230.0, 801.0, 620.0), "coffee");
        centred(
            d,
            p,
            1540.0,
            l.pick(
                "Que tu café esté fuerte\ny tu lunes sea corto.",
                "May your coffee be strong\nand your Monday short.",
            ),
            font("Cormorant Garamond", 54.0, BROWN).italic().line(1.05),
        );
    });
    d.document()
}

pub(super) fn story_travel_diary(l: Lang) -> Document {
    const SEA: &str = "#1D4B57";
    const SAND: &str = "#F2C879";
    const PAPER: &str = "#FFFDF8";
    let mut d = Doc::new();
    d.page(STORY, solid(SEA), |d, p| {
        disc(d, p, (-260.0, 1380.0, 760.0, 760.0), "#246070");
        disc(d, p, (700.0, -220.0, 620.0, 620.0), "#246070");
        centred(
            d,
            p,
            270.0,
            l.pick("DIARIO DE VIAJE", "TRAVEL DIARY"),
            font("Montserrat", 28.0, SAND).bold().spaced(400.0),
        );
        centred(
            d,
            p,
            330.0,
            "Cartagena",
            font("Great Vibes", 170.0, PAPER).line(1.0),
        );
        instant(
            d,
            p,
            (540.0, 1060.0, 760.0, 860.0),
            -4.0,
            PAPER,
            ("couple", (0.0, 0.0)),
            (
                l.pick("Día 3 · ciudad amurallada", "Day 3 · the walled city"),
                font("Kaushan Script", 42.0, SEA),
            ),
        );
        // A strip of tape over the top edge of the sheet.
        let (tx, ty) = around((540.0, 1060.0), (0.0, -430.0), -4.0);
        veil(d, p, (tx - 110.0, ty - 30.0, 220.0, 60.0), SAND, 0.9);
        Doc::turn_last(p, -7.0);
        pill(
            d,
            p,
            (310.0, 1600.0, 460.0, 76.0),
            SAND,
            l.pick("GUARDA ESTA RUTA", "SAVE THIS ROUTE"),
            font("Montserrat", 26.0, SEA).bold().spaced(150.0),
        );
    });
    d.document()
}

pub(super) fn story_new_collection(l: Lang) -> Document {
    const RED: &str = "#D7263D";
    const CREAM: &str = "#FFF4E4";
    const NIGHT: &str = "#1B1B1F";
    let mut d = Doc::new();
    d.page(STORY, solid(RED), |d, p| {
        // The two words fill the width, whatever their length.
        let giant = |word: &str| 1500.0 / (word.chars().count() as f64).max(4.0);
        let top = l.pick("NUEVA", "NEW");
        let size = giant(top).min(340.0);
        centred(
            d,
            p,
            620.0 - size * 1.35,
            top,
            font("Anton", size, CREAM).line(1.0),
        );
        let bottom = l.pick("COLECCIÓN", "DROP");
        let size = giant(bottom).min(200.0);
        centred(d, p, 1330.0, bottom, font("Anton", size, CREAM).line(1.0));
        instant(
            d,
            p,
            (540.0, 960.0, 620.0, 800.0),
            3.0,
            CREAM,
            ("marketing", (0.0, 0.05)),
            (
                l.pick("edición limitada", "limited edition"),
                font("Mr Dafoe", 56.0, RED),
            ),
        );
        centred(
            d,
            p,
            150.0,
            l.pick("@TUMARCA", "@YOURBRAND"),
            font("Montserrat", 24.0, CREAM).bold().spaced(400.0),
        );
        pill(
            d,
            p,
            (290.0, 1640.0, 500.0, 78.0),
            CREAM,
            l.pick("DESCÚBRELA HOY", "DISCOVER IT TODAY"),
            font("Montserrat", 26.0, NIGHT).bold().spaced(150.0),
        );
    });
    d.document()
}

pub(super) fn story_hello_friday(l: Lang) -> Document {
    const NIGHT: &str = "#20222B";
    const GOLD: &str = "#E9C46A";
    const CREAM: &str = "#F7F1E3";
    let mut d = Doc::new();
    d.page(STORY, solid(NIGHT), |d, p| {
        d.ring(p, (90.0, 510.0, 900.0, 900.0), GOLD, 2.0);
        Doc::lock_last(p);
        d.ring(p, (120.0, 540.0, 840.0, 840.0), "#4A4638", 1.0);
        Doc::lock_last(p);
        ornament_at(d, p, (540.0, 690.0, 64.0), "pieces.star4", GOLD);
        centred(
            d,
            p,
            770.0,
            l.pick("TERMINANDO LA SEMANA", "WRAPPING UP THE WEEK"),
            font("Montserrat", 24.0, GOLD).bold().spaced(400.0),
        );
        centred(
            d,
            p,
            820.0,
            l.pick("HOLA\nVIERNES", "HELLO\nFRIDAY"),
            font("DM Serif Display", 150.0, CREAM).line(0.9),
        );
        centred(
            d,
            p,
            1200.0,
            l.pick("¡Vamos, que se puede!", "Come on, you've got this!"),
            font("Cormorant Garamond", 54.0, CREAM).italic(),
        );
        ornament_at(d, p, (540.0, 1335.0, 44.0), "pieces.star4", GOLD);
        centred(
            d,
            p,
            1610.0,
            l.pick("@TUMARCA", "@YOURBRAND"),
            font("Montserrat", 24.0, GOLD).bold().spaced(400.0),
        );
    });
    d.document()
}

pub(super) fn story_reminder(l: Lang) -> Document {
    const BLUSH: &str = "#F9C5D5";
    const ROSE: &str = "#E0457B";
    const PETAL: &str = "#F28FB1";
    const PLUM: &str = "#3A2230";
    let mut d = Doc::new();
    d.page(STORY, solid(BLUSH), |d, p| {
        for (cx, cy, h, turn) in [
            (170.0, 470.0, 96.0, -14.0),
            (915.0, 590.0, 64.0, 12.0),
            (150.0, 1480.0, 72.0, 10.0),
            (925.0, 1420.0, 104.0, -10.0),
        ] {
            d.icon_at(p, (cx, cy, h), "heart", PETAL);
            Doc::turn_last(p, turn);
            Doc::lock_last(p);
        }
        centred(
            d,
            p,
            330.0,
            l.pick("¡No lo olvides!", "Don't forget!"),
            font("Pacifico", 84.0, ROSE).line(1.0),
        );
        block(d, p, (130.0, 660.0, 820.0, 640.0), WHITE, 48.0);
        // The heart sits in the middle of its disc, and the disc on the
        // top edge of the card.
        disc(d, p, (465.0, 585.0, 150.0, 150.0), ROSE);
        d.icon_at(p, (540.0, 660.0, 68.0), "heart", WHITE);
        d.text(
            p,
            (130.0, 780.0, 820.0),
            l.pick("RECORDATORIO", "REMINDER"),
            font("Montserrat", 30.0, ROSE).bold().center().spaced(400.0),
        );
        d.text(
            p,
            (130.0, 850.0, 820.0),
            l.pick(
                "Envío gratis\nen compras\ndesde $50",
                "Free shipping\non orders\nover $50",
            ),
            font("Poppins", 76.0, PLUM).bold().center().line(1.0),
        );
        d.text(
            p,
            (130.0, 1190.0, 820.0),
            l.pick("Solo hasta el domingo", "Until Sunday only"),
            font("Lato", 36.0, "#8A5A6B").center(),
        );
        pill(
            d,
            p,
            (290.0, 1390.0, 500.0, 84.0),
            ROSE,
            l.pick("COMPRAR AHORA", "SHOP NOW"),
            font("Montserrat", 28.0, WHITE).bold().spaced(150.0),
        );
    });
    d.document()
}

pub(super) fn story_three_moments(l: Lang) -> Document {
    const LINEN: &str = "#F4EFE6";
    const PINE: &str = "#23302B";
    const CLAY: &str = "#C2603F";
    let mut d = Doc::new();
    d.page(STORY, solid(LINEN), |d, p| {
        block(d, p, (0.0, 0.0, 400.0, 1920.0), "#E9E0D0", 0.0);
        for (x, y, photo) in [
            (80.0, 230.0, "friends"),
            (380.0, 590.0, "couple"),
            (80.0, 950.0, "travelers"),
        ] {
            veil(d, p, (x + 12.0, y + 16.0, 620.0, 420.0), "#000000", 0.16);
            d.photo(p, (x, y, 620.0, 420.0), rect_clip(0.0), photo, (0.0, 0.0));
            Doc::outline_last(p, WHITE, 14.0);
        }
        ornament_at(d, p, (880.0, 410.0, 120.0), "pieces.star4", CLAY);
        ornament_at(d, p, (220.0, 800.0, 72.0), "pieces.star4", CLAY);
        ornament_at(d, p, (860.0, 1180.0, 56.0), "pieces.star4", PINE);
        d.text(
            p,
            (80.0, 1440.0, 920.0),
            l.pick("ÁLBUM DE VIAJE", "TRAVEL ALBUM"),
            font("Montserrat", 26.0, CLAY).bold().spaced(400.0),
        );
        d.text(
            p,
            (80.0, 1490.0, 920.0),
            l.pick(
                "Tres días,\nmil recuerdos",
                "Three days,\na thousand memories",
            ),
            font("DM Serif Display", 84.0, PINE).line(0.95),
        );
    });
    d.document()
}

pub(super) fn story_todays_deals(l: Lang) -> Document {
    const PAPER: &str = "#FFFBF2";
    const NIGHT: &str = "#16161A";
    const SUN: &str = "#FFD23F";
    const RED: &str = "#EF3E36";
    let mut d = Doc::new();
    d.page(STORY, solid(PAPER), |d, p| {
        disc(d, p, (-110.0, 960.0, 1300.0, 1300.0), SUN);
        pill(
            d,
            p,
            (90.0, 190.0, 340.0, 62.0),
            NIGHT,
            l.pick("SOLO POR HOY", "TODAY ONLY"),
            font("Montserrat", 24.0, SUN).bold().spaced(200.0),
        );
        d.text(
            p,
            (90.0, 290.0, 900.0),
            l.pick("Las\npromos\nde hoy.", "Today's\nbest\ndeals."),
            font("Poppins", 150.0, NIGHT).bold().line(0.86),
        );
        d.image(p, (230.0, 1040.0, 620.0), "gift-bags");
        // The price tag: its text centred on the burst.
        d.burst(p, (720.0, 770.0, 300.0, 300.0), RED, 16, 0.42);
        Doc::lock_last(p);
        let f = font("Anton", 92.0, WHITE).center().line(1.0);
        d.text(
            p,
            (720.0, 770.0 + (300.0 - f.size * 1.35) / 2.0, 300.0),
            "-30%",
            f,
        );
        centred(
            d,
            p,
            1700.0,
            l.pick("Desliza y aprovecha", "Swipe up and save"),
            font("Montserrat", 32.0, NIGHT).bold(),
        );
    });
    d.document()
}

pub(super) fn story_take_your_time(l: Lang) -> Document {
    const FOREST: &str = "#24382F";
    const MOSS: &str = "#2F4A3E";
    const CREAM: &str = "#F3EBDD";
    const SAGE: &str = "#9DB5A0";
    let mut d = Doc::new();
    d.page(STORY, solid(FOREST), |d, p| {
        let (w, h) = (700.0, 1200.0);
        ground(d, p, (190.0, 330.0, w, h), arch(w, h), MOSS);
        // The sprig is 353 × 640: 300 wide, in the middle of the arch.
        d.image(p, (390.0, 410.0, 300.0), "eucalyptus");
        centred(
            d,
            p,
            990.0,
            l.pick("Tómate\ntu tiempo.", "Take\nyour time."),
            font("Alice", 118.0, CREAM).line(0.95),
        );
        block(d, p, (490.0, 1326.0, 100.0, 3.0), SAGE, 1.5);
        centred(
            d,
            p,
            1352.0,
            l.pick(
                "Vas a llegar cuando\nsea el momento.",
                "You'll get there when\nthe time is right.",
            ),
            font("Lato", 36.0, SAGE).line(1.3),
        );
        centred(
            d,
            p,
            1620.0,
            l.pick("@TUMARCA", "@YOURBRAND"),
            font("Montserrat", 24.0, SAGE).bold().spaced(400.0),
        );
    });
    d.document()
}

pub(super) fn story_new_month(l: Lang) -> Document {
    const BUTTER: &str = "#F7D98B";
    const CREAM: &str = "#FFF7E0";
    const PAPER: &str = "#FBF8F1";
    const HONEY: &str = "#E9B44C";
    const UMBER: &str = "#7A4E1D";
    let mut d = Doc::new();
    d.page(STORY, pattern("stripes", BUTTER, CREAM), |d, p| {
        veil(d, p, (166.0, 520.0, 780.0, 900.0), "#7A4E1D", 0.18);
        block(d, p, (150.0, 500.0, 780.0, 900.0), PAPER, 10.0);
        veil(d, p, (430.0, 468.0, 220.0, 64.0), HONEY, 0.9);
        Doc::turn_last(p, -3.0);
        for (x, y, side, turn) in [(214.0, 590.0, 76.0, -12.0), (790.0, 1250.0, 88.0, 14.0)] {
            d.star(p, (x, y, side, side), HONEY);
            Doc::turn_last(p, turn);
            Doc::lock_last(p);
        }
        d.text(
            p,
            (150.0, 760.0, 780.0),
            l.pick("LLEGÓ", "HELLO"),
            font("Montserrat", 30.0, "#B98A2E")
                .bold()
                .center()
                .spaced(500.0),
        );
        d.text(
            p,
            (150.0, 800.0, 780.0),
            l.pick("Diciembre", "December"),
            font("Great Vibes", 180.0, UMBER).center().line(1.0),
        );
        d.text(
            p,
            (150.0, 1070.0, 780.0),
            l.pick("Nuevo mes, nuevas metas", "New month, new goals"),
            font("Cormorant Garamond", 48.0, "#6B5A3A")
                .italic()
                .center(),
        );
        d.text(
            p,
            (150.0, 1290.0, 780.0),
            l.pick("@TUMARCA", "@YOURBRAND"),
            font("Montserrat", 22.0, "#B98A2E")
                .bold()
                .center()
                .spaced(400.0),
        );
    });
    d.document()
}
