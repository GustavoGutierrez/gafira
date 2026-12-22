//! Processes, lanes, hierarchies and ideas (spec 153): shapes joined by
//! connectors.

use gafira_doc::LineRoute;

use super::sheet::{At, BOTTOM, LEFT, Look, NONE, RIGHT, Sheet, TOP, Wire, Words};
use crate::shapes::Piece;

const INK: u32 = 0x1E_293B;
const BLACK: u32 = 0x17_1717;
const WHITE: u32 = 0xFF_FFFF;

// ---- Processes -----------------------------------------------------------

/// Engineering style: white shapes, a thin navy outline.
pub(super) fn request(s: &mut Sheet) {
    const NAVY: u32 = 0x1E_3A5F;
    let step = Look::new(WHITE, NAVY).edge(NAVY, 2.5).size(19.0);
    let end = Look::new(NAVY, WHITE).size(19.0).bold();
    s.wire = Wire::elbow(NAVY, 2.5);
    let start = s.put(
        Piece::Terminator,
        (300.0, 40.0, 200.0, 64.0),
        ("Inicio", "Start"),
        end,
    );
    let get = s.put(
        Piece::Data,
        (300.0, 160.0, 280.0, 80.0),
        ("Recibir solicitud", "Receive request"),
        step,
    );
    let check = s.put(
        Piece::Decision,
        (300.0, 320.0, 280.0, 150.0),
        ("¿Datos completos?", "Is the data complete?"),
        step,
    );
    let ask = s.card(
        (640.0, 320.0, 220.0, 84.0),
        ("Pedir los datos que faltan", "Ask for the missing data"),
        step,
    );
    let work = s.card(
        (300.0, 480.0, 240.0, 80.0),
        ("Procesar solicitud", "Process request"),
        step,
    );
    let report = s.put(
        Piece::Document,
        (300.0, 610.0, 240.0, 96.0),
        ("Emitir informe", "Issue report"),
        step,
    );
    let done = s.put(
        Piece::Terminator,
        (300.0, 735.0, 200.0, 64.0),
        ("Fin", "End"),
        end,
    );
    s.down(&[start, get, check]);
    s.link((check, BOTTOM), (work, TOP), ("Sí", "Yes"));
    s.link((check, RIGHT), (ask, LEFT), ("No", "No"));
    s.link((ask, TOP), (get, RIGHT), NONE);
    s.down(&[work, report, done]);
}

/// Pastel shapes with a black outline.
pub(super) fn decision(s: &mut Sheet) {
    let look = |fill| {
        Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .font("Poppins")
            .size(19.0)
    };
    s.wire = Wire::elbow(BLACK, 3.0).font("Poppins");
    let idea = s.card(
        (420.0, 50.0, 280.0, 84.0),
        ("¿Tengo una idea nueva?", "Do I have a new idea?"),
        look(0xFF_E08A).round(42.0).bold(),
    );
    let useful = s.put(
        Piece::Decision,
        (420.0, 230.0, 270.0, 160.0),
        ("¿Resuelve un problema?", "Does it solve a problem?"),
        look(0xFF_B8C9),
    );
    let afford = s.put(
        Piece::Decision,
        (420.0, 460.0, 270.0, 160.0),
        ("¿Puedo pagarla?", "Can I afford it?"),
        look(0xBF_DBFE),
    );
    let store = s.card(
        (110.0, 230.0, 200.0, 90.0),
        ("Guardarla para después", "Save it for later"),
        look(0xE9_D5FF).round(14.0),
    );
    let small = s.card(
        (740.0, 460.0, 200.0, 90.0),
        ("Hacer una versión simple", "Make a simple version"),
        look(0xFE_D7AA).round(14.0),
    );
    let go = s.card(
        (420.0, 660.0, 260.0, 84.0),
        ("¡Manos a la obra!", "Let's do it!"),
        look(0xBB_F7D0).round(42.0).bold(),
    );
    s.down(&[idea, useful]);
    s.link((useful, LEFT), (store, RIGHT), ("No", "No"));
    s.link((useful, BOTTOM), (afford, TOP), ("Sí", "Yes"));
    s.link((afford, RIGHT), (small, LEFT), ("No", "No"));
    s.link((afford, BOTTOM), (go, TOP), ("Sí", "Yes"));
    s.link((small, BOTTOM), (go, RIGHT), NONE);
}

/// A dark board with bright outlines.
pub(super) fn algorithm(s: &mut Sheet) {
    const NIGHT: u32 = 0x0F_172A;
    s.card(
        (430.0, 360.0, 700.0, 720.0),
        NONE,
        Look::new(NIGHT, WHITE).round(28.0),
    );
    let look = |edge| Look::new(0x1E_293B, 0xF1_F5F9).edge(edge, 3.0).size(20.0);
    s.wire = Wire::elbow(0x94_A3B8, 3.0);
    let start = s.put(
        Piece::Terminator,
        (300.0, 75.0, 190.0, 62.0),
        ("Inicio", "Start"),
        look(0x34_D399).bold(),
    );
    let set = s.put(
        Piece::Preparation,
        (300.0, 190.0, 240.0, 76.0),
        ("i = 1", "i = 1"),
        look(0xFB_BF24),
    );
    let test = s.put(
        Piece::Decision,
        (300.0, 340.0, 230.0, 134.0),
        ("¿i ≤ n?", "i ≤ n?"),
        look(0xF4_72B6),
    );
    let work = s.card(
        (300.0, 510.0, 240.0, 76.0),
        ("Procesar elemento i", "Process item i"),
        look(0x38_BDF8).round(8.0),
    );
    let next = s.card(
        (300.0, 640.0, 240.0, 76.0),
        ("i = i + 1", "i = i + 1"),
        look(0x38_BDF8).round(8.0),
    );
    let done = s.put(
        Piece::Terminator,
        (630.0, 340.0, 190.0, 62.0),
        ("Fin", "End"),
        look(0xF8_7171).bold(),
    );
    s.down(&[start, set, test]);
    s.link((test, BOTTOM), (work, TOP), ("Sí", "Yes"));
    s.down(&[work, next]);
    s.link((test, RIGHT), (done, LEFT), ("No", "No"));
    s.link((next, LEFT), (test, LEFT), NONE);
}

/// Flat colours, two rows that turn.
pub(super) fn order(s: &mut Sheet) {
    let steps: [(Words, u32); 8] = [
        (("Pedido recibido", "Order received"), 0x25_63EB),
        (("Confirmar pago", "Confirm payment"), 0x25_63EB),
        (("Revisar existencias", "Check stock"), 0x7C_3AED),
        (("Preparar paquete", "Pack the order"), 0x7C_3AED),
        (("Entregar al transporte", "Hand to carrier"), 0xBE_185D),
        (("Enviar seguimiento", "Send tracking"), 0xBE_185D),
        (("Entrega al cliente", "Deliver to customer"), 0x04_7857),
        (("Pedir opinión", "Ask for a review"), 0x04_7857),
    ];
    s.wire = Wire::elbow(0x64_748B, 3.0);
    let at: Vec<At> = steps
        .iter()
        .enumerate()
        .map(|(i, (words, fill))| {
            let (row, col) = (i / 4, i % 4);
            let col = if row == 0 { col } else { 3 - col };
            let area = (
                110.0 + 270.0 * col as f64,
                60.0 + 190.0 * row as f64,
                210.0,
                100.0,
            );
            let look = Look::new(*fill, WHITE)
                .round(16.0)
                .font("Manrope")
                .size(20.0)
                .bold();
            s.card(area, *words, look)
        })
        .collect();
    s.across(&at[..4]);
    s.link((at[3], BOTTOM), (at[4], TOP), NONE);
    for pair in at[4..].windows(2) {
        s.link((pair[0], LEFT), (pair[1], RIGHT), NONE);
    }
}

/// Coloured outlines on white.
pub(super) fn ticket(s: &mut Sheet) {
    let look = |edge| {
        Look::new(WHITE, INK)
            .edge(edge, 4.0)
            .round(18.0)
            .font("DM Sans")
            .size(20.0)
    };
    const TEAL: u32 = 0x0D_9488;
    const CORAL: u32 = 0xEA_580C;
    const VIOLET: u32 = 0x7C_3AED;
    s.wire = Wire::elbow(0x47_5569, 2.5).font("DM Sans");
    let open = s.card(
        (130.0, 200.0, 210.0, 96.0),
        ("El cliente abre un caso", "Customer opens a case"),
        look(TEAL),
    );
    let urgent = s.put(
        Piece::Decision,
        (420.0, 200.0, 220.0, 140.0),
        ("¿Es urgente?", "Is it urgent?"),
        look(CORAL).round(0.0),
    );
    let call = s.card(
        (740.0, 70.0, 230.0, 96.0),
        ("Llamar en menos de 1 hora", "Call within 1 hour"),
        look(CORAL),
    );
    let queue = s.card(
        (740.0, 330.0, 230.0, 96.0),
        ("Responder por correo en 24 h", "Reply by email in 24 h"),
        look(VIOLET),
    );
    let solve = s.card(
        (1050.0, 200.0, 200.0, 96.0),
        ("Resolver y cerrar", "Solve and close"),
        look(TEAL).fill(0xCC_FBF1).bold(),
    );
    s.across(&[open, urgent]);
    s.link((urgent, TOP), (call, LEFT), ("Sí", "Yes"));
    s.link((urgent, BOTTOM), (queue, LEFT), ("No", "No"));
    s.link((call, RIGHT), (solve, TOP), NONE);
    s.link((queue, RIGHT), (solve, BOTTOM), NONE);
}

/// Suppliers, inputs, process, outputs and customers.
pub(super) fn sipoc(s: &mut Sheet) {
    let columns: [(&'static str, Words, u32, u32, [Words; 3]); 5] = [
        (
            "S",
            ("Proveedores", "Suppliers"),
            0x1D_4ED8,
            0xDB_EAFE,
            [
                ("Tostador", "Roaster"),
                ("Lechería", "Dairy"),
                ("Imprenta", "Print shop"),
            ],
        ),
        (
            "I",
            ("Entradas", "Inputs"),
            0x0F_766E,
            0xCC_FBF1,
            [
                ("Café en grano", "Coffee beans"),
                ("Leche", "Milk"),
                ("Vasos", "Cups"),
            ],
        ),
        (
            "P",
            ("Proceso", "Process"),
            0xB4_5309,
            0xFE_F3C7,
            [
                ("Tomar pedido", "Take order"),
                ("Preparar", "Prepare"),
                ("Servir", "Serve"),
            ],
        ),
        (
            "O",
            ("Salidas", "Outputs"),
            0x9D_174D,
            0xFC_E7F3,
            [
                ("Bebida lista", "Drink ready"),
                ("Recibo", "Receipt"),
                ("Experiencia", "Experience"),
            ],
        ),
        (
            "C",
            ("Clientes", "Customers"),
            0x5B_21B6,
            0xED_E9FE,
            [
                ("Vecinos", "Neighbours"),
                ("Oficinas", "Offices"),
                ("Turistas", "Tourists"),
            ],
        ),
    ];
    s.wire = Wire::elbow(0x64_748B, 3.0);
    let mut heads = Vec::new();
    for (i, (letter, title, dark, light, rows)) in columns.into_iter().enumerate() {
        let x = 95.0 + 230.0 * i as f64;
        let head = Look::new(dark, WHITE).round(14.0).font("Montserrat").bold();
        heads.push(s.card((x, 50.0, 100.0, 90.0), (letter, letter), head.size(44.0)));
        s.text(
            (x, 122.0, 200.0),
            title,
            Look::words(dark).font("Montserrat").size(20.0).bold(),
        );
        for (k, row) in rows.into_iter().enumerate() {
            let look = Look::new(light, INK)
                .round(10.0)
                .font("Montserrat")
                .size(18.0);
            s.card((x, 185.0 + 80.0 * k as f64, 190.0, 64.0), row, look);
        }
    }
    s.across(&heads);
}

// ---- Lanes ---------------------------------------------------------------

/// A lane across: its name on a band at the left.
fn lane(s: &mut Sheet, (y, h, w): (f64, f64, f64), name: Words, dark: u32, light: u32) {
    s.card(
        (w / 2.0, y, w, h),
        NONE,
        Look::new(light, INK).edge(dark, 2.0),
    );
    s.card(
        (75.0, y, 150.0, h),
        name,
        Look::new(dark, WHITE).size(20.0).bold(),
    );
}

pub(super) fn purchase(s: &mut Sheet) {
    const W: f64 = 1200.0;
    lane(
        s,
        (90.0, 180.0, W),
        ("Empleado", "Employee"),
        0x1E_40AF,
        0xEF_F6FF,
    );
    lane(
        s,
        (270.0, 180.0, W),
        ("Jefatura", "Manager"),
        0x11_5E59,
        0xF0_FDFA,
    );
    lane(
        s,
        (450.0, 180.0, W),
        ("Compras", "Purchasing"),
        0x86_198F,
        0xFD_F4FF,
    );
    let look = |edge| Look::new(WHITE, INK).edge(edge, 2.5).round(8.0).size(18.0);
    s.wire = Wire::elbow(0x47_5569, 2.5);
    let ask = s.card(
        (270.0, 90.0, 180.0, 84.0),
        ("Solicitar compra", "Request purchase"),
        look(0x1E_40AF),
    );
    let review = s.card(
        (270.0, 270.0, 180.0, 84.0),
        ("Revisar presupuesto", "Review budget"),
        look(0x11_5E59),
    );
    let ok = s.put(
        Piece::Decision,
        (550.0, 270.0, 210.0, 130.0),
        ("¿Se aprueba?", "Approved?"),
        look(0x11_5E59).round(0.0),
    );
    let fix = s.card(
        (550.0, 90.0, 180.0, 84.0),
        ("Corregir solicitud", "Fix the request"),
        look(0x1E_40AF),
    );
    let quote = s.card(
        (550.0, 450.0, 180.0, 84.0),
        ("Pedir cotización", "Request a quote"),
        look(0x86_198F),
    );
    let buy = s.card(
        (800.0, 450.0, 180.0, 84.0),
        ("Emitir orden de compra", "Issue purchase order"),
        look(0x86_198F),
    );
    let get = s.put(
        Piece::Terminator,
        (1060.0, 90.0, 190.0, 84.0),
        ("Recibir producto", "Receive product"),
        look(0x1E_40AF).fill(0xDB_EAFE).bold(),
    );
    s.down(&[ask, review]);
    s.across(&[review, ok]);
    s.link((ok, TOP), (fix, BOTTOM), ("No", "No"));
    s.link((fix, LEFT), (ask, RIGHT), NONE);
    s.link((ok, BOTTOM), (quote, TOP), ("Sí", "Yes"));
    s.across(&[quote, buy]);
    s.link((buy, RIGHT), (get, BOTTOM), NONE);
}

/// Lanes down, one per team, on a dark board.
pub(super) fn release(s: &mut Sheet) {
    const PINK: u32 = 0xF4_72B6;
    const BLUE: u32 = 0x38_BDF8;
    const LIME: u32 = 0xA3_E635;
    let lanes: [(Words, u32); 3] = [
        (("Diseño", "Design"), PINK),
        (("Desarrollo", "Development"), BLUE),
        (("Calidad", "Quality"), LIME),
    ];
    let board = Look::new(0x03_0712, WHITE).round(24.0);
    s.card((460.0, 385.0, 950.0, 800.0), NONE, board);
    for (i, (name, color)) in lanes.into_iter().enumerate() {
        let x = 150.0 + 310.0 * i as f64;
        s.card(
            (x, 385.0, 300.0, 770.0),
            NONE,
            Look::new(0x11_1827, WHITE).round(18.0),
        );
        s.card(
            (x, 40.0, 260.0, 52.0),
            name,
            Look::new(color, 0x11_1827)
                .round(26.0)
                .font("Manrope")
                .size(21.0)
                .bold(),
        );
    }
    let look = |edge| {
        Look::new(0x1F_2937, 0xF9_FAFB)
            .edge(edge, 2.5)
            .round(12.0)
            .font("Manrope")
            .size(19.0)
    };
    const X: [f64; 3] = [150.0, 460.0, 770.0];
    s.wire = Wire::elbow(0xCB_D5E1, 2.5).font("Manrope");
    let sketch = s.card(
        (X[0], 140.0, 220.0, 80.0),
        ("Bocetos y prototipo", "Sketches and prototype"),
        look(PINK),
    );
    let guide = s.card(
        (X[0], 270.0, 220.0, 80.0),
        ("Guía de estilos", "Style guide"),
        look(PINK),
    );
    let code = s.card(
        (X[1], 270.0, 220.0, 80.0),
        ("Programar la función", "Code the feature"),
        look(BLUE),
    );
    let review = s.card(
        (X[1], 400.0, 220.0, 80.0),
        ("Revisión de código", "Code review"),
        look(BLUE),
    );
    let test = s.card(
        (X[2], 400.0, 220.0, 80.0),
        ("Ejecutar pruebas", "Run the tests"),
        look(LIME),
    );
    let ok = s.put(
        Piece::Decision,
        (X[2], 560.0, 220.0, 130.0),
        ("¿Todo bien?", "All good?"),
        look(LIME).round(0.0),
    );
    let fix = s.card(
        (X[1], 560.0, 200.0, 80.0),
        ("Corregir errores", "Fix the bugs"),
        look(BLUE),
    );
    let ship = s.put(
        Piece::Terminator,
        (X[2], 710.0, 220.0, 70.0),
        ("Publicar", "Release"),
        look(LIME).fill(0x36_5314).bold(),
    );
    s.down(&[sketch, guide]);
    s.across(&[guide, code]);
    s.down(&[code, review]);
    s.across(&[review, test]);
    s.down(&[test, ok]);
    s.link((ok, LEFT), (fix, RIGHT), ("No", "No"));
    s.link((fix, TOP), (review, BOTTOM), NONE);
    s.link((ok, BOTTOM), (ship, TOP), ("Sí", "Yes"));
}

/// Lanes of soft colour without borders.
pub(super) fn service(s: &mut Sheet) {
    const W: f64 = 1160.0;
    let lanes: [(Words, u32, u32); 4] = [
        (("Cliente", "Customer"), 0xFE_F3C7, 0x92_400E),
        (("Recepción", "Front desk"), 0xDC_FCE7, 0x16_6534),
        (("Técnico", "Technician"), 0xE0_E7FF, 0x37_30A3),
        (("Facturación", "Billing"), 0xFF_E4E6, 0x9F_1239),
    ];
    for (i, (name, light, dark)) in lanes.into_iter().enumerate() {
        let y = 65.0 + 145.0 * i as f64;
        s.card(
            (W / 2.0, y, W, 130.0),
            NONE,
            Look::new(light, dark).round(20.0),
        );
        s.text(
            (95.0, y, 160.0),
            name,
            Look::words(dark).font("Poppins").size(21.0).bold(),
        );
    }
    let look = |ink| {
        Look::new(WHITE, ink)
            .round(35.0)
            .font("Poppins")
            .size(17.0)
            .bold()
    };
    s.wire = Wire::elbow(0x57_534E, 3.0);
    let step = |s: &mut Sheet, x: f64, row: usize, words| {
        s.card(
            (x, 65.0 + 145.0 * row as f64, 200.0, 74.0),
            words,
            look(lanes[row].2),
        )
    };
    let call = step(s, 300.0, 0, ("Pide una reparación", "Asks for a repair"));
    let book = step(s, 300.0, 1, ("Agenda la visita", "Books the visit"));
    let visit = step(s, 560.0, 2, ("Repara el equipo", "Repairs the device"));
    let bill = step(s, 810.0, 3, ("Envía la factura", "Sends the invoice"));
    let pay = step(s, 1040.0, 0, ("Paga y califica", "Pays and rates"));
    s.down(&[call, book]);
    s.link((book, BOTTOM), (visit, LEFT), NONE);
    s.link((visit, BOTTOM), (bill, LEFT), NONE);
    s.link((bill, RIGHT), (pay, BOTTOM), NONE);
}

// ---- Hierarchies ---------------------------------------------------------

/// Joins `parent` to each of `children` below, without arrows.
fn below(s: &mut Sheet, parent: At, children: &[At]) {
    for child in children {
        s.link((parent, BOTTOM), (*child, TOP), NONE);
    }
}

pub(super) fn org_chart(s: &mut Sheet) {
    const X: [f64; 3] = [190.0, 570.0, 950.0];
    s.wire = Wire::elbow(0x94_A3B8, 3.0).plain();
    let look = |fill, ink| {
        Look::new(fill, ink)
            .round(12.0)
            .font("Montserrat")
            .size(19.0)
    };
    let head = s.card(
        (570.0, 50.0, 280.0, 90.0),
        ("Dirección general", "Chief executive"),
        look(0x1E_3A8A, WHITE).size(22.0).bold(),
    );
    let areas: [(Words, u32, u32, [Words; 2]); 3] = [
        (
            ("Operaciones", "Operations"),
            0x0E_7490,
            0xCF_FAFE,
            [("Producción", "Production"), ("Logística", "Logistics")],
        ),
        (
            ("Comercial", "Sales"),
            0xC2_410C,
            0xFF_EDD5,
            [("Ventas", "Accounts"), ("Marketing", "Marketing")],
        ),
        (
            ("Finanzas", "Finance"),
            0x6D_28D9,
            0xED_E9FE,
            [("Contabilidad", "Accounting"), ("Personal", "People")],
        ),
    ];
    for (x, (name, dark, light, teams)) in X.into_iter().zip(areas) {
        let area = s.card((x, 210.0, 240.0, 80.0), name, look(dark, WHITE).bold());
        below(s, head, &[area]);
        let teams = [(x - 92.0, teams[0]), (x + 92.0, teams[1])]
            .map(|(x, team)| s.card((x, 360.0, 168.0, 70.0), team, look(light, INK).size(18.0)));
        below(s, area, &teams);
    }
}

/// People as discs with their role below.
pub(super) fn team(s: &mut Sheet) {
    s.wire = Wire::elbow(BLACK, 3.0).plain();
    let person = |s: &mut Sheet, (x, y): (f64, f64), initials: &'static str, role: Words, fill| {
        let disc = Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .font("Poppins")
            .size(30.0)
            .bold();
        let disc = s.put(
            Piece::Circle,
            (x, y, 104.0, 104.0),
            (initials, initials),
            disc,
        );
        let tag = Look::new(WHITE, BLACK)
            .edge(BLACK, 3.0)
            .round(20.0)
            .font("Poppins")
            .size(17.0);
        (disc, s.card((x, y + 82.0, 210.0, 44.0), role, tag))
    };
    let lead = person(
        s,
        (490.0, 60.0),
        "AM",
        ("Dirección de arte", "Art direction"),
        0xFD_E047,
    );
    let team = [
        person(
            s,
            (120.0, 290.0),
            "LR",
            ("Ilustración", "Illustration"),
            0xF9_A8D4,
        ),
        person(
            s,
            (367.0, 290.0),
            "JP",
            ("Diseño web", "Web design"),
            0x93_C5FD,
        ),
        person(
            s,
            (613.0, 290.0),
            "SV",
            ("Redacción", "Copywriting"),
            0x86_EFAC,
        ),
        person(s, (860.0, 290.0), "NC", ("Animación", "Motion"), 0xFD_BA74),
    ];
    // From the tag of the lead to the disc of each one.
    below(s, lead.1, &team.map(|(disc, _)| disc));
}

/// A work breakdown: phases in columns, their tasks under them.
pub(super) fn breakdown(s: &mut Sheet) {
    const SLATE: u32 = 0x33_4155;
    s.wire = Wire::elbow(SLATE, 2.0).plain();
    let look = |fill, ink| Look::new(fill, ink).edge(SLATE, 2.0).size(18.0);
    let root = s.card(
        (540.0, 45.0, 300.0, 76.0),
        ("Proyecto: casa nueva", "Project: new house"),
        look(SLATE, WHITE).size(21.0).bold(),
    );
    let phases: [(Words, [Words; 3]); 4] = [
        (
            ("1. Planos", "1. Plans"),
            [
                ("1.1 Terreno", "1.1 Plot"),
                ("1.2 Diseño", "1.2 Design"),
                ("1.3 Permisos", "1.3 Permits"),
            ],
        ),
        (
            ("2. Obra", "2. Building"),
            [
                ("2.1 Cimientos", "2.1 Foundations"),
                ("2.2 Muros", "2.2 Walls"),
                ("2.3 Techo", "2.3 Roof"),
            ],
        ),
        (
            ("3. Redes", "3. Utilities"),
            [
                ("3.1 Agua", "3.1 Water"),
                ("3.2 Luz", "3.2 Power"),
                ("3.3 Internet", "3.3 Internet"),
            ],
        ),
        (
            ("4. Entrega", "4. Handover"),
            [
                ("4.1 Limpieza", "4.1 Cleaning"),
                ("4.2 Revisión", "4.2 Inspection"),
                ("4.3 Llaves", "4.3 Keys"),
            ],
        ),
    ];
    for (i, (name, tasks)) in phases.into_iter().enumerate() {
        let x = 120.0 + 280.0 * i as f64;
        let phase = s.card((x, 180.0, 230.0, 66.0), name, look(0xCB_D5E1, INK).bold());
        below(s, root, &[phase]);
        for (k, task) in tasks.into_iter().enumerate() {
            let task = s.card(
                (x + 25.0, 275.0 + 80.0 * k as f64, 180.0, 58.0),
                task,
                look(WHITE, INK),
            );
            s.link((phase, [0.08, 1.0]), (task, LEFT), NONE);
        }
    }
}

/// The pages of a website.
pub(super) fn site_map(s: &mut Sheet) {
    const GREEN: u32 = 0x15_803D;
    s.wire = Wire::elbow(GREEN, 2.5).plain();
    let look = Look::new(WHITE, 0x14_532D)
        .edge(GREEN, 3.0)
        .round(10.0)
        .font("DM Sans")
        .size(19.0);
    let home = s.card(
        (100.0, 280.0, 180.0, 80.0),
        ("Página de inicio", "Home page"),
        look.fill(GREEN).ink(WHITE).bold(),
    );
    let pages: [(Words, [Words; 2]); 3] = [
        (
            ("Tienda", "Shop"),
            [("Productos", "Products"), ("Carrito", "Cart")],
        ),
        (
            ("Nosotros", "About us"),
            [("Equipo", "Team"), ("Historia", "Story")],
        ),
        (
            ("Ayuda", "Help"),
            [("Preguntas", "Questions"), ("Contacto", "Contact")],
        ),
    ];
    for (i, (name, subs)) in pages.into_iter().enumerate() {
        let y = 90.0 + 190.0 * i as f64;
        let page = s.card((380.0, y, 180.0, 72.0), name, look.fill(0xDC_FCE7).bold());
        s.link((home, RIGHT), (page, LEFT), NONE);
        for (k, sub) in subs.into_iter().enumerate() {
            let sub = s.card((660.0, y - 45.0 + 90.0 * k as f64, 180.0, 64.0), sub, look);
            s.link((page, RIGHT), (sub, LEFT), NONE);
        }
    }
}

// ---- Ideas ---------------------------------------------------------------

/// A curved branch of `color` from `a` to `b`.
fn branch(s: &mut Sheet, color: u32, width: f64, a: (At, [f64; 2]), b: (At, [f64; 2])) {
    s.wire = Wire {
        route: LineRoute::Curved,
        ..Wire::elbow(color, width).plain()
    };
    s.link(a, b, NONE);
}

pub(super) fn mind_map(s: &mut Sheet) {
    let centre = s.put(
        Piece::Circle,
        (600.0, 300.0, 230.0, 150.0),
        ("Lanzar mi marca", "Launch my brand"),
        Look::new(0x31_2E81, WHITE)
            .font("Poppins")
            .size(24.0)
            .bold(),
    );
    let branches: [(Words, u32, [Words; 2], bool, f64); 4] = [
        (
            ("Público", "Audience"),
            0xDB_2777,
            [
                ("Edad y gustos", "Age and tastes"),
                ("Dónde compra", "Where they buy"),
            ],
            false,
            130.0,
        ),
        (
            ("Producto", "Product"),
            0x25_63EB,
            [("Diseño", "Design"), ("Precio", "Price")],
            false,
            470.0,
        ),
        (
            ("Difusión", "Promotion"),
            0xC2_410C,
            [("Redes sociales", "Social media"), ("Ferias", "Fairs")],
            true,
            130.0,
        ),
        (
            ("Recursos", "Resources"),
            0x04_7857,
            [("Dinero", "Money"), ("Equipo", "Team")],
            true,
            470.0,
        ),
    ];
    for (name, color, leaves, right, y) in branches {
        let side = if right { 1.0 } else { -1.0 };
        let (out, back) = if right { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
        let look = Look::new(color, WHITE)
            .round(30.0)
            .font("Poppins")
            .size(20.0)
            .bold();
        let node = s.card((600.0 + side * 260.0, y, 170.0, 60.0), name, look);
        branch(s, color, 5.0, (centre, out), (node, back));
        for (k, leaf) in leaves.into_iter().enumerate() {
            let look = Look::new(WHITE, INK)
                .edge(color, 3.0)
                .round(24.0)
                .font("Poppins")
                .size(17.0);
            let leaf = s.card(
                (
                    600.0 + side * 500.0,
                    y - 50.0 + 100.0 * k as f64,
                    190.0,
                    54.0,
                ),
                leaf,
                look,
            );
            branch(s, color, 3.0, (node, out), (leaf, back));
        }
    }
}

/// Concepts joined by arrows that say how they relate.
pub(super) fn concept_map(s: &mut Sheet) {
    const BROWN: u32 = 0x78_350F;
    let look = Look::new(0xFF_FBEB, BROWN)
        .edge(0xD9_7706, 3.0)
        .round(12.0)
        .font("Lato")
        .size(21.0)
        .bold();
    s.wire = Wire {
        size: 18.0,
        ..Wire::elbow(0x92_400E, 2.5).straight().font("Lato")
    };
    let plants = s.card(
        (460.0, 45.0, 200.0, 74.0),
        ("Plantas", "Plants"),
        look.fill(0xFD_E68A),
    );
    let light = s.card((110.0, 230.0, 200.0, 74.0), ("Luz solar", "Sunlight"), look);
    let leaves = s.card((460.0, 230.0, 200.0, 74.0), ("Hojas", "Leaves"), look);
    let oxygen = s.card((810.0, 230.0, 200.0, 74.0), ("Oxígeno", "Oxygen"), look);
    let sugar = s.card((460.0, 415.0, 200.0, 74.0), ("Glucosa", "Glucose"), look);
    let animals = s.card((810.0, 415.0, 200.0, 74.0), ("Animales", "Animals"), look);
    s.link((plants, BOTTOM), (leaves, TOP), ("tienen", "have"));
    s.link((plants, LEFT), (light, TOP), ("necesitan", "need"));
    s.link((plants, RIGHT), (oxygen, TOP), ("liberan", "release"));
    s.link((leaves, BOTTOM), (sugar, TOP), ("producen", "make"));
    s.link((sugar, RIGHT), (animals, LEFT), ("alimenta a", "feeds"));
    s.link(
        (oxygen, BOTTOM),
        (animals, TOP),
        ("respiran", "is breathed by"),
    );
}

/// Bubbles around a question.
pub(super) fn brainstorm(s: &mut Sheet) {
    let around: [(Words, u32); 6] = [
        (("Talleres", "Workshops"), 0xFE_CACA),
        (("Concurso", "Contest"), 0xFE_D7AA),
        (("Música en vivo", "Live music"), 0xFE_F08A),
        (("Comida local", "Local food"), 0xBB_F7D0),
        (("Mercado de arte", "Art market"), 0xBF_DBFE),
        (("Cine al aire libre", "Open-air cinema"), 0xDD_D6FE),
    ];
    let bubble = |fill| {
        Look::new(fill, BLACK)
            .edge(BLACK, 3.0)
            .font("Poppins")
            .size(18.0)
    };
    let middle = s.put(
        Piece::Circle,
        (420.0, 330.0, 220.0, 220.0),
        ("¿Qué hacemos en la feria?", "What shall we do at the fair?"),
        bubble(WHITE).size(21.0).bold(),
    );
    s.wire = Wire::elbow(BLACK, 3.0).straight().plain();
    for (i, (words, fill)) in around.into_iter().enumerate() {
        let turn = (60.0 * i as f64 - 90.0).to_radians();
        let (dx, dy) = (turn.cos(), turn.sin());
        let at = (420.0 + 270.0 * dx, 330.0 + 255.0 * dy, 150.0, 150.0);
        let idea = s.put(Piece::Circle, at, words, bubble(fill));
        // The rims that face each other, along the line of the middles.
        let along = (255.0 * dy).atan2(270.0 * dx);
        let rim = |k: f64| [0.5 + 0.5 * k * along.cos(), 0.5 + 0.5 * k * along.sin()];
        s.link((middle, rim(1.0)), (idea, rim(-1.0)), NONE);
    }
}

/// A question that opens into options, to the right.
pub(super) fn idea_tree(s: &mut Sheet) {
    let root = s.card(
        (130.0, 240.0, 220.0, 110.0),
        ("¿Cómo ahorrar energía?", "How can we save energy?"),
        Look::new(0x0F_172A, WHITE)
            .round(16.0)
            .font("Manrope")
            .size(22.0)
            .bold(),
    );
    let options: [(Words, u32, u32, [Words; 2]); 3] = [
        (
            ("En casa", "At home"),
            0x03_69A1,
            0xE0_F2FE,
            [
                ("Luces LED", "LED lights"),
                ("Aislar ventanas", "Insulate windows"),
            ],
        ),
        (
            ("En el trabajo", "At work"),
            0xB4_5309,
            0xFE_F3C7,
            [
                ("Apagar equipos", "Switch off devices"),
                ("Trabajo remoto", "Remote work"),
            ],
        ),
        (
            ("Al moverse", "On the move"),
            0x4D_7C0F,
            0xEC_FCCB,
            [("Bicicleta", "Bicycle"), ("Auto compartido", "Car sharing")],
        ),
    ];
    for (i, (name, dark, light, ideas)) in options.into_iter().enumerate() {
        let y = 70.0 + 170.0 * i as f64;
        let look = Look::new(dark, WHITE)
            .round(12.0)
            .font("Manrope")
            .size(19.0)
            .bold();
        let option = s.card((420.0, y, 180.0, 64.0), name, look);
        branch(s, dark, 4.0, (root, RIGHT), (option, LEFT));
        for (k, idea) in ideas.into_iter().enumerate() {
            let look = Look::new(light, INK).round(12.0).font("Manrope").size(18.0);
            let idea = s.card((710.0, y - 38.0 + 76.0 * k as f64, 230.0, 58.0), idea, look);
            branch(s, dark, 3.0, (option, RIGHT), (idea, LEFT));
        }
    }
}
