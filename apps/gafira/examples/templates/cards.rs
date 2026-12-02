//! Business cards (spec 133): twelve designs of 85 × 55 mm, each with its
//! grounds locked, its contact lines with icons of the panel, and one idea:
//! a monogram, a band, a photo, stripes, a wave or a frame.

use super::kit::*;
use super::*;

const CARD: (f64, f64, &str) = (85.0, 55.0, "mm");
const W: f64 = 85.0 * MM;
const H: f64 = 55.0 * MM;

/// Lines of contact with small icons, `step` apart.
fn lines(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    items: &[(&str, &str)],
    (icon, f): (&str, Font),
) {
    contact(d, p, (x, y, w), items, (icon, f), f.size + 9.0);
}

/// Contact lines whose icon sits in a small disc of `fill`.
fn disc_lines(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    items: &[(&str, &str)],
    (fill, icon, f): (&str, &str, Font),
) {
    let step = f.size + 11.0;
    for (i, (name, text)) in items.iter().enumerate() {
        let cy = y + i as f64 * step;
        let r = f.size + 6.0;
        disc(d, p, (x, cy - 3.0, r, r), fill);
        d.icon_at(p, (x + r / 2.0, cy - 3.0 + r / 2.0, r - 7.0), name, icon);
        d.text(p, (x + r + 6.0, cy, w - r - 6.0), text, f);
    }
}

pub(super) fn card_monogram(l: Lang) -> Document {
    const GRAPHITE: &str = "#2B2D42";
    const TEAL: &str = "#2EC4B6";
    let mut d = Doc::new();
    d.page(CARD, solid(GRAPHITE), |d, p| {
        slab(
            d,
            p,
            (W - 120.0, 0.0, 120.0, 90.0),
            TEAL,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
        );
        d.frame(p, (W - 92.0, 40.0, 56.0, 56.0), WHITE, 5.0, 0.0);
        Doc::turn_last(p, 45.0);
        Doc::lock_last(p);
        d.text(
            p,
            (W - 120.0, 108.0, 110.0),
            "MR",
            font("DM Serif Display", 40.0, WHITE).center(),
        );
        d.text(
            p,
            (W - 120.0, 160.0, 110.0),
            l.pick("ASESORÍA", "ADVISORY"),
            font("Montserrat", 9.0, WHITE).center().spaced(250.0),
        );
        d.text(
            p,
            (22.0, 24.0, 190.0),
            l.pick("Asesora", "Adviser"),
            font("Montserrat", 17.0, TEAL).bold(),
        );
        d.text(
            p,
            (22.0, 48.0, 190.0),
            "Mariana Ruiz",
            font("Lato", 12.0, WHITE),
        );
        let label = font("Lato", 10.0, WHITE).bold();
        let value = font("Lato", 10.0, WHITE);
        d.text(p, (22.0, 86.0, 190.0), l.pick("Teléfono", "Phone"), label);
        d.text(p, (22.0, 101.0, 190.0), "(316) 212 3456", value);
        d.text(p, (22.0, 126.0, 190.0), l.pick("Correo", "Email"), label);
        d.text(p, (22.0, 141.0, 190.0), "mariana@asesoria.co", value);
    });
    d.document()
}

pub(super) fn card_architect(l: Lang) -> Document {
    const NIGHT: &str = "#1F2430";
    const SLATE: &str = "#3A4152";
    const AMBER: &str = "#F2B134";
    let mut d = Doc::new();
    d.page(CARD, solid(NIGHT), |d, p| {
        block(d, p, (W - 26.0, 0.0, 26.0, H), AMBER, 0.0);
        ground(
            d,
            p,
            (W - 150.0, 40.0, 130.0, 130.0),
            json!("ellipse"),
            SLATE,
        );
        d.icon(p, (W - 118.0, 70.0, 70.0), "building-skyscraper", AMBER);
        d.text(
            p,
            (20.0, 22.0, 200.0),
            "Francisco Andrade",
            font("Montserrat", 15.0, WHITE).bold(),
        );
        d.text(
            p,
            (20.0, 44.0, 200.0),
            l.pick("Arquitecto", "Architect"),
            font("Lato", 12.0, "#B8BFCC"),
        );
        block(d, p, (20.0, 70.0, 40.0, 2.0), AMBER, 1.0);
        disc_lines(
            d,
            p,
            (20.0, 92.0, 190.0),
            &[
                ("phone", "(55) 1234 5678"),
                ("mail", "francisco@estudio.co"),
                (
                    "map-pin",
                    l.pick("Calle 72 # 10-34, Bogotá", "72nd St #10-34, Bogotá"),
                ),
            ],
            (SLATE, AMBER, font("Lato", 9.5, WHITE)),
        );
    });
    d.document()
}

pub(super) fn card_barber(l: Lang) -> Document {
    const BLACK: &str = "#0E0E0E";
    const GOLD: &str = "#C9A55C";
    let mut d = Doc::new();
    d.page(CARD, solid(BLACK), |d, p| {
        d.icon(p, (20.0, 18.0, 34.0), "scissors", GOLD);
        Doc::lock_last(p);
        d.icon(p, (W - 54.0, H - 52.0, 34.0), "scissors", GOLD);
        Doc::lock_last(p);
        d.frame(p, (12.0, 12.0, W - 24.0, H - 24.0), GOLD, 1.0, 0.0);
        Doc::lock_last(p);
        d.text(
            p,
            (20.0, 62.0, W - 40.0),
            l.pick("BARBERÍA\nDEL CENTRO", "DOWNTOWN\nBARBERSHOP"),
            font("Cormorant Garamond", 24.0, GOLD)
                .bold()
                .center()
                .spaced(150.0)
                .line(1.0),
        );
        d.text(
            p,
            (20.0, 132.0, W - 40.0),
            l.pick(
                "Tu barbería de confianza · 320 444 5566",
                "Your trusted barber · 320 444 5566",
            ),
            font("Lato", 9.0, WHITE).center(),
        );
    });
    d.document()
}

pub(super) fn card_realtor(l: Lang) -> Document {
    const RED: &str = "#C0392B";
    const GREY: &str = "#D9D9D9";
    const INK: &str = "#222831";
    let mut d = Doc::new();
    d.page(CARD, solid(WHITE), |d, p| {
        let wave = |lift: f64| {
            json!({ "path": { "commands": [
                { "move_to": [0.0, lift] },
                { "cubic_to": [[0.35, 1.0], [0.6, -0.1], [1.0, 0.25]] },
                { "line_to": [1.0, 1.0] },
                { "line_to": [0.0, 1.0] },
                "close"
            ] } })
        };
        ground(d, p, (0.0, H - 64.0, W, 64.0), wave(0.2), GREY);
        ground(d, p, (0.0, H - 52.0, W, 52.0), wave(0.45), RED);
        d.icon(p, (54.0, 30.0, 34.0), "home", RED);
        d.text(
            p,
            (14.0, 72.0, 120.0),
            "Lisandro\nPérez",
            font("DM Serif Display", 17.0, INK).center().line(1.0),
        );
        d.text(
            p,
            (14.0, 116.0, 120.0),
            l.pick("Agente inmobiliario", "Real estate agent"),
            font("Lato", 9.0, INK).center(),
        );
        disc_lines(
            d,
            p,
            (148.0, 22.0, 165.0),
            &[
                ("phone", "(55) 1234 5678"),
                ("mail", "lisandro@casas.co"),
                ("world", "www.casas.co"),
                ("map-pin", l.pick("Cra. 9 # 81-10", "9th Ave #81-10")),
            ],
            (RED, WHITE, font("Lato", 9.0, INK)),
        );
    });
    d.document()
}

pub(super) fn card_construction(l: Lang) -> Document {
    const ASH: &str = "#3D3D3D";
    const YELLOW: &str = "#F4C430";
    const BLACK: &str = "#151515";
    let mut d = Doc::new();
    d.page(CARD, solid(ASH), |d, p| {
        block(d, p, (0.0, 0.0, 34.0, H), BLACK, 0.0);
        let mut y = -34.0;
        while y < H {
            slab(
                d,
                p,
                (0.0, y, 34.0, 34.0),
                YELLOW,
                &[(0.0, 0.5), (1.0, 0.0), (1.0, 0.5), (0.0, 1.0)],
            );
            y += 34.0;
        }
        d.text(
            p,
            (56.0, 66.0, W - 76.0),
            l.pick("CONSTRUCTORA\nPLATAFORMA S.A.", "PLATAFORMA\nBUILDERS INC."),
            font("Bebas Neue", 28.0, YELLOW).spaced(120.0).line(1.0),
        );
        d.text(
            p,
            (56.0, 140.0, W - 76.0),
            l.pick(
                "CONSTRUIMOS ESTRUCTURAS DESDE 1978",
                "BUILDING STRUCTURES SINCE 1978",
            ),
            font("Montserrat", 7.5, YELLOW).spaced(200.0),
        );
        d.icon(p, (W - 44.0, 18.0, 24.0), "hammer", YELLOW);
    });
    d.document()
}

pub(super) fn card_circuit(l: Lang) -> Document {
    const COBALT: &str = "#0A2A66";
    const CYAN: &str = "#6FD3FF";
    let mut d = Doc::new();
    d.page(CARD, solid(COBALT), |d, p| {
        for (i, (x, y, w)) in [
            (200.0, 120.0, 100.0),
            (230.0, 140.0, 70.0),
            (180.0, 160.0, 120.0),
            (250.0, 180.0, 50.0),
        ]
        .into_iter()
        .enumerate()
        {
            block(d, p, (x, y, w, 1.5), CYAN, 0.0);
            disc(d, p, (x - 4.0, y - 3.0, 7.0, 7.0), CYAN);
            if i % 2 == 0 {
                block(d, p, (x + w - 1.5, y - 30.0, 1.5, 30.0), CYAN, 0.0);
            }
        }
        block(d, p, (14.0, 14.0, 70.0, 1.5), CYAN, 0.0);
        block(d, p, (14.0, 14.0, 1.5, 40.0), CYAN, 0.0);
        d.text(
            p,
            (20.0, 34.0, W - 40.0),
            "CARLA RODRÍGUEZ",
            font("Michroma", 13.0, WHITE).center().spaced(80.0),
        );
        d.text(
            p,
            (20.0, 56.0, W - 40.0),
            l.pick("Asesora técnica", "Technical adviser"),
            font("Lato", 11.0, CYAN).italic().center(),
        );
        let f = font("Michroma", 7.5, WHITE).line(1.5);
        d.text(
            p,
            (20.0, 96.0, 180.0),
            "(55) 1234-5678\ncarla@soporte.tech\nwww.soporte.tech",
            f,
        );
    });
    d.document()
}

pub(super) fn card_skincare(l: Lang) -> Document {
    const BLUSH: &str = "#F7D6DE";
    const ROSE: &str = "#C9758C";
    const INK: &str = "#5A4650";
    let mut d = Doc::new();
    d.page(CARD, solid(WHITE), |d, p| {
        block(d, p, (120.0, 0.0, W - 120.0, H), "#FDF1F4", 0.0);
        ornament(d, p, (W - 80.0, 70.0, 120.0), "pieces.leaf", "#F6DCE3");
        block(d, p, (0.0, H - 34.0, W, 34.0), BLUSH, 0.0);
        ornament(d, p, (40.0, 26.0, 48.0), "pieces.leaf", ROSE);
        d.text(
            p,
            (8.0, 76.0, 112.0),
            "Aurora",
            font("Great Vibes", 30.0, INK).center(),
        );
        d.text(
            p,
            (8.0, 118.0, 112.0),
            "SKIN CARE",
            font("Montserrat", 7.5, INK).center().spaced(400.0),
        );
        lines(
            d,
            p,
            (140.0, 28.0, 170.0),
            &[
                ("phone", "(55) 1234 5678"),
                ("mail", "hola@aurora.co"),
                ("world", "www.aurora.co"),
            ],
            (ROSE, font("Lato", 9.5, INK)),
        );
        d.text(
            p,
            (10.0, H - 25.0, W - 20.0),
            l.pick(
                "Calle Rosal 123 · Barrio Jardín · Cali",
                "123 Rosal St · Garden District · Cali",
            ),
            font("Lato", 8.5, INK).center(),
        );
    });
    d.document()
}

pub(super) fn card_marketing(l: Lang) -> Document {
    const NAVY: &str = "#0D2C6C";
    const BLUE: &str = "#3D8BFD";
    const INK: &str = "#1B2333";
    let mut d = Doc::new();
    d.page(CARD, solid(WHITE), |d, p| {
        slab(
            d,
            p,
            (0.0, 0.0, 110.0, H),
            NAVY,
            &[(0.0, 0.0), (0.55, 0.0), (1.0, 0.5), (0.55, 1.0), (0.0, 1.0)],
        );
        slab(
            d,
            p,
            (40.0, 0.0, 90.0, H),
            BLUE,
            &[
                (0.0, 0.0),
                (0.25, 0.0),
                (0.75, 0.5),
                (0.25, 1.0),
                (0.0, 1.0),
            ],
        );
        d.text(
            p,
            (126.0, 26.0, 180.0),
            "Pedro Fernández",
            font("Montserrat", 15.0, INK).bold(),
        );
        d.text(
            p,
            (126.0, 48.0, 180.0),
            l.pick("Asesor de marketing digital", "Digital marketing adviser"),
            font("Lato", 10.0, INK),
        );
        lines(
            d,
            p,
            (126.0, 84.0, 180.0),
            &[
                ("phone", "(55) 1234 5678"),
                ("mail", "pedro@marketing.co"),
                (
                    "map-pin",
                    l.pick("Av. 68 # 22-10, Bogotá", "68th Ave #22-10, Bogotá"),
                ),
            ],
            (BLUE, font("Lato", 9.5, INK)),
        );
    });
    d.document()
}

pub(super) fn card_brush(l: Lang) -> Document {
    const VIOLET: &str = "#5B6CF0";
    const YELLOW: &str = "#FFE15A";
    const BLACK: &str = "#111111";
    let mut d = Doc::new();
    d.page(CARD, solid(VIOLET), |d, p| {
        ornament(d, p, (10.0, -60.0, 330.0), "pieces.brush_2", YELLOW);
        Doc::turn_last(p, 60.0);
        d.text(
            p,
            (10.0, 62.0, W - 20.0),
            "LUCÍA\nVARGAS",
            font("Archivo Black", 30.0, BLACK)
                .center()
                .spaced(120.0)
                .line(1.0),
        );
        d.text(
            p,
            (10.0, 150.0, W - 20.0),
            l.pick(
                "ILUSTRADORA · WWW.LUCIAVARGAS.ART",
                "ILLUSTRATOR · WWW.LUCIAVARGAS.ART",
            ),
            font("Montserrat", 7.5, BLACK).center().spaced(250.0),
        );
    });
    d.document()
}

pub(super) fn card_executive(l: Lang) -> Document {
    const BLACK: &str = "#1C1C1C";
    const YELLOW: &str = "#FFC300";
    const INK: &str = "#222222";
    let mut d = Doc::new();
    d.page(CARD, solid(WHITE), |d, p| {
        slab(
            d,
            p,
            (W - 170.0, 0.0, 170.0, 26.0),
            BLACK,
            &[(0.12, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        slab(
            d,
            p,
            (W - 200.0, 0.0, 60.0, 26.0),
            YELLOW,
            &[(0.4, 0.0), (1.0, 0.0), (0.6, 1.0), (0.0, 1.0)],
        );
        slab(
            d,
            p,
            (0.0, H - 24.0, 180.0, 24.0),
            BLACK,
            &[(0.0, 0.0), (0.9, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        block(d, p, (W - 26.0, 96.0, 16.0, 70.0), YELLOW, 2.0);
        disc(d, p, (16.0, 38.0, 36.0, 36.0), YELLOW);
        d.icon_at(p, (34.0, 56.0, 20.0), "building", BLACK);
        d.text(
            p,
            (60.0, 38.0, 250.0),
            l.pick("LIC. JULIÁN ALONSO", "JULIÁN ALONSO, MBA"),
            font("Montserrat", 14.0, INK).bold(),
        );
        d.text(
            p,
            (60.0, 58.0, 250.0),
            l.pick("DIRECTOR EJECUTIVO", "CHIEF EXECUTIVE"),
            font("Montserrat", 9.0, INK).bold().spaced(100.0),
        );
        let f = font("Lato", 10.0, INK).right();
        for (i, (icon, text)) in [
            ("mail", "julian@empresa.co"),
            ("phone", "(55) 1234 5678"),
            ("world", "www.empresa.co"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 100.0 + i as f64 * 22.0;
            d.text(p, (100.0, y, W - 140.0), text, f);
            // Centred across the strip, which runs from W - 26 to W - 10.
            d.icon_at(p, (W - 18.0, y + 5.5, 9.0), icon, BLACK);
        }
        for i in 0..4 {
            for j in 0..2 {
                disc(
                    d,
                    p,
                    (
                        20.0 + f64::from(i) * 12.0,
                        120.0 + f64::from(j) * 12.0,
                        4.0,
                        4.0,
                    ),
                    INK,
                );
            }
        }
    });
    d.document()
}

pub(super) fn card_framed_monogram(l: Lang) -> Document {
    const IVORY: &str = "#FBF8F1";
    const INK: &str = "#2E2E2E";
    let mut d = Doc::new();
    d.page(CARD, solid(IVORY), |d, p| {
        d.frame(p, (12.0, 12.0, W - 24.0, H - 24.0), INK, 1.0, 0.0);
        Doc::lock_last(p);
        d.text(
            p,
            (26.0, 24.0, 60.0),
            "A",
            font("Cormorant Garamond", 54.0, INK),
        );
        d.text(
            p,
            (46.0, 50.0, 60.0),
            "G",
            font("Cormorant Garamond", 54.0, INK),
        );
        d.text(
            p,
            (100.0, 34.0, 200.0),
            "Adriana Gómez",
            font("Montserrat", 15.0, INK).spaced(60.0),
        );
        block(d, p, (100.0, 58.0, 190.0, 1.0), INK, 0.0);
        d.text(
            p,
            (100.0, 64.0, 200.0),
            l.pick("ASESORA DE IMAGEN", "IMAGE CONSULTANT"),
            font("Montserrat", 8.5, INK).spaced(200.0),
        );
        d.text(
            p,
            (100.0, 120.0, 196.0),
            "(55) 1234 5678\nadriana@imagen.co\nwww.imagen.co",
            font("Montserrat", 9.0, INK).right().line(1.6).spaced(60.0),
        );
    });
    d.document()
}

pub(super) fn card_portrait(l: Lang) -> Document {
    const NAVY: &str = "#1B1F5E";
    const INK: &str = "#1B1F3B";
    let mut d = Doc::new();
    d.page(CARD, solid(WHITE), |d, p| {
        slab(
            d,
            p,
            (W - 110.0, 0.0, 110.0, H),
            NAVY,
            &[(0.45, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        disc(d, p, (W - 130.0, 36.0, 136.0, 136.0), WHITE);
        d.photo(
            p,
            (W - 124.0, 42.0, 124.0, 124.0),
            round_clip(),
            "marketing",
            (0.0, 0.0),
        );
        d.text(
            p,
            (18.0, 30.0, 180.0),
            "Daniela Rivas",
            font("Montserrat", 16.0, INK).bold(),
        );
        d.text(
            p,
            (18.0, 52.0, 180.0),
            l.pick("Asesora de marketing", "Marketing adviser"),
            font("Lato", 10.0, INK).bold(),
        );
        lines(
            d,
            p,
            (18.0, 90.0, 170.0),
            &[
                ("phone", "(55) 1234 5678"),
                ("mail", "daniela@marca.co"),
                (
                    "map-pin",
                    l.pick("Cl. 50 # 30-12, Medellín", "50th St #30-12, Medellín"),
                ),
            ],
            (NAVY, font("Lato", 9.0, INK)),
        );
    });
    d.document()
}
