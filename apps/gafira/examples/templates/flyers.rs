//! A4 flyers (spec 133): a grill, a pizzeria, a florist and a café, each
//! with illustrations of the Gafira packages, its menu or services and its
//! contact.

use super::kit::*;
use super::*;

const A4: (f64, f64, &str) = (210.0, 297.0, "mm");
const W: f64 = 210.0 * MM;
const H: f64 = 297.0 * MM;

/// A line of a menu: its name on the left and its price on the right, with
/// a dotted rule between them.
fn menu_line(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    (name, price): (&str, &str),
    (f, rule): (Font, &str),
) {
    d.text(p, (x, y, w * 0.7), name, f);
    d.text(p, (x + w * 0.7, y, w * 0.3), price, f.right().bold());
    block(d, p, (x, y + f.size * 1.6, w, 1.0), rule, 0.0);
}

pub(super) fn flyer_grill(l: Lang) -> Document {
    const WINE: &str = "#7A1C1C";
    const GOLD: &str = "#FFD166";
    const CREAM: &str = "#FFF4DD";
    let mut d = Doc::new();
    d.page(A4, solid(WINE), |d, p| {
        disc(d, p, (W / 2.0 - 330.0, 210.0, 660.0, 660.0), "#962424");
        ornament(d, p, (40.0, 40.0, 40.0), "pieces.star4", GOLD);
        ornament(d, p, (W - 80.0, 120.0, 30.0), "pieces.star4", GOLD);
        d.text(
            p,
            (40.0, 50.0, W - 80.0),
            l.pick("ASADERO", "GRILL HOUSE"),
            font("Montserrat", 22.0, GOLD).bold().center().spaced(500.0),
        );
        d.text(
            p,
            (40.0, 86.0, W - 80.0),
            "El Brasero",
            font("Shrikhand", 76.0, CREAM).center(),
        );
        d.image(p, (110.0, 250.0, 580.0), "roast-chicken");
        disc(d, p, (W - 240.0, 230.0, 200.0, 200.0), GOLD);
        d.text(
            p,
            (W - 240.0, 274.0, 200.0),
            l.pick("COMBO\n$32.900", "COMBO\n$14.90"),
            font("Anton", 40.0, WINE).center().line(1.05),
        );
        d.text(
            p,
            (40.0, 742.0, W - 80.0),
            l.pick(
                "Pollo entero asado al carbón, papas criollas y gaseosa",
                "A whole charcoal-roasted chicken, potatoes and a soft drink",
            ),
            font("Lato", 20.0, CREAM).center(),
        );
        let col = (W - 140.0) / 2.0;
        let f = font("Lato", 18.0, CREAM);
        for (i, item) in [
            (l.pick("Medio pollo", "Half chicken"), "$17.900"),
            (l.pick("Cuarto de pollo", "Quarter chicken"), "$9.900"),
            (l.pick("Alitas BBQ (8)", "BBQ wings (8)"), "$15.500"),
            (l.pick("Arepa con queso", "Arepa with cheese"), "$4.500"),
            (l.pick("Ensalada fresca", "Fresh salad"), "$6.000"),
            (l.pick("Limonada natural", "Fresh lemonade"), "$5.500"),
        ]
        .into_iter()
        .enumerate()
        {
            let (cx, cy) = (
                50.0 + (i % 2) as f64 * (col + 40.0),
                812.0 + (i / 2) as f64 * 48.0,
            );
            menu_line(d, p, (cx, cy, col), item, (f, "#A64040"));
        }
        block(d, p, (0.0, H - 120.0, W, 120.0), GOLD, 0.0);
        d.icon(p, (70.0, H - 82.0, 40.0), "truck", WINE);
        d.text(
            p,
            (130.0, H - 92.0, W - 200.0),
            l.pick("DOMICILIOS GRATIS", "FREE DELIVERY"),
            font("Anton", 34.0, WINE),
        );
        d.text(
            p,
            (130.0, H - 50.0, W - 200.0),
            l.pick(
                "300 222 1111  ·  Cra. 45 # 12-30  ·  11 a. m. a 9 p. m.",
                "300 222 1111  ·  45th Ave #12-30  ·  11 am to 9 pm",
            ),
            font("Lato", 18.0, WINE).bold(),
        );
    });
    d.document()
}

pub(super) fn flyer_pizzeria(l: Lang) -> Document {
    const CREAM: &str = "#FAF3E7";
    const TOMATO: &str = "#B5341F";
    const BASIL: &str = "#3F6B3A";
    const COCOA: &str = "#3B2A20";
    let mut d = Doc::new();
    d.page(A4, solid(CREAM), |d, p| {
        disc(d, p, (W - 400.0, -140.0, 540.0, 540.0), "#F2E2C9");
        d.image(p, (W - 380.0, -40.0, 420.0), "pizza");
        d.text(
            p,
            (60.0, 70.0, 420.0),
            "Pizzería",
            font("Great Vibes", 58.0, BASIL),
        );
        d.text(
            p,
            (56.0, 130.0, 440.0),
            "NONNA",
            font("DM Serif Display", 104.0, TOMATO).line(1.0),
        );
        d.text(
            p,
            (60.0, 270.0, 380.0),
            l.pick("Horno de leña desde 1998", "Wood-fired since 1998"),
            font("Lato", 20.0, COCOA).italic(),
        );
        block(d, p, (60.0, 360.0, W - 120.0, 3.0), TOMATO, 0.0);
        d.text(
            p,
            (60.0, 380.0, W - 120.0),
            l.pick("NUESTRO MENÚ", "OUR MENU"),
            font("Montserrat", 22.0, TOMATO).bold().spaced(400.0),
        );
        let f = font("Lato", 20.0, COCOA);
        let mut y = 430.0;
        for (name, detail, price) in [
            (
                "Margarita",
                l.pick(
                    "Tomate, mozzarella y albahaca",
                    "Tomato, mozzarella and basil",
                ),
                "$28.000",
            ),
            (
                "Pepperoni",
                l.pick("Doble pepperoni y orégano", "Double pepperoni and oregano"),
                "$32.000",
            ),
            (
                "Cuatro quesos",
                l.pick(
                    "Mozzarella, azul, parmesano y provolone",
                    "Mozzarella, blue, parmesan, provolone",
                ),
                "$34.000",
            ),
            (
                "Hawaiana",
                l.pick("Jamón, piña y queso", "Ham, pineapple and cheese"),
                "$30.000",
            ),
            (
                "Vegetariana",
                l.pick(
                    "Champiñones, pimentón y aceitunas",
                    "Mushrooms, peppers and olives",
                ),
                "$29.000",
            ),
        ] {
            menu_line(
                d,
                p,
                (60.0, y, W - 120.0),
                (name, price),
                (f.bold(), "#E3D5BE"),
            );
            d.text(
                p,
                (60.0, y + 36.0, W - 300.0),
                detail,
                font("Lato", 16.0, BASIL).italic(),
            );
            y += 78.0;
        }
        d.image(p, (-20.0, H - 250.0, 270.0), "pizza-slices");
        pill(
            d,
            p,
            (330.0, H - 210.0, 400.0, 64.0),
            TOMATO,
            l.pick("PEDIDOS: 310 777 8899", "ORDERS: 310 777 8899"),
            font("Montserrat", 22.0, WHITE).bold(),
        );
        d.text(
            p,
            (330.0, H - 128.0, 400.0),
            l.pick(
                "Calle 10 # 5-21  ·  Martes a domingo",
                "10th St #5-21  ·  Tuesday to Sunday",
            ),
            font("Lato", 17.0, COCOA).center(),
        );
    });
    d.document()
}

pub(super) fn flyer_florist(l: Lang) -> Document {
    const IVORY: &str = "#F7F2EC";
    const WINE: &str = "#7D2E46";
    const SAGE: &str = "#7A8F6B";
    const INK: &str = "#3A2E33";
    let mut d = Doc::new();
    d.page(A4, solid(IVORY), |d, p| {
        ground(d, p, (W / 2.0 - 250.0, 70.0, 500.0, 600.0), arch(500.0, 600.0), "#EFE3DA");
        d.image(p, (W / 2.0 - 240.0, 140.0, 300.0), "peony");
        d.image(p, (W / 2.0 - 10.0, 200.0, 250.0), "english-rose");
        d.image(p, (W / 2.0 - 150.0, 330.0, 220.0), "rose");
        d.image(p, (W / 2.0 + 60.0, 390.0, 180.0), "sunflower");
        d.image(p, (W / 2.0 - 260.0, 380.0, 150.0), "eucalyptus");
        d.text(p, (40.0, 700.0, W - 80.0), l.pick("Floristería", "Florist"), font("Great Vibes", 60.0, SAGE).center());
        d.text(
            p,
            (40.0, 770.0, W - 80.0),
            "LA PRIMAVERA",
            font("Cormorant Garamond", 56.0, WINE).bold().center().spaced(200.0),
        );
        block(d, p, (W / 2.0 - 40.0, 856.0, 80.0, 2.0), WINE, 0.0);
        d.text(
            p,
            (80.0, 880.0, W - 160.0),
            l.pick(
                "Ramos  ·  Arreglos para eventos  ·  Bodas  ·  Plantas  ·  Domicilios",
                "Bouquets  ·  Event arrangements  ·  Weddings  ·  Plants  ·  Delivery",
            ),
            font("Lato", 18.0, INK).center(),
        );
        d.text(
            p,
            (80.0, 930.0, W - 160.0),
            l.pick(
                "Flores frescas cada mañana, elegidas una a una\npara que cada detalle diga lo que sientes.",
                "Fresh flowers every morning, chosen one by one\nso every detail says what you feel.",
            ),
            font("Cormorant Garamond", 22.0, INK).italic().center().line(1.3),
        );
        let row = H - 80.0;
        for (i, (icon, text)) in [
            ("phone", "315 220 4040"),
            ("map-pin", l.pick("Av. Jardín 18-44", "18-44 Garden Ave")),
            ("world", "floreslaprimavera.co"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 70.0 + i as f64 * 230.0;
            d.icon(p, (x, row, 20.0), icon, WINE);
            d.text(p, (x + 30.0, row, 200.0), text, font("Lato", 16.0, INK));
        }
    });
    d.document()
}

pub(super) fn flyer_cafe(l: Lang) -> Document {
    const ROAST: &str = "#3B2A20";
    const LATTE: &str = "#E8D5B9";
    const CARAMEL: &str = "#C98B4B";
    let mut d = Doc::new();
    d.page(A4, solid(ROAST), |d, p| {
        disc(d, p, (W / 2.0 - 230.0, 230.0, 460.0, 460.0), "#4A3529");
        d.image(p, (W / 2.0 - 200.0, 260.0, 400.0), "coffee");
        d.text(
            p,
            (40.0, 60.0, W - 80.0),
            l.pick("Café del", "The Neighbourhood"),
            font("Pacifico", 48.0, LATTE).center(),
        );
        d.text(
            p,
            (40.0, 130.0, W - 80.0),
            l.pick("BARRIO", "CAFÉ"),
            font("Bebas Neue", 96.0, CARAMEL).center().spaced(150.0),
        );
        let col = (W - 140.0) / 2.0;
        let f = font("Lato", 19.0, LATTE);
        d.text(
            p,
            (50.0, 740.0, col),
            l.pick("CAFÉS", "COFFEE"),
            font("Montserrat", 20.0, CARAMEL).bold().spaced(300.0),
        );
        d.text(
            p,
            (90.0 + col, 740.0, col),
            l.pick("PARA COMER", "TO EAT"),
            font("Montserrat", 20.0, CARAMEL).bold().spaced(300.0),
        );
        for (i, item) in [
            ("Espresso", "$4.000"),
            ("Capuchino", "$6.500"),
            ("Latte", "$7.000"),
            ("Mocca", "$8.000"),
        ]
        .into_iter()
        .enumerate()
        {
            menu_line(
                d,
                p,
                (50.0, 786.0 + i as f64 * 46.0, col),
                item,
                (f, "#5C4536"),
            );
        }
        for (i, item) in [
            (l.pick("Pan de bono", "Cheese bread"), "$3.000"),
            (l.pick("Croissant", "Croissant"), "$5.500"),
            (l.pick("Torta de zanahoria", "Carrot cake"), "$7.500"),
            (l.pick("Sándwich", "Sandwich"), "$12.000"),
        ]
        .into_iter()
        .enumerate()
        {
            menu_line(
                d,
                p,
                (90.0 + col, 786.0 + i as f64 * 46.0, col),
                item,
                (f, "#5C4536"),
            );
        }
        block(d, p, (50.0, H - 110.0, W - 100.0, 1.5), CARAMEL, 0.0);
        d.icon(p, (50.0, H - 80.0, 22.0), "clock", CARAMEL);
        d.text(
            p,
            (82.0, H - 82.0, 330.0),
            l.pick(
                "Lunes a sábado · 7 a. m. – 8 p. m.",
                "Monday to Saturday · 7 am – 8 pm",
            ),
            font("Lato", 17.0, LATTE),
        );
        d.icon(p, (430.0, H - 80.0, 22.0), "map-pin", CARAMEL);
        d.text(
            p,
            (462.0, H - 82.0, 300.0),
            l.pick("Calle de la Loma 7", "7 Hill Street"),
            font("Lato", 17.0, LATTE),
        );
    });
    d.document()
}
