//! Posts for Facebook and LinkedIn and YouTube thumbnails (spec 133): four of
//! each, with photos and illustrations in place, grounds locked and every
//! text in its own box.

use super::kit::*;
use super::*;

const FB: (f64, f64, &str) = (1200.0, 630.0, "px");
const LI: (f64, f64, &str) = (1200.0, 627.0, "px");
const YT: (f64, f64, &str) = (1280.0, 720.0, "px");

// ------------------------------------------------------------------ Facebook

pub(super) fn fb_pizza_night(l: Lang) -> Document {
    const DARK: &str = "#1E1A17";
    const RED: &str = "#D7352B";
    const GOLD: &str = "#F2C14E";
    let mut d = Doc::new();
    d.page(FB, solid(DARK), |d, p| {
        disc(d, p, (650.0, -60.0, 640.0, 640.0), RED);
        d.image(p, (700.0, 70.0, 500.0), "pizza");
        d.text(
            p,
            (60.0, 54.0, 520.0),
            "Pizzería Forno",
            font("DM Serif Display", 30.0, WHITE),
        );
        d.text(
            p,
            (60.0, 150.0, 560.0),
            l.pick("JUEVES DE", "THURSDAY"),
            font("Montserrat", 26.0, GOLD).bold().spaced(300.0),
        );
        d.text(
            p,
            (56.0, 186.0, 600.0),
            l.pick("PIZZA 2×1", "PIZZA 2-FOR-1"),
            font("Bebas Neue", 140.0, WHITE).line(0.9),
        );
        d.text(
            p,
            (60.0, 356.0, 520.0),
            l.pick(
                "En todas nuestras pizzas medianas,\nde 6 a 10 de la noche.",
                "On every medium pizza,\nfrom 6 to 10 pm.",
            ),
            font("Lato", 24.0, "#EADFD3").line(1.4),
        );
        pill(
            d,
            p,
            (60.0, 480.0, 360.0, 64.0),
            GOLD,
            l.pick("PIDE AL 300 123 4567", "CALL 300 123 4567"),
            font("Montserrat", 20.0, DARK).bold(),
        );
    });
    d.document()
}

pub(super) fn fb_caribbean_trip(l: Lang) -> Document {
    const SAND: &str = "#F4EFE6";
    const SEA: &str = "#12343B";
    const TEAL: &str = "#0E9AA7";
    const CORAL: &str = "#F26B5B";
    let mut d = Doc::new();
    d.page(FB, solid(SAND), |d, p| {
        d.photo(
            p,
            (560.0, 0.0, 640.0, 630.0),
            rect_clip(0.0),
            "travelers",
            (0.0, 0.0),
        );
        slab(
            d,
            p,
            (520.0, 0.0, 160.0, 630.0),
            SAND,
            &[(0.0, 0.0), (1.0, 0.0), (0.25, 1.0), (0.0, 1.0)],
        );
        d.text(
            p,
            (60.0, 60.0, 460.0),
            l.pick("AGENCIA MAREA", "MAREA TRAVEL"),
            font("Montserrat", 18.0, TEAL).bold().spaced(300.0),
        );
        d.text(
            p,
            (56.0, 100.0, 480.0),
            l.pick("Descubre\nel Caribe", "Discover\nthe Caribbean"),
            font("DM Serif Display", 76.0, SEA).line(1.0),
        );
        d.text(
            p,
            (60.0, 300.0, 440.0),
            l.pick(
                "5 días en San Andrés con vuelos,\nhotel frente al mar y desayuno.",
                "5 days in San Andrés with flights,\na seafront hotel and breakfast.",
            ),
            font("Lato", 22.0, SEA).line(1.4),
        );
        disc(d, p, (380.0, 400.0, 170.0, 170.0), CORAL);
        d.text(
            p,
            (380.0, 438.0, 170.0),
            l.pick("desde\n$1.290.000", "from\n$390"),
            font("Montserrat", 22.0, WHITE).bold().center().line(1.2),
        );
        pill(
            d,
            p,
            (60.0, 470.0, 260.0, 60.0),
            TEAL,
            l.pick("Reserva hoy", "Book today"),
            font("Montserrat", 20.0, WHITE).bold(),
        );
        d.icon(p, (60.0, 562.0, 22.0), "world", TEAL);
        d.text(
            p,
            (92.0, 562.0, 400.0),
            "www.agenciamarea.co",
            font("Lato", 18.0, SEA),
        );
    });
    d.document()
}

pub(super) fn fb_ai_workshop(l: Lang) -> Document {
    const NAVY: &str = "#162447";
    const AQUA: &str = "#2EC4B6";
    const LIGHT: &str = "#C9D3EA";
    let mut d = Doc::new();
    d.page(FB, solid(NAVY), |d, p| {
        disc(d, p, (740.0, 70.0, 440.0, 440.0), AQUA);
        d.photo(p, (760.0, 90.0, 400.0, 400.0), round_clip(), "it-man", (0.0, 0.0));
        d.image(p, (1040.0, 400.0, 150.0), "rocket");
        for i in 0..5 {
            for j in 0..3 {
                disc(d, p, (60.0 + f64::from(i) * 18.0, 560.0 + f64::from(j) * 18.0, 6.0, 6.0), AQUA);
            }
        }
        pill(
            d,
            p,
            (60.0, 60.0, 250.0, 44.0),
            AQUA,
            l.pick("TALLER GRATUITO", "FREE WORKSHOP"),
            font("Montserrat", 16.0, NAVY).bold().spaced(150.0),
        );
        d.text(
            p,
            (60.0, 130.0, 640.0),
            l.pick("Inteligencia artificial\npara tu negocio", "Artificial intelligence\nfor your business"),
            font("Poppins", 50.0, WHITE).bold().line(1.0),
        );
        d.text(
            p,
            (60.0, 318.0, 600.0),
            l.pick(
                "Aprende a usar herramientas de IA para vender\nmás y ahorrar tiempo, sin saber programar.",
                "Learn to use AI tools to sell more and save\ntime, with no coding needed.",
            ),
            font("Lato", 21.0, LIGHT).line(1.45),
        );
        contact(
            d,
            p,
            (60.0, 420.0, 600.0),
            &[
                ("calendar", l.pick("Sábado 14 de marzo", "Saturday 14 March")),
                ("clock", l.pick("9:00 a. m. – 12:00 m.", "9 am – 12 pm")),
                ("world", "www.talleresdigitales.co"),
            ],
            (AQUA, font("Lato", 20.0, WHITE)),
            40.0,
        );
    });
    d.document()
}

pub(super) fn fb_mothers_day(l: Lang) -> Document {
    const BLUSH: &str = "#FCE8EC";
    const WINE: &str = "#A4133C";
    const PLUM: &str = "#4A2B3A";
    let mut d = Doc::new();
    d.page(FB, solid(BLUSH), |d, p| {
        disc(d, p, (-120.0, 300.0, 520.0, 520.0), "#F8D3DC");
        d.image(p, (-20.0, 330.0, 260.0), "peony");
        d.image(p, (170.0, 390.0, 230.0), "english-rose");
        d.image(p, (40.0, 120.0, 150.0), "eucalyptus");
        d.text(
            p,
            (430.0, 70.0, 720.0),
            l.pick("Flores para mamá", "Flowers for Mum"),
            font("Great Vibes", 96.0, WINE).center(),
        );
        d.text(
            p,
            (430.0, 210.0, 720.0),
            "-15 %",
            font("Abril Fatface", 130.0, WINE).center(),
        );
        d.text(
            p,
            (430.0, 380.0, 720.0),
            l.pick(
                "En ramos y arreglos hasta el 10 de mayo",
                "On bouquets and arrangements until 10 May",
            ),
            font("Lato", 24.0, PLUM).center(),
        );
        pill(
            d,
            p,
            (640.0, 450.0, 300.0, 60.0),
            WINE,
            l.pick("Pide el tuyo", "Order yours"),
            font("Montserrat", 20.0, WHITE).bold(),
        );
        d.text(
            p,
            (430.0, 545.0, 720.0),
            l.pick(
                "Floristería Pétalo  ·  310 555 0101",
                "Pétalo Florist  ·  310 555 0101",
            ),
            font("Montserrat", 16.0, PLUM).center().spaced(80.0),
        );
    });
    d.document()
}

// ------------------------------------------------------------------ LinkedIn

pub(super) fn li_hiring(l: Lang) -> Document {
    const NAVY: &str = "#0B2545";
    const MINT: &str = "#13C4A3";
    const MIST: &str = "#D7E3F4";
    let mut d = Doc::new();
    d.page(LI, solid(NAVY), |d, p| {
        block(d, p, (740.0, 40.0, 420.0, 547.0), MINT, 28.0);
        d.photo(
            p,
            (760.0, 60.0, 400.0, 547.0),
            rect_clip(24.0),
            "sage-man",
            (0.0, 0.0),
        );
        d.text(
            p,
            (60.0, 56.0, 600.0),
            "NORTE DIGITAL",
            font("Montserrat", 18.0, MINT).bold().spaced(300.0),
        );
        d.text(
            p,
            (56.0, 100.0, 660.0),
            l.pick("¡ESTAMOS\nCONTRATANDO!", "WE ARE\nHIRING!"),
            font("Archivo Black", 64.0, WHITE).line(1.0),
        );
        let mut y = 290.0;
        for role in [
            l.pick("Analista de datos", "Data analyst"),
            l.pick("Diseñador de experiencia (UX)", "UX designer"),
            l.pick("Ejecutivo comercial", "Account executive"),
        ] {
            d.icon(p, (60.0, y + 2.0, 26.0), "circle-check", MINT);
            d.text(p, (100.0, y, 560.0), role, font("Lato", 24.0, WHITE).bold());
            y += 46.0;
        }
        d.text(
            p,
            (60.0, 460.0, 620.0),
            l.pick(
                "Trabajo híbrido en Medellín. Envía tu hoja de vida a:",
                "Hybrid work in Medellín. Send your résumé to:",
            ),
            font("Lato", 19.0, MIST),
        );
        d.icon(p, (60.0, 504.0, 24.0), "mail", MINT);
        d.text(
            p,
            (96.0, 500.0, 560.0),
            "talento@nortedigital.co",
            font("Montserrat", 22.0, WHITE).bold(),
        );
    });
    d.document()
}

pub(super) fn li_year_in_numbers(l: Lang) -> Document {
    const VIOLET: &str = "#5B21B6";
    const LAVENDER: &str = "#EDE7FB";
    const INKY: &str = "#1F1B2E";
    let mut d = Doc::new();
    d.page(LI, solid(WHITE), |d, p| {
        block(d, p, (0.0, 0.0, 14.0, 627.0), VIOLET, 0.0);
        d.image(p, (880.0, 40.0, 280.0), "rocket");
        d.text(
            p,
            (70.0, 56.0, 760.0),
            l.pick("Nuestro año en cifras", "Our year in numbers"),
            font("Poppins", 34.0, INKY).bold(),
        );
        d.text(
            p,
            (66.0, 110.0, 760.0),
            "+120 %",
            font("Poppins", 120.0, VIOLET).bold().line(1.0),
        );
        d.text(
            p,
            (70.0, 270.0, 700.0),
            l.pick(
                "más clientes que el año pasado. ¡Gracias por confiar en nosotros!",
                "more clients than last year. Thank you for your trust!",
            ),
            font("Lato", 22.0, INKY),
        );
        for (i, (icon, figure, caption)) in [
            (
                "users",
                "3.400",
                l.pick("clientes activos", "active clients"),
            ),
            ("world", "12", l.pick("países", "countries")),
            (
                "star",
                "4,9",
                l.pick("calificación media", "average rating"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 70.0 + i as f64 * 290.0;
            block(d, p, (x, 360.0, 270.0, 200.0), LAVENDER, 20.0);
            d.icon(p, (x + 24.0, 384.0, 34.0), icon, VIOLET);
            d.text(
                p,
                (x + 24.0, 430.0, 230.0),
                figure,
                font("Poppins", 44.0, INKY).bold(),
            );
            d.text(
                p,
                (x + 24.0, 500.0, 230.0),
                caption,
                font("Lato", 19.0, INKY),
            );
        }
    });
    d.document()
}

pub(super) fn li_advice_quote(l: Lang) -> Document {
    const LINEN: &str = "#F3EFE7";
    const CORAL: &str = "#E76F51";
    const DEEP: &str = "#264653";
    let mut d = Doc::new();
    d.page(LI, solid(LINEN), |d, p| {
        ground(d, p, (80.0, 80.0, 340.0, 490.0), arch(340.0, 490.0), "#E9C46A");
        d.photo(p, (60.0, 60.0, 340.0, 490.0), (arch(340.0, 490.0), 0.0), "asesora", (0.0, 0.0));
        ornament(d, p, (470.0, 70.0, 80.0), "pieces.quote_round", CORAL);
        d.text(
            p,
            (470.0, 170.0, 660.0),
            l.pick(
                "Ahorrar no es guardar lo que sobra:\nes decidir primero cuánto vale\ntu tranquilidad.",
                "Saving is not keeping what is left:\nit is deciding first what your\npeace of mind is worth.",
            ),
            font("DM Serif Display", 38.0, DEEP).line(1.25),
        );
        block(d, p, (470.0, 420.0, 70.0, 4.0), CORAL, 2.0);
        d.text(p, (470.0, 440.0, 660.0), "Juliana Torres", font("Montserrat", 24.0, DEEP).bold());
        d.text(
            p,
            (470.0, 476.0, 660.0),
            l.pick("Asesora financiera  ·  #FinanzasPersonales", "Financial adviser  ·  #PersonalFinance"),
            font("Lato", 19.0, CORAL),
        );
    });
    d.document()
}

pub(super) fn li_summit_speaker(l: Lang) -> Document {
    const NIGHT: &str = "#111827";
    const AMBER: &str = "#F59E0B";
    const GREY: &str = "#9CA3AF";
    let mut d = Doc::new();
    d.page(LI, solid(NIGHT), |d, p| {
        slab(
            d,
            p,
            (700.0, 0.0, 500.0, 627.0),
            "#1F2937",
            &[(0.3, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        disc(d, p, (800.0, 110.0, 340.0, 340.0), AMBER);
        d.photo(
            p,
            (815.0, 125.0, 310.0, 310.0),
            round_clip(),
            "administrador",
            (0.0, 0.0),
        );
        d.text(
            p,
            (60.0, 60.0, 620.0),
            l.pick("CUMBRE DE INNOVACIÓN 2026", "INNOVATION SUMMIT 2026"),
            font("Montserrat", 18.0, AMBER).bold().spaced(250.0),
        );
        d.text(
            p,
            (56.0, 110.0, 640.0),
            l.pick(
                "Liderar equipos\nen tiempos de IA",
                "Leading teams\nin the age of AI",
            ),
            font("Poppins", 52.0, WHITE).bold().line(1.0),
        );
        d.text(
            p,
            (60.0, 300.0, 620.0),
            l.pick("Conferencia de", "A talk by"),
            font("Lato", 20.0, GREY),
        );
        d.text(
            p,
            (60.0, 328.0, 620.0),
            "Andrés Castillo",
            font("Poppins", 30.0, WHITE).bold(),
        );
        contact(
            d,
            p,
            (60.0, 395.0, 600.0),
            &[
                (
                    "calendar",
                    l.pick(
                        "Jueves 23 de abril  ·  10:00 a. m.",
                        "Thursday 23 April  ·  10 am",
                    ),
                ),
                (
                    "map-pin",
                    l.pick(
                        "Centro de Convenciones, Bogotá",
                        "Convention Centre, Bogotá",
                    ),
                ),
            ],
            (AMBER, font("Lato", 20.0, WHITE)),
            40.0,
        );
        pill(
            d,
            p,
            (60.0, 505.0, 260.0, 60.0),
            AMBER,
            l.pick("Regístrate gratis", "Register for free"),
            font("Montserrat", 19.0, NIGHT).bold(),
        );
        d.text(
            p,
            (860.0, 470.0, 260.0),
            l.pick("PONENTE", "SPEAKER"),
            font("Montserrat", 16.0, AMBER)
                .bold()
                .center()
                .spaced(300.0),
        );
    });
    d.document()
}

// ------------------------------------------------------------------- YouTube

pub(super) fn yt_roast_chicken(l: Lang) -> Document {
    const SUN: &str = "#FFB703";
    const COAL: &str = "#1D1D1D";
    const RED: &str = "#D62828";
    let mut d = Doc::new();
    d.page(YT, solid(SUN), |d, p| {
        disc(d, p, (560.0, 40.0, 760.0, 760.0), "#FB8500");
        d.image(p, (560.0, 150.0, 700.0), "roast-chicken");
        let big = font("Anton", 150.0, COAL).line(1.0);
        d.text(p, (60.0, 30.0, 620.0), l.pick("POLLO", "ROAST"), big);
        d.text(p, (60.0, 200.0, 620.0), l.pick("ASADO", "CHICKEN"), big);
        block(d, p, (60.0, 440.0, 470.0, 90.0), RED, 10.0);
        Doc::turn_last(p, -4.0);
        d.text(
            p,
            (60.0, 458.0, 470.0),
            l.pick("¡JUGOSO Y DORADO!", "JUICY & GOLDEN!"),
            font("Anton", 50.0, WHITE).center(),
        );
        Doc::turn_last(p, -4.0);
        d.photo(
            p,
            (70.0, 560.0, 140.0, 140.0),
            round_clip(),
            "chef-man",
            (0.0, 0.0),
        );
        Doc::outline_last(p, WHITE, 5.0);
        d.text(
            p,
            (230.0, 600.0, 400.0),
            l.pick("Receta fácil · 1 hora", "Easy recipe · 1 hour"),
            font("Montserrat", 26.0, COAL).bold(),
        );
    });
    d.document()
}

pub(super) fn yt_colombia_vlog(l: Lang) -> Document {
    const YELLOW: &str = "#FFD60A";
    let mut d = Doc::new();
    d.page(YT, solid("#0B1D26"), |d, p| {
        d.photo(
            p,
            (0.0, 0.0, 1280.0, 720.0),
            rect_clip(0.0),
            "friends",
            (0.0, 0.0),
        );
        veil(d, p, (0.0, 450.0, 1280.0, 270.0), "#000000", 0.55);
        pill(
            d,
            p,
            (50.0, 40.0, 150.0, 56.0),
            YELLOW,
            "VLOG",
            font("Anton", 30.0, "#111111"),
        );
        d.text(
            p,
            (50.0, 470.0, 1180.0),
            l.pick("COLOMBIA EN 7 DÍAS", "COLOMBIA IN 7 DAYS"),
            font("Anton", 104.0, WHITE).line(1.0),
        );
        d.text(
            p,
            (54.0, 640.0, 1180.0),
            l.pick(
                "Montañas, café y mar con amigos",
                "Mountains, coffee and the sea with friends",
            ),
            font("Montserrat", 32.0, YELLOW).bold(),
        );
    });
    d.document()
}

pub(super) fn yt_excel_tutorial(l: Lang) -> Document {
    const GREEN: &str = "#0F5132";
    const LIME: &str = "#B7F171";
    let mut d = Doc::new();
    d.page(YT, solid(GREEN), |d, p| {
        d.photo(
            p,
            (780.0, 0.0, 500.0, 720.0),
            rect_clip(0.0),
            "marketing",
            (0.0, 0.0),
        );
        slab(
            d,
            p,
            (700.0, 0.0, 160.0, 720.0),
            GREEN,
            &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)],
        );
        d.icon(p, (60.0, 60.0, 80.0), "table", LIME);
        d.text(
            p,
            (60.0, 170.0, 700.0),
            l.pick("APRENDE\nEXCEL", "LEARN\nEXCEL"),
            font("Archivo Black", 120.0, WHITE).line(0.95),
        );
        block(d, p, (60.0, 470.0, 560.0, 100.0), LIME, 14.0);
        d.text(
            p,
            (60.0, 486.0, 560.0),
            l.pick("EN 10 MINUTOS", "IN 10 MINUTES"),
            font("Archivo Black", 54.0, GREEN).center(),
        );
        d.text(
            p,
            (64.0, 610.0, 640.0),
            l.pick("Fórmulas, tablas y gráficos", "Formulas, tables and charts"),
            font("Montserrat", 30.0, WHITE).bold(),
        );
    });
    d.document()
}

pub(super) fn yt_workout(l: Lang) -> Document {
    const BLACK: &str = "#0D0D0D";
    const NEON: &str = "#39FF88";
    let mut d = Doc::new();
    d.page(YT, solid(BLACK), |d, p| {
        disc(d, p, (700.0, 80.0, 560.0, 560.0), "#1C1C1C");
        d.image(p, (720.0, 100.0, 520.0), "fitness");
        let big = font("Anton", 130.0, WHITE).line(1.0);
        d.text(p, (60.0, 40.0, 680.0), l.pick("RUTINA", "15-MINUTE"), big);
        d.text(p, (60.0, 200.0, 680.0), l.pick("DE 15 MIN", "WORKOUT"), big);
        pill(
            d,
            p,
            (60.0, 430.0, 380.0, 80.0),
            NEON,
            l.pick("SIN EQUIPO", "NO EQUIPMENT"),
            font("Anton", 40.0, BLACK),
        );
        d.text(
            p,
            (64.0, 540.0, 640.0),
            l.pick(
                "Cuerpo completo · Para principiantes",
                "Full body · For beginners",
            ),
            font("Montserrat", 30.0, NEON).bold(),
        );
        d.icon(p, (64.0, 610.0, 50.0), "bolt", NEON);
    });
    d.document()
}
