//! Analysis, comparisons, stages and lessons (spec 153): boards, circles
//! and bands.

use kurbo::BezPath;

use super::sheet::{Area, At, BOTTOM, LEFT, Look, NONE, RIGHT, Sheet, TOP, Wire, Words};
use crate::shapes::Piece;

const INK: u32 = 0x1E_293B;
const BLACK: u32 = 0x17_1717;
const WHITE: u32 = 0xFF_FFFF;

/// A title over a list, in a box: the words of a board.
fn panel(s: &mut Sheet, (x, y, w, h): Area, title: Words, list: Words, card: Look, head: Look) {
    s.card((x, y, w, h), NONE, card);
    let pad = 24.0;
    s.text((x, y - h / 2.0 + 38.0, w - 2.0 * pad), title, head);
    let look = card.size(18.0);
    s.text((x, y + 24.0, w - 2.0 * pad), list, look);
}

// ---- Analysis ------------------------------------------------------------

pub(super) fn swot(s: &mut Sheet) {
    let cells: [(&'static str, &'static str, Words, Words, u32, u32); 4] = [
        (
            "F",
            "S",
            ("Fortalezas", "Strengths"),
            (
                "Equipo con experiencia\nClientes fieles\nMarca reconocida",
                "Experienced team\nLoyal customers\nWell-known brand",
            ),
            0x04_7857,
            0xD1_FAE5,
        ),
        (
            "O",
            "O",
            ("Oportunidades", "Opportunities"),
            (
                "Venta en línea\nNuevos barrios\nAlianzas locales",
                "Online sales\nNew districts\nLocal partners",
            ),
            0x1D_4ED8,
            0xDB_EAFE,
        ),
        (
            "D",
            "W",
            ("Debilidades", "Weaknesses"),
            (
                "Pocos proveedores\nProcesos a mano\nEspacio reducido",
                "Few suppliers\nManual processes\nLittle space",
            ),
            0xB4_5309,
            0xFE_F3C7,
        ),
        (
            "A",
            "T",
            ("Amenazas", "Threats"),
            (
                "Costos al alza\nMás competencia\nCambios de norma",
                "Rising costs\nMore competitors\nNew regulations",
            ),
            0xBE_123C,
            0xFF_E4E6,
        ),
    ];
    for (i, (es, en, title, list, dark, light)) in cells.into_iter().enumerate() {
        let (x, y) = (
            230.0 + 470.0 * (i % 2) as f64,
            135.0 + 285.0 * (i / 2) as f64,
        );
        s.card(
            (x, y, 450.0, 265.0),
            NONE,
            Look::new(light, INK).round(20.0),
        );
        s.card(
            (x - 170.0, y - 77.0, 80.0, 80.0),
            (es, en),
            Look::new(dark, WHITE)
                .round(18.0)
                .font("Montserrat")
                .size(42.0)
                .bold(),
        );
        s.text(
            (x + 45.0, y - 77.0, 320.0),
            title,
            Look::words(dark)
                .font("Montserrat")
                .size(28.0)
                .bold()
                .left(),
        );
        s.text(
            (x, y + 45.0, 400.0),
            list,
            Look::words(INK).font("Montserrat").size(20.0).left(),
        );
    }
}

pub(super) fn eisenhower(s: &mut Sheet) {
    let cells: [(Words, Words, u32); 4] = [
        (
            ("Hacer ya", "Do now"),
            (
                "Entregar el informe\nLlamar al cliente",
                "Deliver the report\nCall the client",
            ),
            0xFC_A5A5,
        ),
        (
            ("Planear", "Schedule"),
            (
                "Aprender algo nuevo\nHacer ejercicio",
                "Learn something new\nExercise",
            ),
            0x93_C5FD,
        ),
        (
            ("Delegar", "Delegate"),
            (
                "Agendar reuniones\nResponder correos",
                "Set up meetings\nAnswer emails",
            ),
            0xFD_E68A,
        ),
        (
            ("Eliminar", "Drop"),
            (
                "Revisar redes\nReuniones sin tema",
                "Checking social media\nMeetings with no topic",
            ),
            0xD4_D4D4,
        ),
    ];
    let edge = |look: Look| look.edge(BLACK, 3.0).font("Poppins");
    for (i, (title, list, fill)) in cells.into_iter().enumerate() {
        let area = (
            260.0 + 380.0 * (i % 2) as f64,
            190.0 + 240.0 * (i / 2) as f64,
            380.0,
            240.0,
        );
        panel(
            s,
            area,
            title,
            list,
            edge(Look::new(fill, BLACK)),
            Look::words(BLACK).font("Poppins").size(26.0).bold(),
        );
    }
    let head = edge(Look::new(BLACK, WHITE)).size(19.0).bold();
    s.card((260.0, 40.0, 380.0, 50.0), ("Urgente", "Urgent"), head);
    s.card(
        (640.0, 40.0, 380.0, 50.0),
        ("No urgente", "Not urgent"),
        head,
    );
    let side = head.size(16.0);
    s.card(
        (0.0, 190.0, 130.0, 240.0),
        ("Importante", "Important"),
        side,
    );
    s.card(
        (0.0, 430.0, 130.0, 240.0),
        ("No importante", "Not important"),
        side,
    );
}

/// The causes of a problem along a spine.
pub(super) fn fishbone(s: &mut Sheet) {
    const NAVY: u32 = 0x1E_3A5F;
    let spine = s.card((480.0, 300.0, 900.0, 8.0), NONE, Look::new(NAVY, WHITE));
    s.put(
        Piece::ArrowRight,
        (948.0, 300.0, 40.0, 44.0),
        NONE,
        Look::new(NAVY, WHITE),
    );
    s.card(
        (1080.0, 300.0, 230.0, 130.0),
        ("Entregas con retraso", "Late deliveries"),
        Look::new(0xB9_1C1C, WHITE).round(14.0).size(24.0).bold(),
    );
    let causes: [(Words, Words, bool, f64, u32); 6] = [
        (
            ("Personas", "People"),
            (
                "Poca capacitación\nTurnos incompletos",
                "Little training\nUnderstaffed shifts",
            ),
            true,
            130.0,
            0x03_69A1,
        ),
        (
            ("Método", "Method"),
            (
                "Rutas sin planear\nPasos repetidos",
                "Unplanned routes\nRepeated steps",
            ),
            true,
            430.0,
            0x7C_3AED,
        ),
        (
            ("Máquinas", "Machines"),
            (
                "Vehículos viejos\nSin repuestos",
                "Old vehicles\nNo spare parts",
            ),
            true,
            730.0,
            0x0F_766E,
        ),
        (
            ("Materiales", "Materials"),
            (
                "Empaques frágiles\nFaltan etiquetas",
                "Weak packaging\nMissing labels",
            ),
            false,
            130.0,
            0xB4_5309,
        ),
        (
            ("Medición", "Measurement"),
            ("Sin indicadores\nDatos tardíos", "No indicators\nLate data"),
            false,
            430.0,
            0xBE_185D,
        ),
        (
            ("Entorno", "Environment"),
            ("Tráfico intenso\nMal clima", "Heavy traffic\nBad weather"),
            false,
            730.0,
            0x4D_7C0F,
        ),
    ];
    for (name, list, up, x, color) in causes {
        let (y, side) = if up { (35.0, BOTTOM) } else { (565.0, TOP) };
        let head = s.card(
            (x, y, 190.0, 60.0),
            name,
            Look::new(color, WHITE).round(10.0).size(21.0).bold(),
        );
        s.wire = Wire::elbow(color, 4.0).straight().plain();
        let at = (x + 150.0 - 30.0) / 900.0;
        s.link((head, side), (spine, [at, 0.5]), NONE);
        let y = if up { 145.0 } else { 455.0 };
        s.text((x - 58.0, y, 190.0), list, Look::words(INK).size(18.0));
    }
}

/// Five forces around the rivalry of a sector.
pub(super) fn forces(s: &mut Sheet) {
    let look = |edge| {
        Look::new(WHITE, INK)
            .edge(edge, 4.0)
            .round(18.0)
            .font("Manrope")
            .size(20.0)
            .bold()
    };
    let middle = s.card(
        (500.0, 270.0, 250.0, 130.0),
        ("Rivalidad entre competidores", "Rivalry among competitors"),
        Look::new(0x0F_172A, WHITE)
            .round(18.0)
            .font("Manrope")
            .size(22.0)
            .bold(),
    );
    let up = s.card(
        (500.0, 60.0, 250.0, 100.0),
        ("Nuevos competidores", "New entrants"),
        look(0x25_63EB),
    );
    let right = s.card(
        (870.0, 270.0, 250.0, 100.0),
        ("Poder de los clientes", "Power of buyers"),
        look(0xDB_2777),
    );
    let down = s.card(
        (500.0, 480.0, 250.0, 100.0),
        ("Productos sustitutos", "Substitute products"),
        look(0xEA_580C),
    );
    let left = s.card(
        (130.0, 270.0, 250.0, 100.0),
        ("Poder de los proveedores", "Power of suppliers"),
        look(0x05_9669),
    );
    s.wire = Wire::elbow(0x47_5569, 4.0).straight();
    for (from, out, into) in [
        (up, BOTTOM, TOP),
        (right, LEFT, RIGHT),
        (down, TOP, BOTTOM),
        (left, RIGHT, LEFT),
    ] {
        s.link((from, out), (middle, into), NONE);
    }
}

/// Impact against effort, with its axes.
pub(super) fn impact(s: &mut Sheet) {
    let cells: [(Words, u32, u32); 4] = [
        (("Victorias rápidas", "Quick wins"), 0x14_532D, 0x86_EFAC),
        (
            ("Grandes proyectos", "Major projects"),
            0x1E_3A8A,
            0x93_C5FD,
        ),
        (("Tareas menores", "Fill-ins"), 0x57_534E, 0xE7_E5E4),
        (("Mejor evitar", "Better avoided"), 0x88_1337, 0xFD_A4AF),
    ];
    s.card(
        (410.0, 350.0, 820.0, 700.0),
        NONE,
        Look::new(0x0F_172A, WHITE).round(28.0),
    );
    for (i, (name, ink, fill)) in cells.into_iter().enumerate() {
        let (x, y) = (
            285.0 + 330.0 * (i % 2) as f64,
            165.0 + 270.0 * (i / 2) as f64,
        );
        let look = Look::new(fill, ink)
            .round(16.0)
            .font("Manrope")
            .size(28.0)
            .bold();
        s.card((x, y, 316.0, 256.0), name, look);
    }
    let axis = Look::words(0xE2_E8F0).font("Manrope").size(20.0).bold();
    s.text(
        (450.0, 600.0, 640.0),
        ("Esfuerzo", "Effort"),
        axis.size(24.0),
    );
    s.text((285.0, 640.0, 300.0), ("Bajo", "Low"), axis);
    s.text((615.0, 640.0, 300.0), ("Alto", "High"), axis);
    s.text((67.0, 300.0, 120.0), ("Impacto", "Impact"), axis.size(24.0));
    s.text((67.0, 165.0, 100.0), ("Alto", "High"), axis);
    s.text((67.0, 435.0, 100.0), ("Bajo", "Low"), axis);
}

/// The nine blocks of a business on a page.
pub(super) fn business(s: &mut Sheet) {
    let blocks: [(Words, Words, Area, u32); 9] = [
        (
            ("Socios clave", "Key partners"),
            ("Agricultores\nReparto local", "Farmers\nLocal delivery"),
            (0.0, 0.0, 230.0, 400.0),
            0xFE_E2E2,
        ),
        (
            ("Actividades", "Activities"),
            ("Cocinar\nDiseñar menús", "Cooking\nMenu design"),
            (240.0, 0.0, 230.0, 195.0),
            0xFF_EDD5,
        ),
        (
            ("Recursos", "Resources"),
            ("Cocina\nRecetas", "Kitchen\nRecipes"),
            (240.0, 205.0, 230.0, 195.0),
            0xFF_EDD5,
        ),
        (
            ("Propuesta de valor", "Value proposition"),
            (
                "Comida sana lista en 10 minutos",
                "Healthy food ready in 10 minutes",
            ),
            (480.0, 0.0, 240.0, 400.0),
            0xFE_F9C3,
        ),
        (
            ("Relación", "Relationships"),
            (
                "Plan mensual\nAtención directa",
                "Monthly plan\nDirect support",
            ),
            (730.0, 0.0, 230.0, 195.0),
            0xDC_FCE7,
        ),
        (
            ("Canales", "Channels"),
            ("Tienda en línea\nMercados", "Online shop\nMarkets"),
            (730.0, 205.0, 230.0, 195.0),
            0xDC_FCE7,
        ),
        (
            ("Clientes", "Customers"),
            (
                "Oficinas\nFamilias con poco tiempo",
                "Offices\nBusy families",
            ),
            (970.0, 0.0, 230.0, 400.0),
            0xDB_EAFE,
        ),
        (
            ("Costos", "Costs"),
            (
                "Ingredientes, sueldos y alquiler",
                "Ingredients, wages and rent",
            ),
            (0.0, 410.0, 595.0, 150.0),
            0xF3_E8FF,
        ),
        (
            ("Ingresos", "Revenue"),
            (
                "Suscripciones y ventas por pedido",
                "Subscriptions and single orders",
            ),
            (605.0, 410.0, 595.0, 150.0),
            0xF3_E8FF,
        ),
    ];
    for (title, list, (x, y, w, h), fill) in blocks {
        let card = Look::new(fill, INK).edge(BLACK, 2.0).font("DM Sans");
        let head = Look::words(BLACK).font("DM Sans").size(22.0).bold();
        panel(s, (x + w / 2.0, y + h / 2.0, w, h), title, list, card, head);
    }
}

/// From a problem to its root, a why at a time.
pub(super) fn whys(s: &mut Sheet) {
    let steps: [(Words, u32); 6] = [
        (("La máquina se detuvo", "The machine stopped"), 0x7F_1D1D),
        (("Se quemó un fusible", "A fuse blew"), 0x9A_3412),
        (
            ("El eje no tenía aceite", "The shaft had no oil"),
            0x92_400E,
        ),
        (
            ("La bomba no trabajaba bien", "The pump was not working"),
            0x3F_6212,
        ),
        (
            ("Entró polvo en la bomba", "Dust got into the pump"),
            0x11_5E59,
        ),
        (
            ("Raíz: falta un filtro", "Root cause: no filter"),
            0x1E_3A8A,
        ),
    ];
    s.wire = Wire::elbow(0x64_748B, 3.0);
    let at: Vec<At> = steps
        .iter()
        .enumerate()
        .map(|(i, (words, fill))| {
            let (x, y) = (130.0 + 200.0 * i as f64, 45.0 + 115.0 * i as f64);
            let look = Look::new(*fill, WHITE)
                .round(12.0)
                .font("DM Sans")
                .size(20.0)
                .bold();
            s.card((x, y, 240.0, 80.0), *words, look)
        })
        .collect();
    for (i, pair) in at.windows(2).enumerate() {
        s.link((pair[0], RIGHT), (pair[1], TOP), NONE);
        let words = WHYS[i];
        let (x, y) = (325.0 + 200.0 * i as f64, 45.0 + 115.0 * i as f64);
        s.text(
            (x, y - 18.0, 140.0),
            words,
            Look::words(0x47_5569).font("DM Sans").size(18.0).bold(),
        );
    }
}

const WHYS: [Words; 5] = [
    ("¿Por qué? 1", "Why? 1"),
    ("¿Por qué? 2", "Why? 2"),
    ("¿Por qué? 3", "Why? 3"),
    ("¿Por qué? 4", "Why? 4"),
    ("¿Por qué? 5", "Why? 5"),
];

// ---- Comparisons ---------------------------------------------------------

pub(super) fn venn_two(s: &mut Sheet) {
    let disc = |fill| Look::new(fill, INK).see_through(0.6);
    s.put(
        Piece::Circle,
        (260.0, 290.0, 460.0, 460.0),
        NONE,
        disc(0x38_BDF8),
    );
    s.put(
        Piece::Circle,
        (560.0, 290.0, 460.0, 460.0),
        NONE,
        disc(0xFB_7185),
    );
    let look = Look::words(INK).font("Poppins").size(20.0);
    let head = look.size(28.0).bold();
    s.text((230.0, 28.0, 340.0), ("Gatos", "Cats"), head);
    s.text((590.0, 28.0, 340.0), ("Perros", "Dogs"), head);
    s.text(
        (165.0, 290.0, 190.0),
        (
            "Independientes\nUsan arenero\nMaúllan",
            "Independent\nUse a litter box\nMeow",
        ),
        look,
    );
    s.text(
        (410.0, 290.0, 140.0),
        (
            "Cariñosos\nJuegan\nNecesitan cuidado",
            "Loving\nPlayful\nNeed care",
        ),
        look.size(18.0).bold(),
    );
    s.text(
        (655.0, 290.0, 190.0),
        (
            "Muy sociables\nSalen a pasear\nLadran",
            "Very social\nGo for walks\nBark",
        ),
        look,
    );
}

pub(super) fn venn_three(s: &mut Sheet) {
    let disc = |fill| Look::new(fill, BLACK).see_through(0.55);
    s.put(
        Piece::Circle,
        (400.0, 210.0, 400.0, 400.0),
        NONE,
        disc(0xFA_CC15),
    );
    s.put(
        Piece::Circle,
        (280.0, 410.0, 400.0, 400.0),
        NONE,
        disc(0x2D_D4BF),
    );
    s.put(
        Piece::Circle,
        (520.0, 410.0, 400.0, 400.0),
        NONE,
        disc(0xE8_79F9),
    );
    let look = Look::words(BLACK).font("Montserrat").size(24.0).bold();
    s.text(
        (400.0, 110.0, 260.0),
        ("Lo que amas", "What you love"),
        look,
    );
    s.text(
        (195.0, 480.0, 190.0),
        ("Lo que sabes hacer", "What you do well"),
        look,
    );
    s.text(
        (605.0, 480.0, 190.0),
        ("Lo que piden", "What people need"),
        look,
    );
    let small = look.size(18.0);
    s.text((267.0, 290.0, 110.0), ("Pasión", "Passion"), small);
    s.text((533.0, 290.0, 110.0), ("Misión", "Mission"), small);
    s.text((400.0, 510.0, 130.0), ("Profesión", "Profession"), small);
    s.text(
        (400.0, 345.0, 150.0),
        ("Tu propósito", "Your purpose"),
        look.size(20.0),
    );
}

pub(super) fn t_chart(s: &mut Sheet) {
    let head = Look::words(INK).font("DM Serif Display").size(34.0);
    s.text(
        (220.0, 40.0, 400.0),
        ("Libro impreso", "Printed book"),
        head,
    );
    s.text((680.0, 40.0, 400.0), ("Libro digital", "E-book"), head);
    s.card((450.0, 85.0, 900.0, 6.0), NONE, Look::new(INK, WHITE));
    s.card((450.0, 320.0, 6.0, 470.0), NONE, Look::new(INK, WHITE));
    let rows: [(Words, Words); 4] = [
        (
            ("No necesita batería", "Needs no battery"),
            (
                "Miles de títulos en un aparato",
                "Thousands of titles in one device",
            ),
        ),
        (
            ("Fácil de subrayar", "Easy to underline"),
            ("Letra de cualquier tamaño", "Type of any size"),
        ),
        (
            ("Se puede prestar", "Can be lent"),
            ("Se compra al instante", "Bought in an instant"),
        ),
        (
            ("Ocupa espacio", "Takes up space"),
            ("Cansa más la vista", "Harder on the eyes"),
        ),
    ];
    for (i, (left, right)) in rows.into_iter().enumerate() {
        let y = 150.0 + 110.0 * i as f64;
        let look = |fill| Look::new(fill, INK).round(10.0).font("DM Sans").size(21.0);
        s.card((220.0, y, 400.0, 86.0), left, look(0xFE_F3C7));
        s.card((680.0, y, 400.0, 86.0), right, look(0xE0_E7FF));
    }
}

pub(super) fn pros_cons(s: &mut Sheet) {
    let sides: [(Words, &'static str, u32, u32, [Words; 4]); 2] = [
        (
            ("A favor", "Pros"),
            "+",
            0x15_803D,
            0xF0_FDF4,
            [
                ("Horario flexible", "Flexible hours"),
                ("Sin traslados", "No commute"),
                ("Menos gastos", "Lower costs"),
                ("Más concentración", "Better focus"),
            ],
        ),
        (
            ("En contra", "Cons"),
            "−",
            0xB9_1C1C,
            0xFE_F2F2,
            [
                ("Menos contacto", "Less contact"),
                ("Distracciones en casa", "Distractions at home"),
                ("Difícil desconectar", "Hard to switch off"),
                ("Requiere buen internet", "Needs good internet"),
            ],
        ),
    ];
    for (i, (name, sign, dark, light, rows)) in sides.into_iter().enumerate() {
        let x = 210.0 + 450.0 * i as f64;
        s.card(
            (x, 275.0, 420.0, 550.0),
            NONE,
            Look::new(light, INK).edge(dark, 3.0).round(24.0),
        );
        s.card(
            (x, 50.0, 300.0, 72.0),
            name,
            Look::new(dark, WHITE)
                .round(36.0)
                .font("Manrope")
                .size(28.0)
                .bold(),
        );
        for (k, row) in rows.into_iter().enumerate() {
            let y = 150.0 + 105.0 * k as f64;
            s.put(
                Piece::Circle,
                (x - 160.0, y, 52.0, 52.0),
                (sign, sign),
                Look::new(dark, WHITE).font("Manrope").size(30.0).bold(),
            );
            s.text(
                (x + 35.0, y, 300.0),
                row,
                Look::words(INK).font("Manrope").size(22.0).left(),
            );
        }
    }
}

pub(super) fn before_after(s: &mut Sheet) {
    let before = Look::new(0xE5_E5E5, 0x40_4040)
        .edge(BLACK, 3.0)
        .round(14.0)
        .font("Poppins")
        .size(19.0);
    let after = before.fill(0xFD_E047).ink(BLACK);
    let head = Look::words(BLACK).font("Poppins").size(32.0).bold();
    s.text((160.0, 30.0, 300.0), ("Antes", "Before"), head);
    s.text((680.0, 30.0, 300.0), ("Después", "After"), head);
    let rows: [(Words, Words); 4] = [
        (
            ("Reportes a mano", "Reports by hand"),
            ("Reportes automáticos", "Automatic reports"),
        ),
        (
            ("Respuesta en 3 días", "Reply in 3 days"),
            ("Respuesta en 1 hora", "Reply in 1 hour"),
        ),
        (
            ("Datos en papel", "Data on paper"),
            ("Datos en un solo lugar", "Data in one place"),
        ),
        (
            ("Errores frecuentes", "Frequent errors"),
            ("Control de calidad", "Quality checks"),
        ),
    ];
    s.wire = Wire::elbow(BLACK, 5.0).straight();
    for (i, (old, new)) in rows.into_iter().enumerate() {
        let y = 115.0 + 110.0 * i as f64;
        let old = s.card((160.0, y, 300.0, 80.0), old, before);
        let new = s.card((680.0, y, 300.0, 80.0), new, after.bold());
        s.across(&[old, new]);
    }
}

// ---- Stages --------------------------------------------------------------

/// A band whose sides close from `top` to `bottom` wide, centred on `x`.
fn band(
    s: &mut Sheet,
    (x, y, h): (f64, f64, f64),
    (top, bottom): (f64, f64),
    words: Words,
    look: Look,
) -> At {
    let points = [
        (x - top / 2.0, y),
        (x + top / 2.0, y),
        (x + bottom / 2.0, y + h),
        (x - bottom / 2.0, y + h),
    ];
    s.poly(&points, words, look)
}

pub(super) fn funnel(s: &mut Sheet) {
    let stages: [(Words, Words, u32); 5] = [
        (
            ("Visitas", "Visits"),
            (
                "10 000 personas conocen la marca",
                "10,000 people see the brand",
            ),
            0x4C_1D95,
        ),
        (
            ("Interés", "Interest"),
            ("4 200 miran un producto", "4,200 look at a product"),
            0x6D_28D9,
        ),
        (
            ("Deseo", "Desire"),
            ("1 500 lo agregan al carrito", "1,500 add it to the cart"),
            0xBE_185D,
        ),
        (
            ("Compra", "Purchase"),
            ("620 completan el pago", "620 complete the payment"),
            0xC2_410C,
        ),
        (
            ("Regreso", "Return"),
            ("210 vuelven a comprar", "210 buy again"),
            0xA1_6207,
        ),
    ];
    let wide = |i: usize| 560.0 - 76.0 * i as f64;
    for (i, (name, words, fill)) in stages.into_iter().enumerate() {
        let y = 112.0 * i as f64;
        let look = Look::new(fill, WHITE).font("Montserrat").size(24.0).bold();
        band(
            s,
            (280.0, y, 100.0),
            (wide(i), wide(i + 1) + 8.0),
            name,
            look,
        );
        s.card((640.0, y + 50.0, 100.0, 4.0), NONE, Look::new(fill, WHITE));
        s.text(
            (880.0, y + 50.0, 350.0),
            words,
            Look::words(INK).font("Montserrat").size(20.0).left(),
        );
    }
}

pub(super) fn pyramid(s: &mut Sheet) {
    let levels: [(Words, u32); 5] = [
        (("Autorrealización", "Self-fulfilment"), 0xFD_A4AF),
        (("Reconocimiento", "Esteem"), 0xFD_BA74),
        (("Afecto", "Belonging"), 0xFD_E047),
        (("Seguridad", "Safety"), 0x86_EFAC),
        (("Necesidades básicas", "Basic needs"), 0x7D_D3FC),
    ];
    const STEP: f64 = 116.0;
    let wide = |y: f64| 800.0 * y / (STEP * 5.0);
    for (i, (name, fill)) in levels.into_iter().enumerate() {
        let y = STEP * i as f64;
        let look = Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .font("Poppins")
            .size(23.0)
            .bold();
        if i == 0 {
            // No room for words at the tip: beside it.
            s.poly(
                &[
                    (400.0, 0.0),
                    (400.0 + wide(STEP) / 2.0, STEP),
                    (400.0 - wide(STEP) / 2.0, STEP),
                ],
                NONE,
                look,
            );
            s.text(
                (640.0, STEP * 0.55, 270.0),
                name,
                Look::words(BLACK).font("Poppins").size(23.0).bold(),
            );
        } else {
            let size = if i == 1 { 18.0 } else { 23.0 };
            band(
                s,
                (400.0, y, STEP),
                (wide(y), wide(y + STEP)),
                name,
                look.size(size),
            );
        }
    }
}

/// A ring of `n` curved arrows, each cut to follow the one before.
fn ring(s: &mut Sheet, (x, y): (f64, f64), (outer, inner): (f64, f64), colors: &[u32]) {
    let n = colors.len() as f64;
    let step = 360.0 / n;
    // How far the head of an arrow reaches into the next.
    let tip = step * 0.14;
    let gap = 2.5;
    let mid = (outer + inner) / 2.0;
    for (i, color) in colors.iter().enumerate() {
        let from = step * i as f64 - 90.0 + gap;
        let to = from + step - 2.0 * gap;
        let at = |r: f64, turn: f64| {
            let t = turn.to_radians();
            (x + r * t.cos(), y + r * t.sin())
        };
        let mut path = BezPath::new();
        path.move_to(at(outer, from));
        arc(&mut path, (x, y), outer, from, to);
        path.line_to(at(mid, to + tip));
        path.line_to(at(inner, to));
        arc(&mut path, (x, y), inner, to, from);
        path.line_to(at(mid, from + tip));
        path.close_path();
        s.path(path, NONE, Look::new(*color, WHITE));
    }
}

/// An arc on from the last point of `path`, in degrees from the right,
/// clockwise.
pub(super) fn arc(path: &mut BezPath, (x, y): (f64, f64), r: f64, from: f64, to: f64) {
    let arc = kurbo::Arc::new(
        (x, y),
        (r, r),
        from.to_radians(),
        (to - from).to_radians(),
        0.0,
    );
    arc.to_cubic_beziers(0.01, |a, b, c| path.curve_to(a, b, c));
}

pub(super) fn cycle(s: &mut Sheet) {
    let stages: [(Words, Words, u32); 4] = [
        (
            ("Planear", "Plan"),
            ("Fija la meta", "Set the goal"),
            0x25_63EB,
        ),
        (
            ("Hacer", "Do"),
            ("Prueba el cambio", "Try the change"),
            0x05_9669,
        ),
        (
            ("Verificar", "Check"),
            ("Mide el resultado", "Measure the result"),
            0xD9_7706,
        ),
        (
            ("Actuar", "Act"),
            ("Ajusta y repite", "Adjust and repeat"),
            0xDC_2626,
        ),
    ];
    ring(
        s,
        (400.0, 300.0),
        (240.0, 165.0),
        &stages.map(|(_, _, c)| c),
    );
    s.text(
        (400.0, 300.0, 260.0),
        ("Mejora continua", "Continuous improvement"),
        Look::words(INK).font("Montserrat").size(28.0).bold(),
    );
    let places = [(720.0, 120.0), (720.0, 480.0), (80.0, 480.0), (80.0, 120.0)];
    for ((name, words, color), (x, y)) in stages.into_iter().zip(places) {
        let look = Look::words(color).font("Montserrat").size(27.0).bold();
        s.text((x, y - 18.0, 220.0), name, look);
        s.text((x, y + 20.0, 220.0), words, look.ink(INK).size(18.0));
    }
}

pub(super) fn timeline(s: &mut Sheet) {
    let marks: [(&'static str, Words, Words, u32); 5] = [
        (
            "2021",
            ("La idea", "The idea"),
            ("Dos amigos y un garaje", "Two friends and a garage"),
            0xDB_2777,
        ),
        (
            "2022",
            ("Primer cliente", "First customer"),
            ("Diez pedidos al mes", "Ten orders a month"),
            0x93_33EA,
        ),
        (
            "2023",
            ("Tienda propia", "Our own shop"),
            ("Un local en el centro", "A store downtown"),
            0x25_63EB,
        ),
        (
            "2024",
            ("Venta en línea", "Online sales"),
            ("Envíos a todo el país", "Nationwide shipping"),
            0x0D_9488,
        ),
        (
            "2025",
            ("Premio", "Award"),
            ("Mejor marca local", "Best local brand"),
            0xEA_580C,
        ),
    ];
    s.card(
        (560.0, 250.0, 1120.0, 8.0),
        NONE,
        Look::new(0xCB_D5E1, INK).round(4.0),
    );
    for (i, (year, title, words, color)) in marks.into_iter().enumerate() {
        let x = 110.0 + 225.0 * i as f64;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        s.card(
            (x, 250.0 + side * 60.0, 4.0, 70.0),
            NONE,
            Look::new(color, WHITE),
        );
        s.put(
            Piece::Circle,
            (x, 250.0, 88.0, 88.0),
            (year, year),
            Look::new(color, WHITE)
                .edge(WHITE, 6.0)
                .font("Manrope")
                .size(20.0)
                .bold(),
        );
        let look = Look::words(INK).font("Manrope");
        s.text(
            (x, 250.0 + side * 158.0 - 22.0, 215.0),
            title,
            look.ink(color).size(23.0).bold(),
        );
        s.text(
            (x, 250.0 + side * 158.0 + 22.0, 190.0),
            words,
            look.size(18.0),
        );
    }
}

/// Bands that point to the next one.
pub(super) fn chevrons(s: &mut Sheet) {
    let stages: [(Words, Words, u32); 5] = [
        (
            ("Investigar", "Research"),
            ("Entrevistas y datos", "Interviews and data"),
            0x0C_4A6E,
        ),
        (
            ("Definir", "Define"),
            ("El problema real", "The real problem"),
            0x07_5985,
        ),
        (
            ("Idear", "Ideate"),
            ("Muchas soluciones", "Many solutions"),
            0x03_69A1,
        ),
        (
            ("Prototipar", "Prototype"),
            ("Maquetas simples", "Simple mock-ups"),
            0x0E_7490,
        ),
        (
            ("Probar", "Test"),
            ("Con personas reales", "With real people"),
            0x0F_766E,
        ),
    ];
    for (i, (name, words, fill)) in stages.into_iter().enumerate() {
        let x = 230.0 * i as f64;
        let back = if i == 0 { 0.0 } else { 40.0 };
        let points = [
            (x, 0.0),
            (x + 215.0, 0.0),
            (x + 255.0, 55.0),
            (x + 215.0, 110.0),
            (x, 110.0),
            (x + back, 55.0),
        ];
        s.poly(&points, NONE, Look::new(fill, WHITE));
        let look = Look::words(WHITE).font("Montserrat").size(23.0).bold();
        s.text((x + 130.0, 55.0, 175.0), name, look);
        s.text((x + 120.0, 160.0, 190.0), words, look.ink(INK).size(18.0));
    }
}

pub(super) fn stairs(s: &mut Sheet) {
    let steps: [(Words, u32); 5] = [
        (("Observar", "Observe"), 0xDD_D6FE),
        (("Practicar", "Practise"), 0xC4_B5FD),
        (("Repetir", "Repeat"), 0xA7_8BFA),
        (("Dominar", "Master"), 0x7C_3AED),
        (("Enseñar", "Teach"), 0x5B_21B6),
    ];
    for (i, (name, fill)) in steps.into_iter().enumerate() {
        let h = 110.0 + 90.0 * i as f64;
        let x = 100.0 + 210.0 * i as f64;
        let ink = if i < 3 { 0x2E_1065 } else { WHITE };
        s.card(
            (x, 480.0 - h / 2.0, 200.0, h),
            name,
            Look::new(fill, ink)
                .round(8.0)
                .font("Manrope")
                .size(24.0)
                .bold()
                .top(),
        );
    }
    s.put(
        Piece::Star5,
        (940.0, -50.0, 80.0, 80.0),
        NONE,
        Look::new(0xFA_CC15, INK),
    );
}

/// Two diamonds: open and close, twice.
pub(super) fn double_diamond(s: &mut Sheet) {
    let halves: [(Words, Words, u32); 4] = [
        (
            ("Descubrir", "Discover"),
            ("Explorar el problema", "Explore the problem"),
            0xF4_72B6,
        ),
        (
            ("Definir", "Define"),
            ("Elegir en qué enfocarse", "Choose the focus"),
            0xE8_79F9,
        ),
        (
            ("Desarrollar", "Develop"),
            ("Crear varias soluciones", "Create many solutions"),
            0x60_A5FA,
        ),
        (
            ("Entregar", "Deliver"),
            ("Probar y mejorar", "Test and improve"),
            0x34_D399,
        ),
    ];
    s.card(
        (560.0, 260.0, 1180.0, 600.0),
        NONE,
        Look::new(0x11_1827, WHITE).round(28.0),
    );
    for (i, (name, words, fill)) in halves.into_iter().enumerate() {
        let x = 40.0 + 260.0 * i as f64;
        let (from, to) = (x, x + 252.0);
        let points = if i % 2 == 0 {
            [(from, 200.0), (to, 10.0), (to, 390.0)]
        } else {
            [(from, 10.0), (to, 200.0), (from, 390.0)]
        };
        s.poly(&points, NONE, Look::new(fill, BLACK));
        let shift = if i % 2 == 0 { 28.0 } else { -28.0 };
        s.text(
            (x + 126.0 + shift, 200.0, 160.0),
            name,
            Look::words(0x11_1827).font("DM Sans").size(24.0).bold(),
        );
        s.text(
            (x + 126.0, 470.0, 230.0),
            words,
            Look::words(0xE5_E7EB).font("DM Sans").size(20.0),
        );
    }
}

// ---- Lessons -------------------------------------------------------------

pub(super) fn know_want_learn(s: &mut Sheet) {
    let columns: [(Words, Words, u32); 3] = [
        (
            ("Lo que sé", "What I know"),
            (
                "Los volcanes expulsan lava\n\nAlgunos están dormidos",
                "Volcanoes throw out lava\n\nSome are dormant",
            ),
            0xFD_E68A,
        ),
        (
            ("Lo que quiero saber", "What I want to know"),
            (
                "¿Por qué hacen erupción?\n\n¿Se puede predecir?",
                "Why do they erupt?\n\nCan it be predicted?",
            ),
            0xA5_F3FC,
        ),
        (
            ("Lo que aprendí", "What I learned"),
            (
                "El magma sube por la presión\n\nLos sismos avisan antes",
                "Pressure pushes magma up\n\nTremors warn us first",
            ),
            0xBB_F7D0,
        ),
    ];
    for (i, (title, words, fill)) in columns.into_iter().enumerate() {
        let x = 170.0 + 350.0 * i as f64;
        let look = Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .round(16.0)
            .font("Poppins");
        s.card((x, 45.0, 330.0, 80.0), title, look.size(22.0).bold());
        s.card((x, 290.0, 330.0, 390.0), words, look.fill(WHITE).size(21.0));
    }
}

pub(super) fn water_cycle(s: &mut Sheet) {
    let stages: [(Words, u32, (f64, f64)); 4] = [
        (("Evaporación", "Evaporation"), 0xF5_9E0B, (130.0, 270.0)),
        (("Condensación", "Condensation"), 0x64_748B, (450.0, 60.0)),
        (
            ("Precipitación", "Precipitation"),
            0x25_63EB,
            (770.0, 270.0),
        ),
        (("Acumulación", "Collection"), 0x0E_7490, (450.0, 480.0)),
    ];
    s.put(
        Piece::Drop,
        (450.0, 270.0, 130.0, 180.0),
        NONE,
        Look::new(0x7D_D3FC, INK),
    );
    let at: Vec<At> = stages
        .into_iter()
        .map(|(name, color, (x, y))| {
            let look = Look::new(WHITE, INK)
                .edge(color, 5.0)
                .round(45.0)
                .font("DM Sans")
                .size(23.0)
                .bold();
            s.card((x, y, 250.0, 90.0), name, look)
        })
        .collect();
    s.wire = Wire::elbow(0x0E_A5E9, 5.0);
    s.link((at[0], TOP), (at[1], LEFT), NONE);
    s.link((at[1], RIGHT), (at[2], TOP), NONE);
    s.link((at[2], BOTTOM), (at[3], RIGHT), NONE);
    s.link((at[3], LEFT), (at[0], BOTTOM), NONE);
}

pub(super) fn scientific(s: &mut Sheet) {
    let look = |fill| {
        Look::new(fill, WHITE)
            .round(14.0)
            .font("Lato")
            .size(21.0)
            .bold()
    };
    s.wire = Wire::elbow(0x33_4155, 3.0).font("Lato");
    let ask = s.card(
        (150.0, 60.0, 260.0, 84.0),
        ("Hacer una pregunta", "Ask a question"),
        look(0x1D_4ED8),
    );
    let read = s.card(
        (500.0, 60.0, 260.0, 84.0),
        ("Investigar", "Do research"),
        look(0x1D_4ED8),
    );
    let guess = s.card(
        (850.0, 60.0, 260.0, 84.0),
        ("Plantear una hipótesis", "Form a hypothesis"),
        look(0x6D_28D9),
    );
    let test = s.card(
        (850.0, 240.0, 260.0, 84.0),
        ("Experimentar", "Run an experiment"),
        look(0x6D_28D9),
    );
    let ok = s.put(
        Piece::Decision,
        (500.0, 240.0, 280.0, 160.0),
        ("¿Se confirma?", "Is it confirmed?"),
        Look::new(0xFE_F3C7, INK)
            .edge(0xD9_7706, 3.0)
            .font("Lato")
            .size(21.0)
            .bold(),
    );
    let share = s.card(
        (150.0, 240.0, 260.0, 84.0),
        ("Comunicar resultados", "Share the results"),
        look(0x04_7857),
    );
    let again = s.card(
        (500.0, 430.0, 260.0, 84.0),
        ("Ajustar la hipótesis", "Adjust the hypothesis"),
        look(0xB9_1C1C),
    );
    s.across(&[ask, read, guess]);
    s.down(&[guess, test]);
    s.link((test, LEFT), (ok, RIGHT), NONE);
    s.link((ok, LEFT), (share, RIGHT), ("Sí", "Yes"));
    s.link((ok, BOTTOM), (again, TOP), ("No", "No"));
    s.link((again, RIGHT), (test, BOTTOM), NONE);
}

/// Causes that meet in an event, and what comes of it.
pub(super) fn cause_effect(s: &mut Sheet) {
    let look = |fill| {
        Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .round(16.0)
            .font("Poppins")
            .size(19.0)
    };
    let event = s.card(
        (520.0, 250.0, 230.0, 150.0),
        ("Tala de bosques", "Deforestation"),
        look(0xF8_7171).size(25.0).bold(),
    );
    let causes: [Words; 3] = [
        ("Más tierra para cultivos", "More land for crops"),
        ("Venta de madera", "Timber trade"),
        ("Nuevas carreteras", "New roads"),
    ];
    let effects: [Words; 3] = [
        ("Animales sin hogar", "Animals lose their home"),
        ("Suelo más pobre", "Poorer soil"),
        ("Clima más cálido", "Warmer climate"),
    ];
    let head = Look::words(BLACK).font("Poppins").size(28.0).bold();
    s.text((140.0, 20.0, 280.0), ("Causas", "Causes"), head);
    s.text((900.0, 20.0, 280.0), ("Efectos", "Effects"), head);
    s.wire = Wire::elbow(BLACK, 3.0);
    for (i, (cause, effect)) in causes.into_iter().zip(effects).enumerate() {
        let y = 110.0 + 140.0 * i as f64;
        let cause = s.card((140.0, y, 260.0, 90.0), cause, look(0xFE_D7AA));
        let effect = s.card((900.0, y, 260.0, 90.0), effect, look(0xBF_DBFE));
        s.link((cause, RIGHT), (event, LEFT), NONE);
        s.link((event, RIGHT), (effect, LEFT), NONE);
    }
}
