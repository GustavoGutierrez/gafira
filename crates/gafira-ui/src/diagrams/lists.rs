//! Lists (spec 177): the same block of an icon or a number, a title and a
//! few words, over and over. All the parts of an item go together and in the
//! same order in each, so one more can be added ([`super::items`]).

use super::sheet::{Look, NONE, Sheet, Words};
use crate::shapes::Piece;

const INK: u32 = 0x1E_293B;
const SOFT: u32 = 0x47_5569;
const WHITE: u32 = 0xFF_FFFF;

/// The icon, the title, the words and the colour of an item.
type Item = (&'static str, Words, Words, u32);

const NUMBERS: [Words; 6] = [
    ("1", "1"),
    ("2", "2"),
    ("3", "3"),
    ("4", "4"),
    ("5", "5"),
    ("6", "6"),
];

fn head(ink: u32, size: f64) -> Look {
    Look::words(ink).font("Montserrat").size(size).bold()
}

fn body(size: f64) -> Look {
    Look::words(SOFT).size(size)
}

/// Numbered steps, one under the other.
pub(super) fn steps(s: &mut Sheet) {
    let all: [(Words, Words, u32); 4] = [
        (
            ("Elige un objetivo", "Choose a goal"),
            (
                "Uno solo, claro y que se pueda medir.",
                "Just one, clear and easy to measure.",
            ),
            0x1D_4ED8,
        ),
        (
            ("Divide el trabajo", "Split the work"),
            (
                "Haz una lista de tareas de un día.",
                "Write a list of one-day tasks.",
            ),
            0x0F_766E,
        ),
        (
            ("Empieza por poco", "Start small"),
            (
                "Termina la primera tarea hoy mismo.",
                "Finish the first task this very day.",
            ),
            0xB4_5309,
        ),
        (
            ("Revisa y ajusta", "Review and adjust"),
            (
                "Mira cada semana qué puedes mejorar.",
                "See every week what you can improve.",
            ),
            0xBE_185D,
        ),
    ];
    for (i, (title, words, color)) in all.into_iter().enumerate() {
        let y = 150.0 * i as f64;
        let look = Look::new(color, WHITE).font("Montserrat").size(42.0).bold();
        s.put(Piece::Circle, (50.0, y, 100.0, 100.0), NUMBERS[i], look);
        s.text((410.0, y - 22.0, 560.0), title, head(INK, 30.0).left());
        s.text((410.0, y + 22.0, 560.0), words, body(22.0).left());
    }
}

/// Tips: an icon, a title and a line each.
pub(super) fn tips(s: &mut Sheet) {
    let all: [Item; 5] = [
        (
            "moon",
            ("Duerme bien", "Sleep well"),
            (
                "Acuéstate siempre a la misma hora.",
                "Go to bed at the same time each night.",
            ),
            0x43_38CA,
        ),
        (
            "droplet",
            ("Bebe agua", "Drink water"),
            (
                "Ten un vaso siempre a la vista.",
                "Keep a glass always in sight.",
            ),
            0x03_69A1,
        ),
        (
            "walk",
            ("Muévete", "Keep moving"),
            (
                "Camina media hora todos los días.",
                "Walk for half an hour every day.",
            ),
            0x15_803D,
        ),
        (
            "apple",
            ("Come variado", "Eat a mix"),
            (
                "Llena medio plato con verduras.",
                "Fill half your plate with vegetables.",
            ),
            0xB9_1C1C,
        ),
        (
            "users",
            ("Comparte", "Share time"),
            ("Llama a alguien que quieres.", "Call somebody you love."),
            0xA2_1CAF,
        ),
    ];
    for (i, (icon, title, words, color)) in all.into_iter().enumerate() {
        let y = 125.0 * i as f64;
        s.card(
            (45.0, y, 90.0, 90.0),
            NONE,
            Look::new(color, WHITE).round(24.0),
        );
        s.icon(icon, (45.0, y, 48.0), WHITE);
        s.text((400.0, y - 20.0, 560.0), title, head(INK, 28.0).left());
        s.text((400.0, y + 20.0, 560.0), words, body(21.0).left());
    }
}

/// Cards of an icon, a title and two lines, three across.
pub(super) fn cards(s: &mut Sheet) {
    let all: [Item; 6] = [
        (
            "bulb",
            ("Ideas", "Ideas"),
            ("Propuestas claras para empezar", "Clear proposals to begin"),
            0xB4_5309,
        ),
        (
            "target",
            ("Metas", "Goals"),
            ("Un resultado para cada mes", "One result for every month"),
            0xBE_123C,
        ),
        (
            "users",
            ("Equipo", "Team"),
            ("Personas que se ayudan", "People who help each other"),
            0x1D_4ED8,
        ),
        (
            "calendar",
            ("Fechas", "Dates"),
            (
                "Un calendario que se cumple",
                "A calendar that everyone keeps",
            ),
            0x0F_766E,
        ),
        (
            "message",
            ("Diálogo", "Dialogue"),
            ("Respuestas en un solo día", "Clear answers within one day"),
            0x7E_22CE,
        ),
        (
            "award",
            ("Calidad", "Quality"),
            ("Revisión antes de entregar", "A review before delivery"),
            0x15_803D,
        ),
    ];
    for (i, (icon, title, words, color)) in all.into_iter().enumerate() {
        let (x, y) = (300.0 * (i % 3) as f64, 290.0 * (i / 3) as f64);
        s.card(
            (x, y, 276.0, 266.0),
            NONE,
            Look::new(0xF1_F5F9, INK).round(22.0),
        );
        s.put(
            Piece::Circle,
            (x, y - 68.0, 84.0, 84.0),
            NONE,
            Look::new(color, WHITE),
        );
        s.icon(icon, (x, y - 68.0, 44.0), WHITE);
        s.text((x, y + 12.0, 240.0), title, head(INK, 27.0));
        s.text((x, y + 74.0, 224.0), words, body(20.0));
    }
}

/// Large numbers over a title and two lines, two across.
pub(super) fn numbers(s: &mut Sheet) {
    let all: [(Words, Words, Words, u32); 4] = [
        (
            ("01", "01"),
            ("Escucha", "Listen"),
            (
                "Pregunta qué necesita cada persona.",
                "Ask every person what they really need.",
            ),
            0xC2_410C,
        ),
        (
            ("02", "02"),
            ("Diseña", "Design"),
            (
                "Dibuja varias soluciones y elige la mejor.",
                "Draw several solutions and pick the best.",
            ),
            0x0E_7490,
        ),
        (
            ("03", "03"),
            ("Prueba", "Test"),
            (
                "Enséñala pronto y toma nota de todo.",
                "Show it early and write down what you see.",
            ),
            0x6D_28D9,
        ),
        (
            ("04", "04"),
            ("Mejora", "Improve"),
            (
                "Corrige lo importante y vuelve a probar.",
                "Fix what matters most and test it again.",
            ),
            0x15_803D,
        ),
    ];
    for (i, (number, title, words, color)) in all.into_iter().enumerate() {
        let (x, y) = (440.0 * (i % 2) as f64, 270.0 * (i / 2) as f64);
        s.card(
            (x, y - 112.0, 380.0, 6.0),
            NONE,
            Look::new(color, WHITE).round(3.0),
        );
        s.text((x, y - 56.0, 380.0), number, head(INK, 66.0).left());
        s.text((x, y + 8.0, 380.0), title, head(INK, 29.0).left());
        s.text((x, y + 66.0, 380.0), words, body(22.0).left());
    }
}

/// Steps side by side: an icon, a title and two lines.
pub(super) fn row(s: &mut Sheet) {
    let all: [Item; 4] = [
        (
            "phone",
            ("Pide", "Order"),
            (
                "Escríbenos o llama cuando quieras",
                "Write or call us at any time",
            ),
            0x1D_4ED8,
        ),
        (
            "check",
            ("Confirma", "Confirm"),
            (
                "Revisa el precio y la fecha",
                "Check the price and the date",
            ),
            0x7E_22CE,
        ),
        (
            "truck",
            ("Recibe", "Receive"),
            ("Lo llevamos hasta tu puerta", "We bring it to your door"),
            0xBE_185D,
        ),
        (
            "heart",
            ("Disfruta", "Enjoy"),
            ("Cuéntanos cómo te fue después", "Tell us later how it went"),
            0xB9_1C1C,
        ),
    ];
    for (i, (icon, title, words, color)) in all.into_iter().enumerate() {
        let x = 270.0 * i as f64;
        s.put(
            Piece::Circle,
            (x, 0.0, 140.0, 140.0),
            NONE,
            Look::new(color, WHITE),
        );
        s.icon(icon, (x, 0.0, 68.0), WHITE);
        s.text((x, 108.0, 240.0), title, head(INK, 29.0));
        s.text((x, 168.0, 230.0), words, body(21.0));
    }
}

/// What is done, each thing in a band with its mark.
pub(super) fn checklist(s: &mut Sheet) {
    let all: [Words; 5] = [
        ("Reservar el lugar", "Book the venue"),
        ("Enviar las invitaciones", "Send the invitations"),
        ("Confirmar la comida", "Confirm the food"),
        ("Preparar la música", "Get the music ready"),
        ("Decorar la entrada", "Decorate the entrance"),
    ];
    for (i, words) in all.into_iter().enumerate() {
        let y = 100.0 * i as f64;
        s.card(
            (330.0, y, 660.0, 82.0),
            NONE,
            Look::new(0xEC_FDF5, INK).round(18.0),
        );
        s.put(
            Piece::Circle,
            (50.0, y, 50.0, 50.0),
            NONE,
            Look::new(0x04_7857, WHITE),
        );
        s.icon("check", (50.0, y, 22.0), WHITE);
        s.text((370.0, y, 540.0), words, head(INK, 26.0).left());
    }
}

/// Bands of colour with a number at one end.
pub(super) fn bands(s: &mut Sheet) {
    let all: [(Words, u32); 5] = [
        (
            ("Apaga las luces que no usas", "Turn off unused lights"),
            0x9A_3412,
        ),
        (
            ("Lava la ropa con agua fría", "Wash clothes in cold water"),
            0x85_4D0E,
        ),
        (
            ("Aprovecha la luz del día", "Make the most of daylight"),
            0x3F_6212,
        ),
        (
            ("Desconecta los cargadores", "Unplug your chargers"),
            0x11_5E59,
        ),
        (
            ("Tapa las ollas al cocinar", "Cover the pots as you cook"),
            0x1E_40AF,
        ),
    ];
    for (i, (words, color)) in all.into_iter().enumerate() {
        let y = 110.0 * i as f64;
        s.card(
            (380.0, y, 760.0, 92.0),
            NONE,
            Look::new(color, WHITE).round(46.0),
        );
        let look = Look::new(WHITE, INK).font("Montserrat").size(32.0).bold();
        s.put(Piece::Circle, (46.0, y, 72.0, 72.0), NUMBERS[i], look);
        s.text((420.0, y, 600.0), words, head(WHITE, 27.0).left());
    }
}

/// Reasons in two columns, an icon beside each.
pub(super) fn reasons(s: &mut Sheet) {
    let all: [Item; 6] = [
        (
            "rocket",
            ("Rápido", "Fast"),
            ("Listo en pocos minutos", "Ready in a few minutes"),
            0xC2_410C,
        ),
        (
            "shield-check",
            ("Seguro", "Safe"),
            ("Tus datos son solo tuyos", "Your data stay yours"),
            0x15_803D,
        ),
        (
            "leaf",
            ("Sostenible", "Sustainable"),
            ("Materiales reciclados", "Recycled materials"),
            0x4D_7C0F,
        ),
        (
            "headset",
            ("Cercano", "Close"),
            ("Te atiende una persona", "A person answers you"),
            0x1D_4ED8,
        ),
        (
            "clock",
            ("Puntual", "On time"),
            ("Entregas en la fecha", "Delivered on the date"),
            0x7E_22CE,
        ),
        (
            "star",
            ("Valorado", "Well rated"),
            ("Clientes que regresan", "Customers who return"),
            0xB4_5309,
        ),
    ];
    for (i, (icon, title, words, color)) in all.into_iter().enumerate() {
        let (x, y) = (470.0 * (i % 2) as f64, 140.0 * (i / 2) as f64);
        s.icon(icon, (x, y, 68.0), color);
        s.text((x + 230.0, y - 20.0, 340.0), title, head(INK, 28.0).left());
        s.text((x + 230.0, y + 20.0, 340.0), words, body(21.0).left());
    }
}
