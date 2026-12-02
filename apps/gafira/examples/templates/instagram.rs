//! Square Instagram posts (spec 134): the twelve designs of 1080 × 1080
//! redrawn with photos, illustrations of the Gafira packages and icons of the
//! panel, grounds locked and every text in its own box.

use super::kit::*;
use super::*;

const SQ: (f64, f64, &str) = (1080.0, 1080.0, "px");
const S: f64 = 1080.0;

pub(super) fn ig_cafe(l: Lang) -> Document {
    const ROAST: &str = "#3B2A20";
    const LATTE: &str = "#F3E3CC";
    const CARAMEL: &str = "#D19A5B";
    let mut d = Doc::new();
    d.page(SQ, solid(ROAST), |d, p| {
        disc(d, p, (500.0, 120.0, 640.0, 640.0), "#4A3529");
        d.image(p, (540.0, 170.0, 540.0), "coffee");
        d.text(p, (80.0, 90.0, 520.0), l.pick("Café de", "The Corner"), font("Pacifico", 64.0, LATTE));
        d.text(p, (80.0, 180.0, 520.0), l.pick("BARRIO", "CAFÉ"), font("Bebas Neue", 150.0, CARAMEL).spaced(80.0).line(1.0));
        pill(d, p, (80.0, 380.0, 400.0, 56.0), CARAMEL, l.pick("NUEVA CARTA DE OTOÑO", "NEW AUTUMN MENU"), font("Montserrat", 20.0, ROAST).bold());
        d.text(
            p,
            (80.0, 480.0, 460.0),
            l.pick(
                "•  Latte de especias\n•  Pan de calabaza\n•  Torta de zanahoria\n•  Chocolate caliente",
                "•  Spiced latte\n•  Pumpkin bread\n•  Carrot cake\n•  Hot chocolate",
            ),
            font("Lato", 30.0, LATTE).line(1.6),
        );
        block(d, p, (80.0, 880.0, S - 160.0, 2.0), "#5C4536", 0.0);
        d.icon(p, (80.0, 916.0, 30.0), "clock", CARAMEL);
        d.text(p, (124.0, 912.0, 400.0), l.pick("7 a. m. – 8 p. m.", "7 am – 8 pm"), font("Lato", 26.0, LATTE));
        d.icon(p, (560.0, 916.0, 30.0), "map-pin", CARAMEL);
        d.text(p, (604.0, 912.0, 400.0), l.pick("Calle de la Loma 7", "7 Hill Street"), font("Lato", 26.0, LATTE));
    });
    d.document()
}

pub(super) fn ig_tips_carousel(l: Lang) -> Document {
    const VIOLET: &str = "#3D2C8D";
    const PINK: &str = "#FF5D8F";
    const LILAC: &str = "#E3DBFF";
    let mut d = Doc::new();
    d.page(SQ, solid(VIOLET), |d, p| {
        disc(d, p, (760.0, -120.0, 460.0, 460.0), "#4A39A3");
        disc(d, p, (80.0, 80.0, 150.0, 150.0), PINK);
        d.text(
            p,
            (80.0, 104.0, 150.0),
            "3",
            font("Poppins", 80.0, WHITE).bold().center(),
        );
        d.text(
            p,
            (80.0, 290.0, 900.0),
            l.pick(
                "consejos para elegir\ncolores que funcionan",
                "tips for choosing\ncolours that work",
            ),
            font("Poppins", 66.0, WHITE).bold().line(1.05),
        );
        for (i, color) in ["#FF5D8F", "#FFC857", "#2EC4B6", "#F7F7FF"]
            .into_iter()
            .enumerate()
        {
            disc(d, p, (80.0 + i as f64 * 130.0, 560.0, 110.0, 110.0), color);
        }
        d.text(
            p,
            (80.0, 720.0, 900.0),
            l.pick(
                "Contraste, armonía y un color protagonista.",
                "Contrast, harmony and one leading colour.",
            ),
            font("Lato", 32.0, LILAC),
        );
        d.icon(p, (80.0, 940.0, 40.0), "palette", PINK);
        d.text(
            p,
            (136.0, 942.0, 400.0),
            "@tumarca",
            font("Montserrat", 26.0, LILAC).bold(),
        );
        pill(
            d,
            p,
            (760.0, 924.0, 240.0, 70.0),
            PINK,
            l.pick("Desliza  →", "Swipe  →"),
            font("Montserrat", 26.0, WHITE).bold(),
        );
    });
    d.document()
}

pub(super) fn ig_tip_of_the_day(l: Lang) -> Document {
    const NAVY: &str = "#0F2541";
    const ORANGE: &str = "#F39237";
    const PAPER: &str = "#F5F7FB";
    let mut d = Doc::new();
    d.page(SQ, solid(PAPER), |d, p| {
        block(d, p, (0.0, 0.0, S, 180.0), NAVY, 0.0);
        d.icon(p, (80.0, 62.0, 56.0), "bulb", ORANGE);
        d.text(
            p,
            (160.0, 64.0, 700.0),
            l.pick("CONSEJO DEL DÍA", "TIP OF THE DAY"),
            font("Montserrat", 40.0, WHITE).bold().spaced(150.0),
        );
        d.text(
            p,
            (80.0, 250.0, 400.0),
            "#07",
            font("Poppins", 140.0, ORANGE).bold().line(1.0),
        );
        d.text(
            p,
            (80.0, 450.0, 900.0),
            l.pick(
                "Deja respirar tu diseño:\nel espacio vacío también\ncomunica.",
                "Let your design breathe:\nempty space speaks\ntoo.",
            ),
            font("Poppins", 58.0, NAVY).bold().line(1.15),
        );
        block(d, p, (80.0, 760.0, 120.0, 8.0), ORANGE, 4.0);
        disc(d, p, (76.0, 846.0, 148.0, 148.0), ORANGE);
        d.photo(
            p,
            (82.0, 852.0, 136.0, 136.0),
            round_clip(),
            "disenadora",
            (0.0, 0.125),
        );
        d.text(
            p,
            (250.0, 876.0, 600.0),
            "Camila Rojas",
            font("Montserrat", 32.0, NAVY).bold(),
        );
        d.text(
            p,
            (250.0, 922.0, 600.0),
            l.pick("Diseñadora · @tumarca", "Designer · @yourbrand"),
            font("Lato", 26.0, NAVY),
        );
    });
    d.document()
}

pub(super) fn ig_before_after(l: Lang) -> Document {
    const SAND: &str = "#EFEBE4";
    const INK: &str = "#1F1F1F";
    const GOLD: &str = "#C9A55C";
    let mut d = Doc::new();
    d.page(SQ, solid(SAND), |d, p| {
        d.text(
            p,
            (60.0, 60.0, S - 120.0),
            l.pick("ANTES Y DESPUÉS", "BEFORE & AFTER"),
            font("Anton", 84.0, INK).center(),
        );
        d.text(
            p,
            (60.0, 180.0, S - 120.0),
            l.pick(
                "Suelta tus dos fotos en los marcos",
                "Drop your two photos in the frames",
            ),
            font("Lato", 30.0, INK).center(),
        );
        let (w, h) = ((S - 150.0) / 2.0, 640.0);
        d.photo(
            p,
            (60.0, 260.0, w, h),
            rect_clip(20.0),
            "travelers",
            (0.0, 0.0),
        );
        d.photo(
            p,
            (90.0 + w, 260.0, w, h),
            rect_clip(20.0),
            "couple",
            (0.0, 0.0),
        );
        pill(
            d,
            p,
            (90.0, 830.0, 170.0, 50.0),
            INK,
            l.pick("ANTES", "BEFORE"),
            font("Montserrat", 20.0, WHITE).bold(),
        );
        pill(
            d,
            p,
            (S - 270.0, 830.0, 180.0, 50.0),
            GOLD,
            l.pick("DESPUÉS", "AFTER"),
            font("Montserrat", 20.0, INK).bold(),
        );
        d.text(
            p,
            (60.0, 950.0, S - 120.0),
            "@tumarca",
            font("Montserrat", 28.0, INK).bold().center(),
        );
    });
    d.document()
}

pub(super) fn ig_new_product(l: Lang) -> Document {
    const BLUSH: &str = "#FBE9EC";
    const WINE: &str = "#8E2A4A";
    const SAGE: &str = "#6E8B6A";
    let mut d = Doc::new();
    d.page(SQ, solid(BLUSH), |d, p| {
        ground(
            d,
            p,
            (300.0, 150.0, 480.0, 600.0),
            arch(480.0, 600.0),
            "#F6D3DB",
        );
        d.image(p, (230.0, 300.0, 140.0), "eucalyptus");
        d.image(p, (330.0, 260.0, 300.0), "peony");
        d.image(p, (520.0, 330.0, 260.0), "english-rose");
        d.image(p, (430.0, 470.0, 220.0), "rose");
        d.burst(p, (790.0, 110.0, 200.0, 200.0), WINE, 14, 0.42);
        Doc::lock_last(p);
        d.text(
            p,
            (790.0, 168.0, 200.0),
            "$85.000",
            font("Montserrat", 30.0, WHITE).bold().center(),
        );
        pill(
            d,
            p,
            (80.0, 80.0, 200.0, 56.0),
            SAGE,
            l.pick("NUEVO", "NEW"),
            font("Montserrat", 24.0, WHITE).bold(),
        );
        d.text(
            p,
            (60.0, 790.0, S - 120.0),
            l.pick("Ramo Primavera", "Spring Bouquet"),
            font("DM Serif Display", 84.0, WINE).center(),
        );
        d.text(
            p,
            (60.0, 910.0, S - 120.0),
            l.pick(
                "Peonías, rosas y eucalipto · Entrega el mismo día",
                "Peonies, roses and eucalyptus · Same-day delivery",
            ),
            font("Lato", 30.0, WINE).center(),
        );
    });
    d.document()
}

pub(super) fn ig_bold_quote(l: Lang) -> Document {
    const CORAL: &str = "#FF5E5B";
    const NIGHT: &str = "#1B1B3A";
    let mut d = Doc::new();
    d.page(SQ, solid(CORAL), |d, p| {
        ornament(d, p, (80.0, 80.0, 150.0), "pieces.quote_heavy", NIGHT);
        d.text(
            p,
            (80.0, 290.0, 920.0),
            l.pick(
                "HECHO\nES MEJOR\nQUE PERFECTO",
                "DONE\nIS BETTER\nTHAN PERFECT",
            ),
            font("Archivo Black", 110.0, WHITE).line(1.0),
        );
        disc(d, p, (76.0, 846.0, 148.0, 148.0), NIGHT);
        d.photo(
            p,
            (82.0, 852.0, 136.0, 136.0),
            round_clip(),
            "administrador",
            (0.0, 0.0),
        );
        d.text(
            p,
            (250.0, 876.0, 700.0),
            "Andrés Castillo",
            font("Montserrat", 32.0, NIGHT).bold(),
        );
        d.text(
            p,
            (250.0, 922.0, 700.0),
            "@tumarca",
            font("Lato", 26.0, NIGHT),
        );
    });
    d.document()
}

pub(super) fn ig_live_event(l: Lang) -> Document {
    const PLUM: &str = "#231942";
    const PINK: &str = "#FF5D8F";
    const LILAC: &str = "#C9B8FF";
    let mut d = Doc::new();
    d.page(SQ, solid(PLUM), |d, p| {
        disc(d, p, (600.0, 80.0, 420.0, 420.0), PINK);
        d.photo(
            p,
            (615.0, 95.0, 390.0, 390.0),
            round_clip(),
            "psicologa",
            (0.0, 0.0),
        );
        pill(
            d,
            p,
            (80.0, 90.0, 200.0, 56.0),
            PINK,
            l.pick("● EN VIVO", "● LIVE"),
            font("Montserrat", 24.0, WHITE).bold(),
        );
        d.text(
            p,
            (80.0, 560.0, 920.0),
            l.pick(
                "Charla: cómo cuidar\ntu bienestar en el trabajo",
                "Talk: looking after\nyour wellbeing at work",
            ),
            font("Poppins", 56.0, WHITE).bold().line(1.0),
        );
        d.text(
            p,
            (80.0, 752.0, 900.0),
            l.pick(
                "con Valentina Gómez, psicóloga",
                "with Valentina Gómez, psychologist",
            ),
            font("Lato", 30.0, LILAC),
        );
        for (i, (icon, top, bottom)) in [
            ("calendar", l.pick("JUEVES", "THURSDAY"), "18"),
            ("clock", l.pick("HORA", "TIME"), "19:00"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 80.0 + i as f64 * 300.0;
            block(d, p, (x, 840.0, 270.0, 160.0), "#3A2E6B", 20.0);
            d.icon(p, (x + 24.0, 866.0, 30.0), icon, PINK);
            d.text(
                p,
                (x + 70.0, 868.0, 180.0),
                top,
                font("Montserrat", 20.0, LILAC).bold().spaced(150.0),
            );
            d.text(
                p,
                (x + 24.0, 912.0, 230.0),
                bottom,
                font("Poppins", 52.0, WHITE).bold(),
            );
        }
    });
    d.document()
}

pub(super) fn ig_recipe(l: Lang) -> Document {
    const CREAM: &str = "#FFF6E9";
    const GREEN: &str = "#3F7D20";
    const BROWN: &str = "#5B3A29";
    let mut d = Doc::new();
    d.page(SQ, solid(CREAM), |d, p| {
        disc(d, p, (480.0, -40.0, 660.0, 660.0), "#E7F2D9");
        d.image(p, (520.0, 60.0, 540.0), "avocado-toast");
        d.text(
            p,
            (80.0, 80.0, 460.0),
            l.pick("RECETA", "RECIPE"),
            font("Montserrat", 26.0, GREEN).bold().spaced(400.0),
        );
        d.text(
            p,
            (80.0, 130.0, 460.0),
            l.pick("Tostadas\nde aguacate", "Avocado\ntoast"),
            font("DM Serif Display", 66.0, BROWN).line(1.0),
        );
        contact(
            d,
            p,
            (80.0, 350.0, 420.0),
            &[
                ("clock", l.pick("10 minutos", "10 minutes")),
                ("users", l.pick("2 personas", "Serves 2")),
            ],
            (GREEN, font("Lato", 28.0, BROWN)),
            50.0,
        );
        block(d, p, (60.0, 620.0, S - 120.0, 380.0), WHITE, 30.0);
        d.text(
            p,
            (110.0, 660.0, 600.0),
            l.pick("Ingredientes", "Ingredients"),
            font("DM Serif Display", 44.0, GREEN),
        );
        let mut y = 740.0;
        for item in [
            l.pick("2 rebanadas de pan", "2 slices of bread"),
            l.pick("1 aguacate maduro", "1 ripe avocado"),
            l.pick("Limón, sal y pimienta", "Lime, salt and pepper"),
            l.pick("Tomates cherry", "Cherry tomatoes"),
        ] {
            d.icon(p, (110.0, y + 2.0, 30.0), "circle-check", GREEN);
            d.text(p, (156.0, y, 800.0), item, font("Lato", 30.0, BROWN));
            y += 56.0;
        }
    });
    d.document()
}

pub(super) fn ig_flash_sale(l: Lang) -> Document {
    const YELLOW: &str = "#FFC72C";
    const MAGENTA: &str = "#D81E5B";
    const INK: &str = "#1E1E24";
    let mut d = Doc::new();
    d.page(SQ, solid(YELLOW), |d, p| {
        d.burst(p, (300.0, 240.0, 560.0, 560.0), MAGENTA, 18, 0.42);
        Doc::lock_last(p);
        d.image(p, (680.0, 640.0, 360.0), "gift-bags");
        d.icon(p, (80.0, 80.0, 60.0), "bolt", MAGENTA);
        d.text(
            p,
            (160.0, 84.0, 800.0),
            l.pick("OFERTA RELÁMPAGO", "FLASH SALE"),
            font("Anton", 64.0, INK),
        );
        d.text(
            p,
            (300.0, 360.0, 560.0),
            l.pick("SOLO HOY", "TODAY ONLY"),
            font("Montserrat", 30.0, WHITE)
                .bold()
                .center()
                .spaced(200.0),
        );
        d.text(
            p,
            (300.0, 400.0, 560.0),
            "-40%",
            font("Anton", 150.0, WHITE).center(),
        );
        d.text(
            p,
            (300.0, 650.0, 560.0),
            l.pick("en toda la tienda", "storewide"),
            font("Lato", 32.0, WHITE).center(),
        );
        pill(
            d,
            p,
            (80.0, 900.0, 520.0, 90.0),
            INK,
            l.pick("Código: FLASH40", "Code: FLASH40"),
            font("Montserrat", 34.0, YELLOW).bold(),
        );
    });
    d.document()
}

pub(super) fn ig_testimonial(l: Lang) -> Document {
    const SKY: &str = "#E8F1FA";
    const NAVY: &str = "#14315C";
    const GOLD: &str = "#F2A541";
    let mut d = Doc::new();
    d.page(SQ, solid(SKY), |d, p| {
        block(d, p, (80.0, 200.0, S - 160.0, 760.0), WHITE, 40.0);
        disc(d, p, (S / 2.0 - 130.0, 70.0, 260.0, 260.0), GOLD);
        d.photo(
            p,
            (S / 2.0 - 120.0, 80.0, 240.0, 240.0),
            round_clip(),
            "asesora",
            (0.0, 0.0),
        );
        for i in 0..5 {
            d.icon(
                p,
                (S / 2.0 - 150.0 + f64::from(i) * 62.0, 370.0, 46.0),
                "star",
                GOLD,
            );
        }
        d.text(
            p,
            (140.0, 460.0, S - 280.0),
            l.pick(
                "«Me encantó el resultado. Rápido,\ncercano y con mucho gusto\npor el detalle.»",
                "“I loved the result. Fast,\nfriendly and with a great eye\nfor detail.”",
            ),
            font("DM Serif Display", 46.0, NAVY).center().line(1.25),
        );
        block(d, p, (S / 2.0 - 40.0, 760.0, 80.0, 4.0), GOLD, 2.0);
        d.text(
            p,
            (140.0, 790.0, S - 280.0),
            "Juliana Torres",
            font("Montserrat", 32.0, NAVY).bold().center(),
        );
        d.text(
            p,
            (140.0, 836.0, S - 280.0),
            l.pick("Clienta feliz", "Happy client"),
            font("Lato", 26.0, NAVY).center(),
        );
    });
    d.document()
}

pub(super) fn ig_opening_hours(l: Lang) -> Document {
    const WINE: &str = "#5E0B15";
    const CREAM: &str = "#FFF1DC";
    const GOLD: &str = "#F2B134";
    let mut d = Doc::new();
    d.page(SQ, solid(WINE), |d, p| {
        disc(d, p, (700.0, -80.0, 460.0, 460.0), "#741A26");
        d.image(p, (740.0, 30.0, 300.0), "pizza");
        d.icon(p, (80.0, 96.0, 56.0), "clock", GOLD);
        d.text(
            p,
            (80.0, 170.0, 640.0),
            l.pick("HORARIO", "OPENING HOURS"),
            font("Bebas Neue", 120.0, CREAM).line(1.0),
        );
        d.text(
            p,
            (80.0, 300.0, 640.0),
            "Pizzería Nonna",
            font("Great Vibes", 54.0, GOLD),
        );
        let mut y = 470.0;
        for (day, hours) in [
            (
                l.pick("Lunes a viernes", "Monday to Friday"),
                "12:00 – 22:00",
            ),
            (l.pick("Sábado", "Saturday"), "12:00 – 23:30"),
            (l.pick("Domingo", "Sunday"), "13:00 – 21:00"),
        ] {
            block(d, p, (80.0, y, S - 160.0, 110.0), "#741A26", 20.0);
            d.text(p, (120.0, y + 34.0, 500.0), day, font("Lato", 34.0, CREAM));
            d.text(
                p,
                (560.0, y + 32.0, 400.0),
                hours,
                font("Montserrat", 36.0, GOLD).bold().right(),
            );
            y += 134.0;
        }
        d.icon(p, (80.0, 932.0, 32.0), "map-pin", GOLD);
        d.text(
            p,
            (126.0, 930.0, 800.0),
            l.pick(
                "Calle 10 # 5-21  ·  Te esperamos",
                "10th St #5-21  ·  See you soon",
            ),
            font("Lato", 28.0, CREAM),
        );
    });
    d.document()
}

pub(super) fn ig_podcast(l: Lang) -> Document {
    const ORANGE: &str = "#FF8C42";
    const NIGHT: &str = "#26203D";
    const CREAM: &str = "#FFF3E6";
    let mut d = Doc::new();
    d.page(SQ, solid(ORANGE), |d, p| {
        block(d, p, (0.0, 700.0, S, 380.0), NIGHT, 0.0);
        disc(d, p, (600.0, 120.0, 420.0, 420.0), NIGHT);
        d.photo(
            p,
            (618.0, 138.0, 384.0, 384.0),
            round_clip(),
            "sage-man",
            (0.0, 0.0),
        );
        disc(d, p, (890.0, 440.0, 120.0, 120.0), CREAM);
        d.icon_at(p, (950.0, 500.0, 60.0), "microphone", NIGHT);
        d.text(
            p,
            (80.0, 110.0, 520.0),
            "PODCAST",
            font("Montserrat", 28.0, NIGHT).bold().spaced(400.0),
        );
        d.text(
            p,
            (80.0, 160.0, 520.0),
            l.pick("Ideas\nque suman", "Ideas\nthat add up"),
            font("Archivo Black", 96.0, NIGHT).line(1.0),
        );
        d.text(
            p,
            (80.0, 760.0, 900.0),
            l.pick("EPISODIO 12", "EPISODE 12"),
            font("Montserrat", 26.0, ORANGE).bold().spaced(300.0),
        );
        d.text(
            p,
            (80.0, 810.0, 920.0),
            l.pick(
                "Cómo emprender sin complicarte",
                "How to start a business without fuss",
            ),
            font("Poppins", 50.0, CREAM).bold(),
        );
        d.icon(p, (80.0, 936.0, 34.0), "player-play", ORANGE);
        d.text(
            p,
            (128.0, 936.0, 800.0),
            l.pick(
                "Disponible en todas las plataformas",
                "Available on every platform",
            ),
            font("Lato", 28.0, CREAM),
        );
    });
    d.document()
}
