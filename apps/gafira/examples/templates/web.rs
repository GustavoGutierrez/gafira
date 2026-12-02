//! Email headers and web banners (spec 133): four of each, wide and short,
//! with an illustration or a photo at one side and the message at the other.

use super::kit::*;
use super::*;

const MAIL: (f64, f64, &str) = (600.0, 200.0, "px");
const BANNER: (f64, f64, &str) = (1200.0, 300.0, "px");

// ------------------------------------------------------------- email headers

pub(super) fn mail_coffee_news(l: Lang) -> Document {
    const LATTE: &str = "#F3E9DC";
    const ROAST: &str = "#5A3E2B";
    const CARAMEL: &str = "#C98B4B";
    let mut d = Doc::new();
    d.page(MAIL, solid(LATTE), |d, p| {
        disc(d, p, (410.0, -40.0, 240.0, 240.0), "#EAD8C2");
        d.image(p, (430.0, 14.0, 170.0), "coffee");
        block(d, p, (30.0, 40.0, 4.0, 120.0), CARAMEL, 2.0);
        d.text(
            p,
            (50.0, 40.0, 360.0),
            l.pick("BOLETÍN · DICIEMBRE", "NEWSLETTER · DECEMBER"),
            font("Montserrat", 11.0, CARAMEL).bold().spaced(250.0),
        );
        d.text(
            p,
            (50.0, 62.0, 370.0),
            l.pick("Lo nuevo de la casa", "New in the house"),
            font("DM Serif Display", 34.0, ROAST),
        );
        d.text(
            p,
            (50.0, 116.0, 360.0),
            l.pick(
                "Recetas, temporada y un descuento solo para ti",
                "Recipes, the season and a discount just for you",
            ),
            font("Lato", 14.0, ROAST),
        );
    });
    d.document()
}

pub(super) fn mail_year_end_sale(l: Lang) -> Document {
    const RED: &str = "#E63946";
    const CREAM: &str = "#FFF1E6";
    const YELLOW: &str = "#FFD166";
    let mut d = Doc::new();
    d.page(MAIL, solid(RED), |d, p| {
        d.burst(p, (440.0, 20.0, 160.0, 160.0), YELLOW, 14, 0.4);
        Doc::lock_last(p);
        d.text(
            p,
            (440.0, 66.0, 160.0),
            "-30 %",
            font("Anton", 40.0, RED).center(),
        );
        d.icon(p, (30.0, 36.0, 28.0), "shopping-cart", CREAM);
        d.text(
            p,
            (30.0, 70.0, 400.0),
            l.pick("REBAJAS DE FIN DE AÑO", "YEAR-END SALE"),
            font("Bebas Neue", 52.0, WHITE),
        );
        d.text(
            p,
            (32.0, 130.0, 400.0),
            l.pick(
                "Solo este fin de semana · Envío gratis",
                "This weekend only · Free shipping",
            ),
            font("Montserrat", 14.0, CREAM).bold(),
        );
    });
    d.document()
}

pub(super) fn mail_graduation(l: Lang) -> Document {
    const NAVY: &str = "#1D3557";
    const GOLD: &str = "#E9C46A";
    const SKY: &str = "#A8DADC";
    let mut d = Doc::new();
    d.page(MAIL, solid(NAVY), |d, p| {
        disc(d, p, (-30.0, 10.0, 200.0, 200.0), "#264670");
        d.image(p, (10.0, 30.0, 150.0), "graduation");
        d.text(
            p,
            (190.0, 34.0, 380.0),
            l.pick("ESTÁS INVITADO", "YOU ARE INVITED"),
            font("Montserrat", 11.0, GOLD).bold().spaced(300.0),
        );
        d.text(
            p,
            (190.0, 56.0, 390.0),
            l.pick("Ceremonia de grado 2026", "Graduation ceremony 2026"),
            font("DM Serif Display", 30.0, WHITE),
        );
        contact(
            d,
            p,
            (190.0, 110.0, 390.0),
            &[
                (
                    "calendar",
                    l.pick("Viernes 12 de junio · 4:00 p. m.", "Friday 12 June · 4 pm"),
                ),
                ("map-pin", l.pick("Auditorio principal", "Main auditorium")),
            ],
            (GOLD, font("Lato", 13.0, SKY)),
            26.0,
        );
    });
    d.document()
}

pub(super) fn mail_welcome(l: Lang) -> Document {
    const MINT: &str = "#E9F5F2";
    const TEAL: &str = "#16796F";
    const INK: &str = "#1E2B2A";
    let mut d = Doc::new();
    d.page(MAIL, solid(MINT), |d, p| {
        disc(d, p, (22.0, 22.0, 156.0, 156.0), TEAL);
        d.photo(
            p,
            (30.0, 30.0, 140.0, 140.0),
            round_clip(),
            "disenadora",
            (0.0, 0.125),
        );
        ornament(d, p, (540.0, 20.0, 40.0), "pieces.asterisk_round", TEAL);
        d.text(
            p,
            (200.0, 46.0, 370.0),
            l.pick("¡Bienvenida a la comunidad!", "Welcome to the community!"),
            font("Poppins", 22.0, INK).bold(),
        );
        d.text(
            p,
            (200.0, 92.0, 370.0),
            l.pick(
                "Gracias por unirte. Cada semana te\nenviaremos ideas, guías y novedades.",
                "Thank you for joining. Every week we will\nsend you ideas, guides and news.",
            ),
            font("Lato", 14.0, INK).line(1.4),
        );
    });
    d.document()
}

// --------------------------------------------------------------- web banners

pub(super) fn banner_caribbean(l: Lang) -> Document {
    const TEAL: &str = "#0E7C86";
    const SAND: &str = "#FFE8C2";
    let mut d = Doc::new();
    d.page(BANNER, solid(TEAL), |d, p| {
        d.photo(
            p,
            (700.0, 0.0, 500.0, 300.0),
            rect_clip(0.0),
            "couple",
            (0.0, 0.0),
        );
        slab(
            d,
            p,
            (660.0, 0.0, 120.0, 300.0),
            TEAL,
            &[(0.0, 0.0), (1.0, 0.0), (0.35, 1.0), (0.0, 1.0)],
        );
        d.image(p, (40.0, 70.0, 150.0), "travel-globe");
        d.text(
            p,
            (220.0, 56.0, 460.0),
            l.pick("Escápate al Caribe", "Escape to the Caribbean"),
            font("Poppins", 46.0, WHITE).bold(),
        );
        d.text(
            p,
            (222.0, 128.0, 440.0),
            l.pick(
                "Paquetes con vuelo y hotel desde $990.000",
                "Flight and hotel packages from $299",
            ),
            font("Lato", 20.0, SAND),
        );
        pill(
            d,
            p,
            (222.0, 190.0, 200.0, 52.0),
            SAND,
            l.pick("Ver planes", "See plans"),
            font("Montserrat", 18.0, TEAL).bold(),
        );
    });
    d.document()
}

pub(super) fn banner_delivery(l: Lang) -> Document {
    const YELLOW: &str = "#FFC93C";
    const COAL: &str = "#222222";
    const RED: &str = "#E63946";
    let mut d = Doc::new();
    d.page(BANNER, solid(YELLOW), |d, p| {
        disc(d, p, (-40.0, -40.0, 360.0, 360.0), "#FFB703");
        d.image(p, (20.0, 30.0, 260.0), "pizza");
        disc(d, p, (900.0, -20.0, 340.0, 340.0), "#FFB703");
        d.image(p, (930.0, 50.0, 250.0), "burger");
        d.icon(p, (330.0, 50.0, 40.0), "truck", RED);
        d.text(
            p,
            (330.0, 96.0, 560.0),
            l.pick("DOMICILIOS EN 30 MIN", "DELIVERY IN 30 MIN"),
            font("Archivo Black", 40.0, COAL),
        );
        d.text(
            p,
            (332.0, 156.0, 560.0),
            l.pick(
                "Pizza · Hamburguesas · Pollo asado",
                "Pizza · Burgers · Roast chicken",
            ),
            font("Montserrat", 20.0, COAL).bold(),
        );
        pill(
            d,
            p,
            (332.0, 210.0, 220.0, 52.0),
            RED,
            l.pick("Pide ahora", "Order now"),
            font("Montserrat", 18.0, WHITE).bold(),
        );
    });
    d.document()
}

pub(super) fn banner_florist(l: Lang) -> Document {
    const BLUSH: &str = "#FBEFF2";
    const WINE: &str = "#A4133C";
    const PLUM: &str = "#4A2B3A";
    let mut d = Doc::new();
    d.page(BANNER, solid(BLUSH), |d, p| {
        d.image(p, (-10.0, 60.0, 120.0), "eucalyptus");
        d.image(p, (60.0, 30.0, 240.0), "peony");
        d.image(p, (900.0, 20.0, 180.0), "orchids");
        d.image(p, (1010.0, 120.0, 170.0), "rose");
        d.text(
            p,
            (300.0, 40.0, 600.0),
            l.pick("Ramos que dicen te quiero", "Bouquets that say I love you"),
            font("Great Vibes", 58.0, WINE).center(),
        );
        d.text(
            p,
            (300.0, 140.0, 600.0),
            l.pick(
                "Entrega el mismo día en toda la ciudad",
                "Same-day delivery across the city",
            ),
            font("Lato", 20.0, PLUM).center(),
        );
        pill(
            d,
            p,
            (500.0, 200.0, 200.0, 52.0),
            WINE,
            l.pick("Comprar", "Shop now"),
            font("Montserrat", 18.0, WHITE).bold(),
        );
    });
    d.document()
}

pub(super) fn banner_course(l: Lang) -> Document {
    const NAVY: &str = "#14213D";
    const ORANGE: &str = "#FCA311";
    const LIGHT: &str = "#E5E5E5";
    let mut d = Doc::new();
    d.page(BANNER, solid(NAVY), |d, p| {
        disc(d, p, (900.0, -60.0, 360.0, 360.0), "#1C2E54");
        d.image(p, (940.0, 20.0, 260.0), "rocket");
        pill(
            d,
            p,
            (60.0, 40.0, 240.0, 38.0),
            ORANGE,
            l.pick("INSCRIPCIONES ABIERTAS", "ENROLMENT OPEN"),
            font("Montserrat", 13.0, NAVY).bold(),
        );
        d.text(
            p,
            (60.0, 96.0, 820.0),
            l.pick("Curso de marketing digital", "Digital marketing course"),
            font("Montserrat", 44.0, WHITE).bold(),
        );
        d.text(
            p,
            (62.0, 160.0, 800.0),
            l.pick(
                "8 semanas · 100 % en línea · Certificado incluido",
                "8 weeks · 100% online · Certificate included",
            ),
            font("Lato", 20.0, LIGHT),
        );
        pill(
            d,
            p,
            (62.0, 216.0, 200.0, 50.0),
            ORANGE,
            l.pick("Inscríbete", "Enrol now"),
            font("Montserrat", 17.0, NAVY).bold(),
        );
    });
    d.document()
}
