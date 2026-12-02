//! Certificates on A4 landscape, each with a seal: the picture of a
//! medal with its ribbons, in gold, blue, green or navy and gold.

use super::kit::*;
use super::*;

/// Where the middle of the disc lies in the picture of each kind of
/// seal, as a share of its box: the ribbons hang under it, so it is not
/// the middle of the picture. The seals of every colour share them.
const RIBBON_DISC: (f64, f64) = (0.503, 0.4);
const LAUREL_DISC: (f64, f64) = (0.5, 0.427);
const ROSETTE_DISC: (f64, f64) = (0.495, 0.415);

const GOLD: &str = "#C9A227";
const GOLD_DEEP: &str = "#A47C1B";
const GREY: &str = "#5B6472";

/// A signature: a name written by hand over a line, and under it who
/// signs and as what, centred in `w` from `x`; the line is at `y`.
fn signature(
    d: &mut Doc,
    p: &mut Page,
    at: (f64, f64, f64),
    who: (&str, &str, &str),
    (ink, line): (&'static str, &'static str),
) {
    signature_on(d, p, at, who, (ink, line, GREY));
}

/// [`signature`] with the colour of the line that says as what: on a
/// dark page the grey of a white one does not read.
fn signature_on(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    (hand, name, role): (&str, &str, &str),
    (ink, line, soft): (&'static str, &'static str, &'static str),
) {
    d.text(
        p,
        (x, y - 54.0, w),
        hand,
        font("Mr Dafoe", 34.0, ink).center().line(1.0),
    );
    block(d, p, (x, y, w, 1.5), line, 0.0);
    d.text(
        p,
        (x, y + 9.0, w),
        name,
        font("Montserrat", 13.0, ink).bold().center().spaced(60.0),
    );
    d.text(
        p,
        (x, y + 30.0, w),
        role,
        font("Montserrat", 11.0, soft).center(),
    );
}

pub(super) fn gold_navy(l: Lang) -> Document {
    const NAVY: &str = "#0F2A43";
    let mut d = Doc::new();
    d.page(A4H, solid(WHITE), |d, p| {
        block(d, p, (AW - 250.0, 0.0, 170.0, AH), NAVY, 0.0);
        block(d, p, (AW - 256.0, 0.0, 4.0, AH), GOLD, 0.0);
        block(d, p, (AW - 80.0, 0.0, 4.0, AH), GOLD, 0.0);
        d.frame(p, (22.0, 22.0, AW - 44.0, AH - 44.0), GOLD, 5.0, 0.0);
        Doc::lock_last(p);
        d.frame(p, (36.0, 36.0, AW - 72.0, AH - 72.0), "#E3C766", 1.5, 0.0);
        Doc::lock_last(p);
        slab(
            d,
            p,
            (74.0, 22.0, 62.0, 118.0),
            GOLD,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 0.78), (0.0, 1.0)],
        );
        let (x, w) = (150.0, AW - 440.0);
        d.text(
            p,
            (x, 118.0, w),
            l.pick("CERTIFICADO", "CERTIFICATE"),
            font("Alice", 64.0, NAVY).center().spaced(150.0),
        );
        d.text(
            p,
            (x, 212.0, w),
            l.pick("DE RECONOCIMIENTO", "OF RECOGNITION"),
            font("Montserrat", 20.0, GOLD_DEEP)
                .bold()
                .center()
                .spaced(300.0),
        );
        d.text(
            p,
            (x, 268.0, w),
            l.pick("OTORGADO A", "AWARDED TO"),
            font("Montserrat", 13.0, GREY).center().spaced(300.0),
        );
        d.text(
            p,
            (x, 292.0, w),
            "Valeria Montoya",
            font("Great Vibes", 84.0, NAVY).center().line(1.0),
        );
        block(d, p, (x + 130.0, 412.0, w - 260.0, 1.5), GOLD, 0.0);
        d.text(
            p,
            (x, 432.0, w),
            l.pick(
                "Por haber completado satisfactoriamente el diplomado\nen Gestión de Proyectos, con una intensidad de 120 horas.",
                "For successfully completing the diploma course\nin Project Management, with a workload of 120 hours.",
            ),
            font("Montserrat", 14.0, GREY).center().line(1.5),
        );
        d.text(
            p,
            (x, 512.0, w),
            l.pick("Medellín, 14 de marzo de 2026", "Medellín, 14 March 2026"),
            font("Montserrat", 14.0, GOLD_DEEP).bold().center(),
        );
        signature(
            d,
            p,
            (x + 50.0, 650.0, 230.0),
            ("R. Peña", "RICARDO PEÑA", l.pick("Coordinador", "Coordinator")),
            (NAVY, GOLD),
        );
        signature(
            d,
            p,
            (x + w - 280.0, 650.0, 230.0),
            (
                "Lucía A.",
                "LUCÍA ARANGO",
                l.pick("Directora general", "Managing director"),
            ),
            (NAVY, GOLD),
        );
        // The seal sits on the left edge of the band.
        d.image_on(p, (AW - 250.0, 330.0, 240.0), "seal-ribbon", RIBBON_DISC);
    });
    d.document()
}

pub(super) fn teal_diamonds(l: Lang) -> Document {
    const DEEP: &str = "#0E3B43";
    const TEAL: &str = "#1F6F78";
    const AQUA: &str = "#5FA8A0";
    let mut d = Doc::new();
    d.page(A4H, solid(WHITE), |d, p| {
        let band = 360.0;
        block(d, p, (0.0, 0.0, band, AH), DEEP, 0.0);
        // Three squares on a corner, evenly down the edge of the band and
        // each of a tone of its own: half on the band, half on the page.
        let side = 150.0;
        for (i, fill) in [TEAL, AQUA, TEAL].into_iter().enumerate() {
            let cy = AH * (2.0 * i as f64 + 1.0) / 6.0;
            block(
                d,
                p,
                (band - side / 2.0, cy - side / 2.0, side, side),
                fill,
                18.0,
            );
            Doc::turn_last(p, 45.0);
        }
        // The seal on the band, level with the middle square.
        d.image_on(p, (132.0, AH / 2.0, 250.0), "seal-laurel", LAUREL_DISC);
        let (x, w) = (540.0, AW - 610.0);
        d.text(
            p,
            (x, 108.0, w),
            l.pick("CERTIFICADO", "CERTIFICATE"),
            font("DM Serif Display", 58.0, DEEP).center().spaced(100.0),
        );
        d.text(
            p,
            (x, 192.0, w),
            l.pick("DE EXCELENCIA", "OF EXCELLENCE"),
            font("Montserrat", 20.0, GOLD_DEEP)
                .bold()
                .center()
                .spaced(300.0),
        );
        d.text(
            p,
            (x, 250.0, w),
            l.pick("Otorgado a", "Awarded to"),
            font("Montserrat", 14.0, GREY).center(),
        );
        d.text(
            p,
            (x, 274.0, w),
            "Mateo Cardona",
            font("Great Vibes", 80.0, DEEP).center().line(1.0),
        );
        block(d, p, (x + 60.0, 390.0, w - 120.0, 2.0), GOLD, 0.0);
        d.text(
            p,
            (x, 410.0, w),
            l.pick(
                "Por su destacado desempeño en el programa de\nLiderazgo y Trabajo en Equipo, modalidad virtual.",
                "For an outstanding performance in the programme\nLeadership and Teamwork, held online.",
            ),
            font("Montserrat", 14.0, GREY).center().line(1.5),
        );
        d.text(
            p,
            (x, 490.0, w),
            l.pick("8 de agosto de 2026", "8 August 2026"),
            font("Montserrat", 14.0, GOLD_DEEP).bold().center(),
        );
        signature(
            d,
            p,
            (x + 10.0, 650.0, 220.0),
            ("Elena S.", "ELENA SUÁREZ", l.pick("Coordinadora", "Coordinator")),
            (DEEP, GOLD),
        );
        signature(
            d,
            p,
            (x + w - 230.0, 650.0, 220.0),
            (
                "G. Tovar",
                "GERMÁN TOVAR",
                l.pick("Director general", "Managing director"),
            ),
            (DEEP, GOLD),
        );
    });
    d.document()
}

pub(super) fn blue_record(l: Lang) -> Document {
    const BLUE: &str = "#1E4FD8";
    const SKY: &str = "#6C97FF";
    const NIGHT: &str = "#12339A";
    const INK_BLUE: &str = "#14213D";
    let mut d = Doc::new();
    d.page(A4H, solid("#EAF1FF"), |d, p| {
        // Bands on the two corners, the lightest under the others.
        for (w, h, fill) in [
            (560.0, 400.0, SKY),
            (460.0, 330.0, BLUE),
            (300.0, 215.0, NIGHT),
        ] {
            slab(
                d,
                p,
                (AW - w, 0.0, w, h),
                fill,
                &[(0.3, 0.0), (1.0, 0.0), (1.0, 1.0)],
            );
            slab(
                d,
                p,
                (0.0, AH - h, w, h),
                fill,
                &[(0.0, 0.0), (0.7, 1.0), (0.0, 1.0)],
            );
        }
        veil(d, p, (72.0, 66.0, AW - 132.0, AH - 120.0), "#0B1E5B", 0.14);
        block(d, p, (60.0, 54.0, AW - 120.0, AH - 108.0), WHITE, 6.0);
        let (x, w) = (60.0, AW - 120.0);
        d.text(
            p,
            (x, 118.0, w),
            l.pick(
                "El Instituto Andino de Formación otorga la presente",
                "The Andean Training Institute awards this",
            ),
            font("Montserrat", 15.0, GREY).center(),
        );
        d.text(
            p,
            (x, 150.0, w),
            l.pick("CONSTANCIA", "CERTIFICATE"),
            font("Montserrat", 58.0, BLUE).bold().center().spaced(250.0),
        );
        d.text(
            p,
            (x, 262.0, w),
            l.pick(
                "De participación y terminación oportuna del curso de\nespecialidad en Comunicación Empresarial a:",
                "Of attendance and timely completion of the specialist\ncourse in Business Communication to:",
            ),
            font("Lato", 16.0, GREY).italic().center().line(1.5),
        );
        d.text(
            p,
            (x, 354.0, w),
            "Camila Restrepo",
            font("Montserrat", 36.0, INK_BLUE).center().line(1.0),
        );
        block(d, p, (AW / 2.0 - 220.0, 412.0, 440.0, 1.5), INK_BLUE, 0.0);
        d.text(
            p,
            (x, 426.0, w),
            l.pick("21 de junio de 2026", "21 June 2026"),
            font("Lato", 15.0, GREY).center(),
        );
        signature(
            d,
            p,
            (AW / 2.0 - 130.0, 580.0, 260.0),
            (
                "T. Duarte",
                "TOMÁS DUARTE",
                l.pick("Director académico", "Academic director"),
            ),
            (INK_BLUE, BLUE),
        );
        d.image_on(p, (AW - 250.0, 520.0, 190.0), "seal-royal-laurel", LAUREL_DISC);
    });
    d.document()
}

pub(super) fn attendance(l: Lang) -> Document {
    const NAVY: &str = "#12305A";
    const ROYAL: &str = "#1F5FA8";
    const SKY: &str = "#7FB3E6";
    const SKY_DEEP: &str = "#3F86C9";
    let mut d = Doc::new();
    d.page(A4H, solid(WHITE), |d, p| {
        for (cx, cy) in [(-10.0, -10.0), (AW + 10.0, AH + 10.0)] {
            d.ring(p, (cx - 345.0, cy - 345.0, 690.0, 690.0), SKY, 10.0);
            Doc::lock_last(p);
            disc(d, p, (cx - 310.0, cy - 310.0, 620.0, 620.0), NAVY);
            disc(d, p, (cx - 190.0, cy - 190.0, 380.0, 380.0), ROYAL);
        }
        d.image_on(p, (AW - 200.0, 190.0, 250.0), "seal-blue-rosette", ROSETTE_DISC);
        let (x, w) = (0.0, AW);
        d.text(
            p,
            (x, 120.0, w),
            l.pick("CERTIFICADO DE", "CERTIFICATE OF"),
            font("Montserrat", 32.0, SKY_DEEP).center().spaced(80.0),
        );
        d.text(
            p,
            (x, 162.0, w),
            l.pick("ASISTENCIA", "ATTENDANCE"),
            font("Montserrat", 56.0, NAVY).bold().center().spaced(60.0),
        );
        d.text(
            p,
            (x, 270.0, w),
            l.pick("OTORGADO A:", "AWARDED TO:"),
            font("Montserrat", 13.0, GREY).center().spaced(250.0),
        );
        d.text(
            p,
            (x, 298.0, w),
            "Santiago Rivas",
            font("Kaushan Script", 66.0, ROYAL).center().line(1.0),
        );
        block(d, p, (AW / 2.0 - 260.0, 400.0, 520.0, 1.5), NAVY, 0.0);
        d.text(
            p,
            (x, 420.0, w),
            l.pick(
                "Por haber participado con entusiasmo y compromiso en el taller\n«Comunicación efectiva y trabajo en equipo», de 16 horas.",
                "For taking part with enthusiasm and commitment in the workshop\n“Effective communication and teamwork”, of 16 hours.",
            ),
            font("Montserrat", 14.0, GREY).center().line(1.5),
        );
        d.text(
            p,
            (x, 500.0, w),
            l.pick("12 DE JULIO DE 2026", "12 JULY 2026"),
            font("Montserrat", 14.0, SKY_DEEP)
                .bold()
                .center()
                .spaced(120.0),
        );
        signature(
            d,
            p,
            (AW / 2.0 - 320.0, 650.0, 230.0),
            (
                "Irene S.",
                "IRENE SALGADO",
                l.pick("Directora general", "Managing director"),
            ),
            (NAVY, NAVY),
        );
        signature(
            d,
            p,
            (AW / 2.0 + 10.0, 650.0, 230.0),
            (
                "N. Prada",
                "NICOLÁS PRADA",
                l.pick("Talento humano", "Human resources"),
            ),
            (NAVY, NAVY),
        );
    });
    d.document()
}

pub(super) fn burgundy(l: Lang) -> Document {
    const WINE: &str = "#6E1423";
    const CREAM: &str = "#FBF6EC";
    let mut d = Doc::new();
    d.page(A4H, solid(CREAM), |d, p| {
        for (side, fill) in [(262.0, GOLD), (230.0, WINE)] {
            slab(
                d,
                p,
                (0.0, 0.0, side, side),
                fill,
                &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            );
            slab(
                d,
                p,
                (AW - side, AH - side, side, side),
                fill,
                &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            );
        }
        d.frame(p, (30.0, 30.0, AW - 60.0, AH - 60.0), GOLD, 2.0, 0.0);
        Doc::lock_last(p);
        let (x, w) = (0.0, AW);
        d.text(
            p,
            (x, 118.0, w),
            l.pick("CERTIFICADO DE", "CERTIFICATE OF"),
            font("Montserrat", 18.0, GOLD_DEEP)
                .bold()
                .center()
                .spaced(400.0),
        );
        d.text(
            p,
            (x, 150.0, w),
            l.pick("RECONOCIMIENTO", "RECOGNITION"),
            font("DM Serif Display", 64.0, WINE).center().spaced(80.0),
        );
        d.text(
            p,
            (x, 258.0, w),
            l.pick("a Daniela Ospina", "to Daniela Ospina"),
            font("Great Vibes", 72.0, GOLD_DEEP).center().line(1.0),
        );
        block(d, p, (AW / 2.0 - 280.0, 368.0, 560.0, 1.5), WINE, 0.0);
        d.text(
            p,
            (x, 388.0, w),
            l.pick(
                "POR HABER CONCLUIDO EXITOSAMENTE EL DIPLOMADO EN MARKETING\nY COMUNICACIÓN DIGITAL, EN MODALIDAD EN LÍNEA.",
                "FOR SUCCESSFULLY COMPLETING THE DIPLOMA COURSE IN MARKETING\nAND DIGITAL COMMUNICATION, HELD ONLINE.",
            ),
            font("Montserrat", 13.0, GREY)
                .center()
                .line(1.6)
                .spaced(80.0),
        );
        d.text(
            p,
            (x, 464.0, w),
            l.pick("30 de septiembre de 2026", "30 September 2026"),
            font("Lato", 15.0, GOLD_DEEP).bold().center(),
        );
        signature(
            d,
            p,
            (AW / 2.0 - 390.0, 650.0, 230.0),
            (
                "H. Ruiz",
                "HERNÁN RUIZ",
                l.pick("Miembro del consejo", "Board member"),
            ),
            (WINE, GOLD),
        );
        signature(
            d,
            p,
            (AW / 2.0 + 160.0, 650.0, 230.0),
            (
                "Paula J.",
                "PAULA JIMÉNEZ",
                l.pick("Directora académica", "Academic director"),
            ),
            (WINE, GOLD),
        );
        // The seal between the two signatures, on the axis of the page.
        d.image_on(p, (AW / 2.0, 592.0, 210.0), "seal-rosette", ROSETTE_DISC);
    });
    d.document()
}

/// A rule with a small square on its corner in the middle: what goes
/// under a title.
fn flourish(d: &mut Doc, p: &mut Page, (cx, y, half): (f64, f64, f64), fill: &str) {
    block(d, p, (cx - half, y, half - 16.0, 1.5), fill, 0.0);
    block(d, p, (cx + 16.0, y, half - 16.0, 1.5), fill, 0.0);
    block(d, p, (cx - 5.0, y - 4.25, 10.0, 10.0), fill, 0.0);
    Doc::turn_last(p, 45.0);
}

pub(super) fn recognition_green(l: Lang) -> Document {
    const PINE: &str = "#1F3D36";
    const LEAF: &str = "#2F7D5B";
    const SAGE: &str = "#9DB8A8";
    let mut d = Doc::new();
    d.page(A4H, solid("#FAFAF5"), |d, p| {
        // Soft corners under the frame.
        for (x, y, points) in [
            (0.0, 0.0, [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
            (AW - 210.0, AH - 210.0, [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ] {
            slab(d, p, (x, y, 210.0, 210.0), "#E4EEE6", &points);
        }
        d.frame(p, (24.0, 24.0, AW - 48.0, AH - 48.0), PINE, 4.0, 0.0);
        Doc::lock_last(p);
        d.frame(p, (38.0, 38.0, AW - 76.0, AH - 76.0), SAGE, 1.2, 0.0);
        Doc::lock_last(p);
        // A square on its corner at each corner of the inner frame.
        for (cx, cy) in [
            (38.0, 38.0),
            (AW - 38.0, 38.0),
            (38.0, AH - 38.0),
            (AW - 38.0, AH - 38.0),
        ] {
            block(d, p, (cx - 9.0, cy - 9.0, 18.0, 18.0), LEAF, 0.0);
            Doc::turn_last(p, 45.0);
        }
        let (x, w) = (0.0, AW);
        d.text(
            p,
            (x, 98.0, w),
            l.pick("CERTIFICADO", "CERTIFICATE"),
            font("DM Serif Display", 66.0, PINE).center().spaced(120.0),
        );
        d.text(
            p,
            (x, 190.0, w),
            l.pick("DE RECONOCIMIENTO", "OF RECOGNITION"),
            font("Montserrat", 19.0, LEAF).bold().center().spaced(300.0),
        );
        flourish(d, p, (AW / 2.0, 240.0, 150.0), LEAF);
        d.text(
            p,
            (x, 262.0, w),
            l.pick("Se otorga a", "Presented to"),
            font("Montserrat", 15.0, GREY).center(),
        );
        d.text(
            p,
            (x, 286.0, w),
            "Daniel Ortega",
            font("Great Vibes", 84.0, PINE).center().line(1.0),
        );
        block(d, p, (AW / 2.0 - 230.0, 404.0, 460.0, 1.5), LEAF, 0.0);
        d.text(
            p,
            (x, 424.0, w),
            l.pick(
                "Por su compromiso y su excelente trabajo durante el año.",
                "For outstanding commitment and work throughout the year.",
            ),
            font("Montserrat", 15.0, GREY).center(),
        );
        d.text(
            p,
            (x, 462.0, w),
            l.pick("Bogotá, 5 de diciembre de 2026", "Bogotá, 5 December 2026"),
            font("Montserrat", 13.0, LEAF).bold().center(),
        );
        signature(
            d,
            p,
            (AW / 2.0 - 390.0, 650.0, 230.0),
            (
                "M. Rojas",
                "MARCELA ROJAS",
                l.pick("Gerente general", "General manager"),
            ),
            (PINE, LEAF),
        );
        signature(
            d,
            p,
            (AW / 2.0 + 160.0, 650.0, 230.0),
            (
                "E. Pardo",
                "ESTEBAN PARDO",
                l.pick("Jefe de área", "Head of department"),
            ),
            (PINE, LEAF),
        );
        d.image_on(
            p,
            (AW / 2.0, 588.0, 210.0),
            "seal-green-laurel",
            LAUREL_DISC,
        );
    });
    d.document()
}

pub(super) fn diploma_navy(l: Lang) -> Document {
    const NAVY: &str = "#14213D";
    let mut d = Doc::new();
    d.page(A4H, solid(WHITE), |d, p| {
        for (y, line, thin) in [(0.0, 64.0, 76.0), (AH - 64.0, -4.0, -14.0)] {
            block(d, p, (0.0, y, AW, 64.0), NAVY, 0.0);
            block(d, p, (0.0, y + line, AW, 4.0), GOLD, 0.0);
            block(d, p, (0.0, y + thin, AW, 1.5), GOLD, 0.0);
        }
        // A pale panel behind the seal, from band to band.
        block(d, p, (70.0, 77.5, 240.0, AH - 155.0), "#F3F5FA", 0.0);
        d.image_on(
            p,
            (190.0, 350.0, 270.0),
            "seal-navy-gold-ribbon",
            RIBBON_DISC,
        );
        let (x, w) = (340.0, AW - 410.0);
        d.text(
            p,
            (x, 118.0, w),
            "DIPLOMA",
            font("DM Serif Display", 76.0, NAVY).center().spaced(250.0),
        );
        flourish(d, p, (x + w / 2.0, 228.0, 150.0), GOLD);
        d.text(
            p,
            (x, 250.0, w),
            l.pick(
                "Se otorga el presente diploma a",
                "This diploma is awarded to",
            ),
            font("Montserrat", 16.0, GREY).center(),
        );
        d.text(
            p,
            (x, 276.0, w),
            "Sofía Martínez",
            font("Great Vibes", 84.0, NAVY).center().line(1.0),
        );
        block(d, p, (x + 110.0, 394.0, w - 220.0, 1.5), GOLD, 0.0);
        d.text(
            p,
            (x, 414.0, w),
            l.pick(
                "por haber completado el curso de Diseño Gráfico\ncon excelentes resultados.",
                "for completing the Graphic Design course\nwith excellent results.",
            ),
            font("Montserrat", 15.0, GREY).center().line(1.5),
        );
        d.text(
            p,
            (x, 484.0, w),
            l.pick("20 de noviembre de 2026", "20 November 2026"),
            font("Montserrat", 13.0, GOLD_DEEP).bold().center(),
        );
        signature(
            d,
            p,
            (x + 60.0, 640.0, 220.0),
            (
                "B. Londoño",
                "BEATRIZ LONDOÑO",
                l.pick("Directora", "Director"),
            ),
            (NAVY, GOLD),
        );
        signature(
            d,
            p,
            (x + w - 280.0, 640.0, 220.0),
            ("J. Mejía", "JULIÁN MEJÍA", l.pick("Profesor", "Teacher")),
            (NAVY, GOLD),
        );
    });
    d.document()
}

pub(super) fn participation_green(l: Lang) -> Document {
    const FOREST: &str = "#17402E";
    const LEAF: &str = "#2F7D5B";
    const MINT_SOFT: &str = "#D8EBDF";
    let mut d = Doc::new();
    d.page(A4H, solid(WHITE), |d, p| {
        // Three slanted bands, the palest under the others.
        for (w, fill) in [(430.0, MINT_SOFT), (380.0, LEAF), (330.0, FOREST)] {
            slab(
                d,
                p,
                (0.0, 0.0, w, AH),
                fill,
                &[(0.0, 0.0), (1.0, 0.0), (0.72, 1.0), (0.0, 1.0)],
            );
        }
        slab(
            d,
            p,
            (AW - 170.0, AH - 170.0, 170.0, 170.0),
            MINT_SOFT,
            &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        slab(
            d,
            p,
            (AW - 110.0, AH - 110.0, 110.0, 110.0),
            LEAF,
            &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        );
        d.image_on(p, (150.0, 340.0, 250.0), "seal-green-rosette", ROSETTE_DISC);
        let (x, w) = (470.0, AW - 540.0);
        d.text(
            p,
            (x, 108.0, w),
            l.pick("CERTIFICADO", "CERTIFICATE"),
            font("Montserrat", 56.0, FOREST).bold().spaced(60.0),
        );
        d.text(
            p,
            (x, 190.0, w),
            l.pick("DE PARTICIPACIÓN", "OF PARTICIPATION"),
            font("Montserrat", 20.0, LEAF).bold().spaced(300.0),
        );
        block(d, p, (x, 236.0, 72.0, 4.0), LEAF, 2.0);
        d.text(
            p,
            (x, 268.0, w),
            l.pick("Otorgado a", "Presented to"),
            font("Montserrat", 15.0, GREY),
        );
        d.text(
            p,
            (x, 292.0, w),
            "Carlos Vega",
            font("DM Serif Display", 66.0, FOREST).line(1.0),
        );
        d.text(
            p,
            (x, 398.0, w),
            l.pick(
                "Por su participación en el Congreso de Innovación 2026,\ncelebrado en Madrid.",
                "For taking part in the 2026 Innovation Congress,\nheld in Madrid.",
            ),
            font("Montserrat", 15.0, GREY).line(1.5),
        );
        d.text(
            p,
            (x, 470.0, w),
            l.pick("18 DE OCTUBRE DE 2026", "18 OCTOBER 2026"),
            font("Montserrat", 13.0, LEAF).bold().spaced(120.0),
        );
        signature(
            d,
            p,
            (x, 640.0, 220.0),
            (
                "O. Cifuentes",
                "OLGA CIFUENTES",
                l.pick("Organizadora", "Organiser"),
            ),
            (FOREST, LEAF),
        );
        signature(
            d,
            p,
            (x + 270.0, 640.0, 220.0),
            (
                "R. Bermúdez",
                "RAÚL BERMÚDEZ",
                l.pick("Director del congreso", "Congress director"),
            ),
            (FOREST, LEAF),
        );
    });
    d.document()
}

pub(super) fn kids_reader(l: Lang) -> Document {
    const CORAL_RED: &str = "#FF6B57";
    const SUN: &str = "#FFC93C";
    const TEAL: &str = "#3FBFA9";
    const NIGHT: &str = "#2A2550";
    let mut d = Doc::new();
    d.page(A4H, solid("#FFF6E5"), |d, p| {
        disc(d, p, (-150.0, -150.0, 420.0, 420.0), "#FFE7B8");
        disc(d, p, (AW - 300.0, AH - 300.0, 460.0, 460.0), "#D9F2EC");
        d.frame(p, (26.0, 26.0, AW - 52.0, AH - 52.0), CORAL_RED, 5.0, 30.0);
        Doc::lock_last(p);
        d.frame(p, (42.0, 42.0, AW - 84.0, AH - 84.0), SUN, 2.0, 20.0);
        Doc::lock_last(p);
        for (cx, cy, r, fill) in [
            (300.0, 150.0, 11.0, TEAL),
            (860.0, 120.0, 9.0, CORAL_RED),
            (230.0, 560.0, 8.0, "#7B61FF"),
            (360.0, 690.0, 10.0, SUN),
            (700.0, 700.0, 8.0, CORAL_RED),
            (960.0, 330.0, 9.0, TEAL),
        ] {
            disc(d, p, (cx - r, cy - r, 2.0 * r, 2.0 * r), fill);
        }
        for (cx, cy, side, turn, fill) in [
            (110.0, 110.0, 74.0, -14.0, CORAL_RED),
            (AW - 110.0, 110.0, 70.0, 12.0, SUN),
            (110.0, AH - 110.0, 66.0, 10.0, SUN),
            (900.0, 240.0, 40.0, -10.0, "#7B61FF"),
        ] {
            d.star(p, (cx - side / 2.0, cy - side / 2.0, side, side), fill);
            Doc::turn_last(p, turn);
            Doc::lock_last(p);
        }
        let (x, w) = (0.0, AW);
        d.text(
            p,
            (x, 92.0, w),
            l.pick("¡Diploma al\nmejor lector!", "Best Reader\nAward!"),
            font("Chewy", 76.0, CORAL_RED).center().line(0.9),
        );
        d.text(
            p,
            (x, 302.0, w),
            l.pick("Para", "For"),
            font("Chewy", 26.0, NIGHT).center(),
        );
        d.text(
            p,
            (x, 338.0, w),
            "Mateo García",
            font("Chewy", 68.0, NIGHT).center().line(1.0),
        );
        block(d, p, (AW / 2.0 - 190.0, 440.0, 380.0, 5.0), SUN, 2.5);
        d.text(
            p,
            (x, 464.0, w),
            l.pick(
                "Por leer 20 libros este curso.\n¡Sigue soñando con cada página!",
                "For reading 20 books this year.\nKeep dreaming with every page!",
            ),
            font("Poppins", 18.0, "#4A4668").center().line(1.4),
        );
        d.text(
            p,
            (x, 610.0, w),
            l.pick("Seño Carmen · Junio 2026", "Miss Carmen · June 2026"),
            font("Chewy", 24.0, "#17695A").center(),
        );
        d.image_on(
            p,
            (AW - 190.0, 560.0, 230.0),
            "seal-blue-ribbon",
            RIBBON_DISC,
        );
    });
    d.document()
}

pub(super) fn award_night(l: Lang) -> Document {
    const NIGHT: &str = "#0E1A2B";
    const CREAM: &str = "#F7F1E3";
    const SOFT: &str = "#B9C3D3";
    let mut d = Doc::new();
    d.page(A4H, solid(NIGHT), |d, p| {
        // A lighter field behind the words, and gold on two corners.
        block(d, p, (60.0, 60.0, AW - 120.0, AH - 120.0), "#132238", 0.0);
        for (x, y, points) in [
            (0.0, 0.0, [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
            (AW - 150.0, AH - 150.0, [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ] {
            slab(d, p, (x, y, 150.0, 150.0), GOLD, &points);
        }
        d.frame(p, (24.0, 24.0, AW - 48.0, AH - 48.0), GOLD, 3.0, 0.0);
        Doc::lock_last(p);
        d.frame(p, (38.0, 38.0, AW - 76.0, AH - 76.0), "#8C7430", 1.0, 0.0);
        Doc::lock_last(p);
        d.image_on(
            p,
            (AW / 2.0, 160.0, 200.0),
            "seal-navy-gold-laurel",
            LAUREL_DISC,
        );
        let (x, w) = (0.0, AW);
        d.text(
            p,
            (x, 290.0, w),
            l.pick("RECONOCIMIENTO", "AWARD OF EXCELLENCE"),
            font("DM Serif Display", 54.0, CREAM).center().spaced(150.0),
        );
        d.text(
            p,
            (x, 370.0, w),
            l.pick("A LA EMPLEADA DEL AÑO", "EMPLOYEE OF THE YEAR"),
            font("Montserrat", 15.0, GOLD).bold().center().spaced(300.0),
        );
        d.text(
            p,
            (x, 396.0, w),
            "Valeria Santos",
            font("Great Vibes", 80.0, CREAM).center().line(1.0),
        );
        flourish(d, p, (AW / 2.0, 512.0, 200.0), GOLD);
        d.text(
            p,
            (x, 530.0, w),
            l.pick(
                "Por su liderazgo, su compromiso y su manera de inspirar al equipo.",
                "For her leadership, her commitment and the way she inspires the team.",
            ),
            font("Montserrat", 14.0, SOFT).center(),
        );
        d.text(
            p,
            (x, 562.0, w),
            l.pick("DICIEMBRE DE 2026", "DECEMBER 2026"),
            font("Montserrat", 12.0, GOLD).bold().center().spaced(300.0),
        );
        signature_on(
            d,
            p,
            (AW / 2.0 - 330.0, 672.0, 230.0),
            (
                "F. Arce",
                "FELIPE ARCE",
                l.pick("Gerente general", "General manager"),
            ),
            (CREAM, GOLD, SOFT),
        );
        signature_on(
            d,
            p,
            (AW / 2.0 + 100.0, 672.0, 230.0),
            (
                "D. Quintero",
                "DIANA QUINTERO",
                l.pick("Talento humano", "Human resources"),
            ),
            (CREAM, GOLD, SOFT),
        );
    });
    d.document()
}
