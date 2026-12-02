//! The résumés (spec 132): eight A4 designs, each with a real photo in its
//! frame (a dropped photo replaces it), grounds and ornaments locked so a
//! click does not move them, icons of the Iconos panel and text boxes for
//! every part.

use super::kit::*;
use super::*;

const W: f64 = 210.0 * MM;
const H: f64 = 297.0 * MM;
const A4: (f64, f64, &str) = (210.0, 297.0, "mm");

// ------------------------------------------------------------ 1. executive

const NAVY: &str = "#1F2D4D";
const NAVY_SOFT: &str = "#34456B";
const GOLD: &str = "#E8A93A";
const CLOUD: &str = "#D9DFEA";
const GRAPHITE: &str = "#2B2F38";
const STONE: &str = "#5C6270";

pub(super) fn cv_executive(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        let side = 270.0;
        block(d, p, (0.0, 0.0, side, H), NAVY, 0.0);
        d.ellipse(p, (47.0, 47.0, 176.0, 176.0), GOLD, 1.0);
        Doc::lock_last(p);
        d.photo(p, (53.0, 53.0, 164.0, 164.0), round_clip(), "administrador", (0.0, 0.0));
        let title = font("Montserrat", 14.0, WHITE).bold().spaced(150.0);
        let light = font("Lato", 12.0, CLOUD).line(1.45);
        let (x, w) = (34.0, side - 64.0);
        d.text(p, (x, 260.0, w), l.pick("SOBRE MÍ", "ABOUT ME"), title);
        block(d, p, (x, 284.0, 36.0, 3.0), GOLD, 1.5);
        let about = l.pick(
            "Administrador con doce años\nliderando equipos comerciales.\nOrdeno procesos, cuido las\ncifras y hago crecer a las\npersonas que trabajan conmigo.",
            "A manager with twelve years\nleading sales teams. I order\nprocesses, look after the\nfigures and help the people\nwho work with me grow.",
        );
        d.text(p, (x, 298.0, w), about, light);
        d.text(p, (x, 440.0, w), l.pick("CONTACTO", "CONTACT"), title);
        block(d, p, (x, 464.0, 36.0, 3.0), GOLD, 1.5);
        contact(
            d,
            p,
            (x, 480.0, w),
            &[
                ("phone", "+57 300 123 4567"),
                ("mail", "andres@correo.com"),
                ("world", "www.andrescastillo.com"),
                ("map-pin", "Bogotá, Colombia"),
            ],
            (GOLD, font("Lato", 12.0, WHITE)),
            32.0,
        );
        d.text(p, (x, 620.0, w), l.pick("COMPETENCIAS", "SKILLS"), title);
        block(d, p, (x, 644.0, 36.0, 3.0), GOLD, 1.5);
        let skills = l.pick(
            "•  Liderazgo de equipos\n•  Planeación estratégica\n•  Presupuestos y costos\n•  Negociación\n•  Mejora de procesos",
            "•  Team leadership\n•  Strategic planning\n•  Budgets and costs\n•  Negotiation\n•  Process improvement",
        );
        d.text(p, (x, 658.0, w), skills, light.line(1.6));
        d.text(p, (x, 820.0, w), l.pick("IDIOMAS", "LANGUAGES"), title);
        block(d, p, (x, 844.0, 36.0, 3.0), GOLD, 1.5);
        for (i, (name, level)) in [
            (l.pick("Español", "Spanish"), 1.0),
            (l.pick("Inglés", "English"), 0.8),
            (l.pick("Portugués", "Portuguese"), 0.5),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 860.0 + i as f64 * 42.0;
            d.text(p, (x, y, w), name, font("Lato", 12.0, WHITE));
            bar(d, p, (x, y + 20.0, w, 6.0), level, (NAVY_SOFT, GOLD));
        }

        let (rx, rw) = (side + 44.0, W - side - 84.0);
        d.text(
            p,
            (rx, 56.0, rw),
            "ANDRÉS\nCASTILLO",
            font("Montserrat", 40.0, NAVY).bold().line(1.0).spaced(20.0),
        );
        d.text(
            p,
            (rx, 166.0, rw),
            l.pick("GERENTE ADMINISTRATIVO  ·  LÍDER COMERCIAL", "OPERATIONS MANAGER  ·  SALES LEADER"),
            font("Lato", 12.0, GOLD).bold().spaced(120.0),
        );
        let section = font("Montserrat", 15.0, NAVY).bold().spaced(100.0);
        d.text(p, (rx, 214.0, rw), l.pick("LOGROS DESTACADOS", "KEY ACHIEVEMENTS"), section);
        block(d, p, (rx, 240.0, rw, 1.5), CLOUD, 0.0);
        for (i, (icon, figure, caption)) in [
            ("trending-up", "+38 %", l.pick("ventas en dos años", "sales in two years")),
            ("users", "45", l.pick("personas a cargo", "people in my team")),
            ("chart-bar", "-20 %", l.pick("en costos de operación", "in operating costs")),
        ]
        .into_iter()
        .enumerate()
        {
            let cx = rx + i as f64 * (rw / 3.0);
            d.icon(p, (cx, 258.0, 28.0), icon, GOLD);
            d.text(p, (cx, 292.0, rw / 3.0 - 10.0), figure, font("Montserrat", 20.0, NAVY).bold());
            d.text(p, (cx, 322.0, rw / 3.0 - 10.0), caption, font("Lato", 11.5, STONE));
        }
        d.text(p, (rx, 376.0, rw), l.pick("EXPERIENCIA LABORAL", "WORK EXPERIENCE"), section);
        block(d, p, (rx, 402.0, rw, 1.5), CLOUD, 0.0);
        let jobs = [
            (
                l.pick("Gerente administrativo", "Operations manager"),
                l.pick("Grupo Andino  ·  2019 – actual", "Andino Group  ·  2019 – now"),
                l.pick(
                    "Dirijo compras, finanzas y talento humano de tres sedes.\nImplementé un tablero de indicadores mensual.",
                    "I run purchasing, finance and people for three sites.\nI set up a monthly dashboard of indicators.",
                ),
            ),
            (
                l.pick("Jefe de ventas", "Head of sales"),
                l.pick("Comercial del Norte  ·  2014 – 2019", "Comercial del Norte  ·  2014 – 2019"),
                l.pick(
                    "Abrí dos regiones nuevas y formé un equipo de 20 asesores.\nLa cartera de clientes creció un 60 %.",
                    "I opened two new regions and built a team of 20 advisers.\nThe client base grew by 60%.",
                ),
            ),
            (
                l.pick("Analista comercial", "Sales analyst"),
                l.pick("Distribuidora Central  ·  2011 – 2014", "Distribuidora Central  ·  2011 – 2014"),
                l.pick(
                    "Análisis de precios, márgenes y metas por canal.",
                    "Pricing, margins and targets by channel.",
                ),
            ),
        ];
        let line_x = rx + 6.0;
        let mut y = 420.0;
        let mut last = y;
        for job in jobs {
            last = y;
            d.ellipse(p, (line_x - 5.0, y + 4.0, 12.0, 12.0), GOLD, 1.0);
            Doc::lock_last(p);
            y = entries(
                d,
                p,
                (rx + 28.0, y, rw - 28.0),
                &[job],
                (
                    font("Montserrat", 14.0, NAVY).bold(),
                    font("Lato", 12.0, GOLD).bold(),
                    font("Lato", 12.0, STONE).line(1.45),
                ),
                26.0,
            );
        }
        // The line of the timeline, from the first dot to the last.
        block(d, p, (line_x, 424.0, 2.0, last - 410.0), CLOUD, 1.0);
        p.nodes.rotate_right(1);
        p.roots.rotate_right(1);
        let y = y + 4.0;
        d.text(p, (rx, y, rw), l.pick("EDUCACIÓN", "EDUCATION"), section);
        block(d, p, (rx, y + 26.0, rw, 1.5), CLOUD, 0.0);
        entries(
            d,
            p,
            (rx, y + 44.0, rw),
            &[
                (
                    l.pick("MBA en Dirección de Empresas", "MBA in Business Management"),
                    l.pick("Universidad del Rosario  ·  2016 – 2018", "Universidad del Rosario  ·  2016 – 2018"),
                    "",
                ),
                (
                    l.pick("Administración de Empresas", "BA in Business Administration"),
                    l.pick("Universidad Nacional  ·  2006 – 2011", "Universidad Nacional  ·  2006 – 2011"),
                    "",
                ),
            ],
            (
                font("Montserrat", 14.0, NAVY).bold(),
                font("Lato", 12.0, STONE),
                font("Lato", 12.0, STONE),
            ),
            14.0,
        );
    });
    d.document()
}

// ----------------------------------------------------------------- 2. chef

const CREAM: &str = "#F7F1E8";
const TOMATO: &str = "#C8553D";
const OLIVE: &str = "#7A8B45";
const COCOA: &str = "#3B2F2A";
const SAND: &str = "#E9DCC8";

pub(super) fn cv_chef(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(CREAM), |d, p| {
        let (fw, fh) = (250.0, 340.0);
        let (fx, fy) = (W - fw - 50.0, 60.0);
        ground(d, p, (fx + 16.0, fy + 18.0, fw, fh), arch(fw, fh), OLIVE);
        d.photo(p, (fx, fy, fw, fh), (arch(fw, fh), 0.0), "chef", (0.0, 0.0));
        ornament(d, p, (fx - 40.0, fy + fh - 40.0, 70.0), "pieces.leaf", OLIVE);
        ornament(d, p, (36.0, 34.0, 26.0), "pieces.asterisk_round", TOMATO);
        d.text(p, (50.0, 70.0, 430.0), "Lucía", font("DM Serif Display", 64.0, COCOA).line(1.0));
        d.text(p, (60.0, 140.0, 430.0), "Mendoza", font("Great Vibes", 70.0, TOMATO).line(1.0));
        d.text(
            p,
            (54.0, 244.0, 400.0),
            l.pick("Chef ejecutiva", "Executive chef"),
            font("Cormorant Garamond", 28.0, COCOA).italic(),
        );
        d.text(
            p,
            (54.0, 296.0, 380.0),
            l.pick(
                "Cocina de autor con producto local. Diez años\ncreando cartas de temporada, formando brigadas\ny cuidando cada plato que sale de la cocina.",
                "Signature cooking with local produce. Ten years\ncreating seasonal menus, training kitchen teams\nand caring for every plate that leaves the pass.",
            ),
            font("Lato", 12.5, COCOA).line(1.5),
        );
        block(d, p, (50.0, 430.0, W - 100.0, 1.5), SAND, 0.0);

        let section = font("DM Serif Display", 26.0, TOMATO).italic();
        let (lx, lw) = (50.0, 420.0);
        d.text(p, (lx, 456.0, lw), l.pick("Experiencia", "Experience"), section);
        let y = entries(
            d,
            p,
            (lx, 500.0, lw),
            &[
                (
                    l.pick("Chef ejecutiva", "Executive chef"),
                    l.pick("Restaurante Raíces  ·  2021 – actual", "Raíces restaurant  ·  2021 – now"),
                    l.pick(
                        "Diseño de la carta de temporada y control de costos.\nCocina de 14 personas y servicio para 180 cubiertos.",
                        "Seasonal menu design and cost control.\nA kitchen of 14 people serving 180 covers.",
                    ),
                ),
                (
                    l.pick("Jefa de partida", "Chef de partie"),
                    l.pick("Hotel Mar Azul  ·  2017 – 2021", "Mar Azul hotel  ·  2017 – 2021"),
                    l.pick(
                        "Partida caliente y banquetes de hasta 400 personas.",
                        "Hot section and banquets of up to 400 guests.",
                    ),
                ),
                (
                    l.pick("Cocinera", "Line cook"),
                    l.pick("Bistró La Plaza  ·  2014 – 2017", "La Plaza bistro  ·  2014 – 2017"),
                    l.pick("Repostería y panadería del día.", "Daily pastry and bread."),
                ),
            ],
            (
                font("Lato", 14.0, COCOA).bold(),
                font("Lato", 12.0, OLIVE).bold(),
                font("Lato", 12.0, COCOA).line(1.45),
            ),
            18.0,
        );
        d.text(p, (lx, y + 8.0, lw), l.pick("Educación", "Education"), section);
        entries(
            d,
            p,
            (lx, y + 52.0, lw),
            &[
                (
                    l.pick("Diplomado en Cocina Internacional", "Diploma in International Cuisine"),
                    l.pick("Escuela Gastronómica  ·  2016", "Culinary School  ·  2016"),
                    "",
                ),
                (
                    l.pick("Técnica en Gastronomía", "Culinary Arts degree"),
                    l.pick("Instituto de Artes Culinarias  ·  2014", "Culinary Arts Institute  ·  2014"),
                    "",
                ),
            ],
            (
                font("Lato", 14.0, COCOA).bold(),
                font("Lato", 12.0, OLIVE),
                font("Lato", 12.0, COCOA),
            ),
            12.0,
        );

        let (rx, rw) = (510.0, W - 560.0);
        block(d, p, (rx - 24.0, 456.0, 1.5, 560.0), SAND, 0.0);
        d.text(p, (rx, 456.0, rw), l.pick("Especialidades", "Specialities"), section);
        d.text(
            p,
            (rx, 500.0, rw),
            l.pick(
                "•  Cocina de temporada\n•  Cocina colombiana\n•  Pastelería\n•  Fermentados\n•  Catering y eventos\n•  Costeo de recetas",
                "•  Seasonal cooking\n•  Colombian cuisine\n•  Pastry\n•  Fermentation\n•  Catering and events\n•  Recipe costing",
            ),
            font("Lato", 12.5, COCOA).line(1.7),
        );
        d.text(p, (rx, 690.0, rw), l.pick("Contacto", "Contact"), section);
        contact(
            d,
            p,
            (rx, 736.0, rw),
            &[
                ("phone", "+57 310 555 0199"),
                ("mail", "lucia@correo.com"),
                ("world", "@luciacocina"),
                ("map-pin", "Medellín, Colombia"),
            ],
            (TOMATO, font("Lato", 12.0, COCOA)),
            32.0,
        );
        ornament(d, p, (W - 110.0, H - 130.0, 70.0), "pieces.leaf", OLIVE);
        block(d, p, (0.0, H - 34.0, W, 34.0), TOMATO, 0.0);
    });
    d.document()
}

// ------------------------------------------------------------ 3. developer

const NIGHT: &str = "#1E222B";
const NIGHT_SOFT: &str = "#2E3440";
const TEAL: &str = "#14B8A6";
const FOG: &str = "#C9CED8";

pub(super) fn cv_developer(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        let side = 280.0;
        block(d, p, (0.0, 0.0, side, H), NIGHT, 0.0);
        d.photo(p, (0.0, 0.0, side, 300.0), rect_clip(0.0), "desarrollador", (0.0, 0.08));
        let title = font("Montserrat", 14.0, WHITE).bold().spaced(150.0);
        let light = font("Lato", 12.0, FOG).line(1.45);
        let (x, w) = (32.0, side - 60.0);
        d.icon(p, (x, 334.0, 16.0), "user", TEAL);
        d.text(p, (x + 30.0, 332.0, w), l.pick("PERFIL", "PROFILE"), title);
        d.text(
            p,
            (x, 362.0, w),
            l.pick(
                "Desarrollador con siete años\ncreando aplicaciones web y\nservicios en la nube. Me gusta\nel código claro y las pruebas.",
                "A developer with seven years\nbuilding web apps and cloud\nservices. I like clear code\nand good tests.",
            ),
            light,
        );
        d.icon(p, (x, 476.0, 16.0), "phone", TEAL);
        d.text(p, (x + 30.0, 474.0, w), l.pick("CONTACTO", "CONTACT"), title);
        contact(
            d,
            p,
            (x, 506.0, w),
            &[
                ("phone", "+57 301 222 3344"),
                ("mail", "mateo@correo.dev"),
                ("code", "github.com/mateorivas"),
                ("map-pin", "Cali, Colombia"),
            ],
            (TEAL, font("Lato", 12.0, WHITE)),
            32.0,
        );
        d.icon(p, (x, 646.0, 16.0), "school", TEAL);
        d.text(p, (x + 30.0, 644.0, w), l.pick("EDUCACIÓN", "EDUCATION"), title);
        entries(
            d,
            p,
            (x, 676.0, w),
            &[
                (
                    l.pick("Ingeniería de Sistemas", "Systems Engineering"),
                    "Universidad del Valle  ·  2012 – 2017",
                    "",
                ),
                (
                    l.pick("Arquitectura en la nube", "Cloud architecture"),
                    l.pick("Curso certificado  ·  2022", "Certified course  ·  2022"),
                    "",
                ),
            ],
            (
                font("Lato", 13.0, WHITE).bold(),
                font("Lato", 11.5, FOG),
                light,
            ),
            12.0,
        );
        d.icon(p, (x, 816.0, 16.0), "language", TEAL);
        d.text(p, (x + 30.0, 814.0, w), l.pick("IDIOMAS", "LANGUAGES"), title);
        for (i, (name, level)) in [(l.pick("Español", "Spanish"), 1.0), (l.pick("Inglés", "English"), 0.85)]
            .into_iter()
            .enumerate()
        {
            let y = 848.0 + i as f64 * 42.0;
            d.text(p, (x, y, w), name, font("Lato", 12.0, WHITE));
            bar(d, p, (x, y + 20.0, w, 5.0), level, (NIGHT_SOFT, TEAL));
        }

        let (rx, rw) = (side + 40.0, W - side - 80.0);
        d.text(p, (rx, 44.0, rw), "Mateo Rivas", font("Mr Dafoe", 64.0, NIGHT).line(1.0));
        block(d, p, (side, 140.0, W - side, 44.0), TEAL, 0.0);
        d.text(
            p,
            (rx, 152.0, rw),
            l.pick("DESARROLLADOR FULL-STACK", "FULL-STACK DEVELOPER"),
            font("Montserrat", 14.0, WHITE).bold().spaced(200.0),
        );
        let section = font("Montserrat", 14.0, NIGHT).bold().spaced(120.0);
        d.icon(p, (rx, 216.0, 18.0), "briefcase", TEAL);
        d.text(p, (rx + 28.0, 214.0, rw), l.pick("EXPERIENCIA", "EXPERIENCE"), section);
        block(d, p, (rx, 242.0, rw, 1.5), FOG, 0.0);
        let y = entries(
            d,
            p,
            (rx, 258.0, rw),
            &[
                (
                    l.pick("Desarrollador sénior", "Senior developer"),
                    l.pick("Nube Clara S.A.S.  ·  2021 – actual", "Nube Clara  ·  2021 – now"),
                    l.pick(
                        "Diseño de APIs y servicios para 2 millones de usuarios.\nMigración a contenedores y despliegue continuo.\nMentoría de cuatro desarrolladores.",
                        "API and service design for 2 million users.\nMoved the platform to containers and continuous delivery.\nMentor of four developers.",
                    ),
                ),
                (
                    l.pick("Desarrollador web", "Web developer"),
                    l.pick("Estudio Pixel  ·  2018 – 2021", "Estudio Pixel  ·  2018 – 2021"),
                    l.pick(
                        "Tiendas en línea y paneles de administración.\nRendimiento: páginas un 40 % más rápidas.",
                        "Online shops and admin dashboards.\nPerformance: pages 40% faster.",
                    ),
                ),
                (
                    l.pick("Practicante de desarrollo", "Development intern"),
                    l.pick("Soluciones TIC  ·  2017 – 2018", "Soluciones TIC  ·  2017 – 2018"),
                    l.pick("Pruebas automáticas y soporte.", "Automated tests and support."),
                ),
            ],
            (
                font("Montserrat", 14.0, NIGHT).bold(),
                font("Lato", 12.0, TEAL).bold(),
                font("Lato", 12.0, STONE).line(1.45),
            ),
            20.0,
        );
        d.icon(p, (rx, y + 12.0, 18.0), "code", TEAL);
        d.text(p, (rx + 28.0, y + 10.0, rw), l.pick("HABILIDADES", "SKILLS"), section);
        block(d, p, (rx, y + 38.0, rw, 1.5), FOG, 0.0);
        let chips = ["TypeScript", "React", "Node.js", "Rust", "SQL", "Docker", "Git", "AWS"];
        for (i, chip) in chips.iter().enumerate() {
            let (col, row) = (i % 4, i / 4);
            let cw = (rw - 30.0) / 4.0;
            let (cx, cy) = (rx + col as f64 * (cw + 10.0), y + 58.0 + row as f64 * 42.0);
            block(d, p, (cx, cy, cw, 30.0), "#E6F7F4", 15.0);
            d.text(p, (cx, cy + 7.0, cw), chip, font("Lato", 12.0, NIGHT).bold().center());
        }
        let y = y + 160.0;
        d.icon(p, (rx, y + 2.0, 18.0), "trophy", TEAL);
        d.text(p, (rx + 28.0, y, rw), l.pick("PROYECTOS", "PROJECTS"), section);
        block(d, p, (rx, y + 28.0, rw, 1.5), FOG, 0.0);
        d.text(
            p,
            (rx, y + 44.0, rw),
            l.pick(
                "•  Agenda médica en línea usada por 30 clínicas.\n•  Librería de código abierto con 1.200 estrellas.",
                "•  An online medical booking tool used by 30 clinics.\n•  An open-source library with 1,200 stars.",
            ),
            font("Lato", 12.0, STONE).line(1.6),
        );
    });
    d.document()
}

// ----------------------------------------------------------- 4. accountant

const ROYAL: &str = "#1C3F94";
const ROYAL_PALE: &str = "#EEF3FB";
const ROYAL_LINE: &str = "#C9D6EE";

pub(super) fn cv_accountant(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        let side = 268.0;
        block(d, p, (0.0, 0.0, side, H), ROYAL_PALE, 0.0);
        d.ring(p, (48.0, 44.0, 172.0, 172.0), ROYAL, 3.0);
        Doc::lock_last(p);
        d.photo(p, (56.0, 52.0, 156.0, 156.0), round_clip(), "contador", (0.0, 0.0));
        let title = font("League Spartan", 15.0, ROYAL).bold().spaced(120.0);
        let body = font("Lato", 12.0, GRAPHITE).line(1.5);
        let (x, w) = (34.0, side - 62.0);
        d.text(p, (x, 246.0, w), l.pick("PERFIL", "PROFILE"), title);
        d.text(
            p,
            (x, 274.0, w),
            l.pick(
                "Contador público con ocho años\nen auditoría y finanzas de\nempresas medianas. Preciso,\nreservado y con buen ojo para\nlos números que no cuadran.",
                "A chartered accountant with\neight years in audit and finance\nfor mid-sized companies. Precise,\ndiscreet and with a good eye for\nfigures that do not add up.",
            ),
            body,
        );
        d.text(p, (x, 412.0, w), l.pick("CONTACTO", "CONTACT"), title);
        contact(
            d,
            p,
            (x, 442.0, w),
            &[
                ("phone", "+57 315 444 7788"),
                ("mail", "samuel@correo.com"),
                ("map-pin", "Barranquilla, Colombia"),
            ],
            (ROYAL, font("Lato", 12.0, GRAPHITE)),
            32.0,
        );
        d.text(p, (x, 556.0, w), l.pick("HABILIDADES", "SKILLS"), title);
        d.text(
            p,
            (x, 584.0, w),
            l.pick(
                "•  Normas NIIF\n•  Auditoría interna\n•  Impuestos y nómina\n•  Excel avanzado\n•  Software contable",
                "•  IFRS standards\n•  Internal audit\n•  Taxes and payroll\n•  Advanced Excel\n•  Accounting software",
            ),
            body.line(1.7),
        );
        d.text(p, (x, 750.0, w), l.pick("IDIOMAS", "LANGUAGES"), title);
        for (i, (name, level)) in [(l.pick("Español", "Spanish"), 1.0), (l.pick("Inglés", "English"), 0.7)]
            .into_iter()
            .enumerate()
        {
            let y = 782.0 + i as f64 * 42.0;
            d.text(p, (x, y, w), name, font("Lato", 12.0, GRAPHITE));
            bar(d, p, (x, y + 20.0, w, 5.0), level, (ROYAL_LINE, ROYAL));
        }
        d.text(p, (x, 890.0, w), l.pick("REFERENCIAS", "REFERENCES"), title);
        d.text(p, (x, 918.0, w), l.pick("Disponibles a solicitud.", "Available on request."), body);

        let (rx, rw) = (side + 36.0, W - side - 36.0);
        d.text(
            p,
            (rx, 56.0, rw - 36.0),
            "SAMUEL\nORTIZ",
            font("League Spartan", 50.0, ROYAL).bold().line(0.95).spaced(30.0),
        );
        d.text(
            p,
            (rx, 186.0, rw - 36.0),
            l.pick("Contador público  ·  8 años de experiencia", "Chartered accountant  ·  8 years of experience"),
            font("Lato", 14.0, STONE),
        );
        let band = |d: &mut Doc, p: &mut Page, y: f64, text: &str| {
            block(d, p, (rx, y, rw, 36.0), ROYAL, 0.0);
            d.text(p, (rx + 20.0, y + 9.0, rw - 40.0), text, font("League Spartan", 14.0, WHITE).bold().spaced(200.0));
        };
        band(d, p, 244.0, l.pick("EXPERIENCIA", "EXPERIENCE"));
        let (dx, cx, cw) = (rx + 20.0, rx + 130.0, rw - 160.0);
        let mut y = 300.0;
        for (dates, job, place, detail) in [
            (
                l.pick("2020 –\nactual", "2020 –\nnow"),
                l.pick("Contador sénior", "Senior accountant"),
                "Andes Consultores",
                l.pick(
                    "Estados financieros y cierres mensuales de\n12 empresas clientes. Reduje el cierre de 10 a 6 días.",
                    "Financial statements and monthly closes for\n12 client companies. Cut the close from 10 to 6 days.",
                ),
            ),
            (
                "2017 –\n2020",
                l.pick("Auditor junior", "Junior auditor"),
                "Auditores del Caribe",
                l.pick(
                    "Auditorías de cumplimiento y control interno\nen los sectores comercio y logística.",
                    "Compliance and internal control audits\nin retail and logistics.",
                ),
            ),
            (
                "2016 –\n2017",
                l.pick("Auxiliar contable", "Accounting assistant"),
                "Industrias Atlántico",
                l.pick("Conciliaciones bancarias y cuentas por pagar.", "Bank reconciliations and accounts payable."),
            ),
        ] {
            d.text(p, (dx, y + 2.0, 90.0), dates, font("Lato", 12.0, ROYAL).bold().line(1.3));
            y = entries(
                d,
                p,
                (cx, y, cw),
                &[(job, place, detail)],
                (
                    font("Lato", 14.0, GRAPHITE).bold(),
                    font("Lato", 12.0, ROYAL),
                    font("Lato", 12.0, STONE).line(1.45),
                ),
                28.0,
            );
        }
        block(d, p, (rx + 116.0, 296.0, 1.5, y - 320.0), ROYAL_LINE, 0.0);
        let top = y + 10.0;
        band(d, p, top, l.pick("EDUCACIÓN", "EDUCATION"));
        let mut y = top + 56.0;
        for (dates, degree, school) in [
            ("2019", l.pick("Especialización en Revisoría Fiscal", "Postgraduate in Statutory Audit"), "Universidad del Norte"),
            ("2011 –\n2016", l.pick("Contaduría Pública", "Public Accounting"), "Universidad del Atlántico"),
        ] {
            d.text(p, (dx, y + 2.0, 90.0), dates, font("Lato", 12.0, ROYAL).bold().line(1.3));
            y = entries(
                d,
                p,
                (cx, y, cw),
                &[(degree, school, "")],
                (font("Lato", 14.0, GRAPHITE).bold(), font("Lato", 12.0, STONE), font("Lato", 12.0, STONE)),
                22.0,
            );
        }
        band(d, p, y + 4.0, l.pick("CERTIFICACIONES", "CERTIFICATES"));
        d.text(
            p,
            (dx, y + 60.0, rw - 40.0),
            l.pick(
                "•  Normas Internacionales de Información Financiera (NIIF)  ·  2021\n•  Auditoría basada en riesgos  ·  2019",
                "•  International Financial Reporting Standards (IFRS)  ·  2021\n•  Risk-based auditing  ·  2019",
            ),
            font("Lato", 12.0, STONE).line(1.7),
        );
    });
    d.document()
}

// ------------------------------------------------------------- 5. designer

const BLUSH: &str = "#F9DCE5";
const ROSE: &str = "#E8789A";
const ROSE_SOFT: &str = "#F4AFC4";
const PLUM: &str = "#3E2F3C";
const MAUVE: &str = "#7A6577";

pub(super) fn cv_designer(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        let (px, pw) = (34.0, 262.0);
        block(d, p, (px, 34.0, pw, H - 68.0), BLUSH, 130.0);
        ornament(d, p, (-34.0, -30.0, 120.0), "pieces.flower8", ROSE_SOFT);
        ornament(d, p, (W - 112.0, 26.0, 84.0), "pieces.flower6", ROSE_SOFT);
        ornament(d, p, (W - 92.0, H - 120.0, 120.0), "pieces.flower8", BLUSH);
        d.photo(p, (px + 26.0, 64.0, pw - 52.0, pw - 52.0), round_clip(), "disenadora", (0.0, 0.125));
        Doc::outline_last(p, WHITE, 6.0);
        let title = font("Questrial", 18.0, PLUM).spaced(80.0);
        let body = font("Lato", 12.0, MAUVE).line(1.5);
        let (x, w) = (px + 30.0, pw - 60.0);
        d.text(p, (x, 316.0, w), l.pick("Sobre mí", "About me"), title);
        d.text(
            p,
            (x, 348.0, w),
            l.pick(
                "Diseñadora gráfica con seis\naños creando marcas, empaques\ny piezas para redes. Me\nencantan el color y los\ndetalles hechos a mano.",
                "A graphic designer with six\nyears creating brands, packaging\nand social media pieces. I love\ncolour and hand-made details.",
            ),
            body,
        );
        d.text(p, (x, 476.0, w), l.pick("Herramientas", "Tools"), title);
        for (i, (tool, level)) in [
            (l.pick("Diseño vectorial", "Vector design"), 0.95),
            (l.pick("Edición de fotos", "Photo editing"), 0.85),
            (l.pick("Maquetación", "Layout"), 0.8),
            (l.pick("Video", "Video"), 0.6),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 510.0 + i as f64 * 40.0;
            d.text(p, (x, y, w), tool, font("Lato", 12.0, PLUM));
            bar(d, p, (x, y + 20.0, w, 6.0), level, (WHITE, ROSE));
        }
        d.text(p, (x, 690.0, w), l.pick("Contacto", "Contact"), title);
        contact(
            d,
            p,
            (x, 722.0, w),
            &[
                ("phone", "+57 312 888 1020"),
                ("mail", "camila@estudio.co"),
                ("palette", "camilarojas.co"),
                ("map-pin", "Pereira, Colombia"),
            ],
            (ROSE, font("Lato", 12.0, PLUM)),
            32.0,
        );
        d.text(p, (x, 870.0, w), l.pick("Idiomas", "Languages"), title);
        d.text(
            p,
            (x, 902.0, w),
            l.pick("Español  ·  nativo\nInglés  ·  avanzado\nFrancés  ·  básico", "Spanish  ·  native\nEnglish  ·  fluent\nFrench  ·  basic"),
            body.line(1.6),
        );

        let (rx, rw) = (px + pw + 42.0, W - px - pw - 90.0);
        d.text(p, (rx, 120.0, rw), "Camila Rojas", font("Questrial", 42.0, PLUM).spaced(40.0));
        d.text(
            p,
            (rx + 2.0, 178.0, rw),
            l.pick("DISEÑADORA GRÁFICA", "GRAPHIC DESIGNER"),
            font("Montserrat", 11.0, ROSE).bold().spaced(400.0),
        );
        let label = |d: &mut Doc, p: &mut Page, y: f64, text: &str| {
            block(d, p, (rx, y, 190.0, 32.0), BLUSH, 16.0);
            d.text(p, (rx + 18.0, y + 6.0, 170.0), text, font("Questrial", 15.0, PLUM).spaced(60.0));
        };
        label(d, p, 244.0, l.pick("Experiencia", "Experience"));
        let y = entries(
            d,
            p,
            (rx, 296.0, rw),
            &[
                (
                    l.pick("Diseñadora gráfica sénior", "Senior graphic designer"),
                    l.pick("Estudio Colibrí  ·  2021 – actual", "Estudio Colibrí  ·  2021 – now"),
                    l.pick(
                        "•  Identidad de 25 marcas locales\n•  Dirección de arte de campañas\n•  Equipo de tres diseñadores",
                        "•  Identity for 25 local brands\n•  Art direction of campaigns\n•  A team of three designers",
                    ),
                ),
                (
                    l.pick("Diseñadora gráfica", "Graphic designer"),
                    l.pick("Agencia Brisa  ·  2018 – 2021", "Agencia Brisa  ·  2018 – 2021"),
                    l.pick(
                        "•  Piezas para redes y empaques\n•  Fotografía de producto",
                        "•  Social media and packaging\n•  Product photography",
                    ),
                ),
                (
                    l.pick("Practicante de diseño", "Design intern"),
                    l.pick("Imprenta Color  ·  2017 – 2018", "Imprenta Color  ·  2017 – 2018"),
                    l.pick("•  Preprensa y artes finales", "•  Prepress and final artwork"),
                ),
            ],
            (
                font("Lato", 14.0, PLUM).bold(),
                font("Lato", 12.0, ROSE).italic(),
                font("Lato", 12.0, MAUVE).line(1.5),
            ),
            22.0,
        );
        label(d, p, y + 6.0, l.pick("Formación", "Education"));
        let y = entries(
            d,
            p,
            (rx, y + 58.0, rw),
            &[
                (
                    l.pick("Diseño Gráfico", "BA in Graphic Design"),
                    l.pick("Universidad de Caldas  ·  2013 – 2018", "Universidad de Caldas  ·  2013 – 2018"),
                    "",
                ),
                (
                    l.pick("Ilustración digital", "Digital illustration"),
                    l.pick("Curso en línea  ·  2022", "Online course  ·  2022"),
                    "",
                ),
            ],
            (
                font("Lato", 14.0, PLUM).bold(),
                font("Lato", 12.0, MAUVE),
                font("Lato", 12.0, MAUVE),
            ),
            14.0,
        );
        label(d, p, y + 6.0, l.pick("Reconocimientos", "Awards"));
        d.text(
            p,
            (rx, y + 58.0, rw),
            l.pick(
                "•  Premio Diseño Joven, empaque, 2023\n•  Seleccionada en la Bienal de Afiches, 2022",
                "•  Young Design Award, packaging, 2023\n•  Selected for the Poster Biennial, 2022",
            ),
            font("Lato", 12.0, MAUVE).line(1.6),
        );
        d.icon(p, (rx, H - 92.0, 22.0), "heart", ROSE_SOFT);
        Doc::lock_last(p);
    });
    d.document()
}

// ---------------------------------------------------------- 6. psychologist

const WARM_PAPER: &str = "#FFFBF4";
const SUN: &str = "#F6B93B";
const PINE: &str = "#1F4E3D";
const TANGERINE: &str = "#E07A2F";
const SAGE: &str = "#9DBFA8";

pub(super) fn cv_psychologist(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WARM_PAPER), |d, p| {
        ornament(d, p, (-90.0, -80.0, 430.0), "pieces.blob", SUN);
        ornament(d, p, (W - 150.0, H - 160.0, 200.0), "pieces.blob", SAGE);
        d.photo(p, (46.0, 40.0, 270.0, 270.0), round_clip(), "psicologa", (0.0, 0.0));
        Doc::outline_last(p, WHITE, 8.0);
        let (rx, rw) = (356.0, W - 396.0);
        d.text(
            p,
            (rx, 70.0, rw),
            "VALENTINA\nGÓMEZ",
            font("Poppins", 40.0, PINE).bold().line(0.82),
        );
        d.text(
            p,
            (rx, 186.0, rw),
            l.pick("Psicóloga y coach organizacional", "Psychologist and organisational coach"),
            font("Cormorant Garamond", 22.0, TANGERINE).italic(),
        );
        d.text(p, (rx, 236.0, rw), l.pick("SOBRE MÍ", "ABOUT ME"), font("Poppins", 13.0, PINE).bold().spaced(120.0));
        d.text(
            p,
            (rx, 262.0, rw),
            l.pick(
                "Acompaño a personas y equipos a cuidar su bienestar\ny a trabajar mejor juntos. Ocho años en psicología\nclínica y desarrollo humano en empresas.",
                "I help people and teams look after their wellbeing\nand work better together. Eight years in clinical\npsychology and people development in companies.",
            ),
            font("Lato", 12.0, GRAPHITE).line(1.5),
        );
        contact(
            d,
            p,
            (60.0, 372.0, 280.0),
            &[
                ("phone", "+57 318 765 4321"),
                ("mail", "valentina@correo.com"),
                ("map-pin", "Bucaramanga, Colombia"),
            ],
            (TANGERINE, font("Lato", 12.0, PINE)),
            28.0,
        );
        let label = |d: &mut Doc, p: &mut Page, (x, y, w): (f64, f64, f64), text: &str| {
            block(d, p, (x, y, w, 30.0), SUN, 6.0);
            d.text(p, (x + 14.0, y + 7.0, w - 28.0), text, font("Poppins", 12.0, PINE).bold().spaced(100.0));
        };
        let (lx, lw) = (50.0, 300.0);
        let head = font("Lato", 13.5, PINE).bold();
        let meta = font("Lato", 11.5, TANGERINE).italic();
        let body = font("Lato", 11.5, GRAPHITE).line(1.45);
        label(d, p, (lx, 490.0, lw), l.pick("FORMACIÓN", "EDUCATION"));
        let y = entries(
            d,
            p,
            (lx, 536.0, lw),
            &[
                (
                    l.pick("Psicología", "BSc in Psychology"),
                    "Universidad Industrial  ·  2011 – 2016",
                    "",
                ),
                (
                    l.pick("Especialización en Coaching", "Postgraduate in Coaching"),
                    l.pick("Escuela de Liderazgo  ·  2018", "School of Leadership  ·  2018"),
                    "",
                ),
                (
                    l.pick("Diplomado en Bienestar Laboral", "Diploma in Workplace Wellbeing"),
                    l.pick("Instituto de Psicología  ·  2021", "Institute of Psychology  ·  2021"),
                    "",
                ),
            ],
            (head, meta, body),
            12.0,
        );
        label(d, p, (lx, y + 10.0, lw), l.pick("CERTIFICACIONES", "CERTIFICATES"));
        d.text(
            p,
            (lx, y + 56.0, lw),
            l.pick(
                "•  Primeros auxilios psicológicos\n•  Mediación de conflictos\n•  Facilitación de talleres",
                "•  Psychological first aid\n•  Conflict mediation\n•  Workshop facilitation",
            ),
            body.line(1.7),
        );
        let y = y + 56.0 + height("1\n2\n3", body.line(1.7)) + 16.0;
        label(d, p, (lx, y, lw), l.pick("HABILIDADES", "SKILLS"));
        for (i, skill) in [
            l.pick("Escucha activa", "Active listening"),
            l.pick("Empatía", "Empathy"),
            l.pick("Liderazgo", "Leadership"),
            l.pick("Trabajo en equipo", "Teamwork"),
        ]
        .into_iter()
        .enumerate()
        {
            let (col, row) = (i % 2, i / 2);
            let (cx, cy) = (lx + col as f64 * 152.0, y + 46.0 + row as f64 * 40.0);
            block(d, p, (cx, cy, 144.0, 30.0), "#E5EFE8", 15.0);
            d.text(p, (cx, cy + 6.0, 144.0), skill, font("Lato", 11.5, PINE).bold().center());
        }
        let (rx, rw) = (390.0, W - 440.0);
        label(d, p, (rx, 490.0, rw), l.pick("EXPERIENCIA LABORAL", "WORK EXPERIENCE"));
        let y = entries(
            d,
            p,
            (rx, 536.0, rw),
            &[
                (
                    l.pick("Psicóloga y coach de bienestar", "Psychologist and wellbeing coach"),
                    l.pick("Consultora Florecer  ·  2020 – actual", "Florecer consultancy  ·  2020 – now"),
                    l.pick(
                        "•  Programas de bienestar para 12 empresas\n•  Coaching a líderes y mandos medios\n•  Talleres de manejo del estrés",
                        "•  Wellbeing programmes for 12 companies\n•  Coaching for leaders and managers\n•  Stress management workshops",
                    ),
                ),
                (
                    l.pick("Psicóloga clínica", "Clinical psychologist"),
                    l.pick("Centro de Salud Mental  ·  2016 – 2020", "Mental Health Centre  ·  2016 – 2020"),
                    l.pick(
                        "•  Atención individual y de familia\n•  Grupos de apoyo",
                        "•  Individual and family care\n•  Support groups",
                    ),
                ),
            ],
            (head, meta, body),
            18.0,
        );
        label(d, p, (rx, y + 4.0, rw), l.pick("PUBLICACIONES", "PUBLICATIONS"));
        d.text(
            p,
            (rx, y + 50.0, rw),
            l.pick(
                "Gómez, V. (2023). Bienestar en equipos remotos.\nRevista de Psicología Organizacional, 18(2).",
                "Gómez, V. (2023). Wellbeing in remote teams.\nJournal of Organisational Psychology, 18(2).",
            ),
            body,
        );
        ornament(d, p, (W - 80.0, 400.0, 46.0), "pieces.leaf", SAGE);
    });
    d.document()
}

// --------------------------------------------------------------- 7. adviser

const OCHRE: &str = "#D99A2B";
const SILVER: &str = "#F2F2F2";
const ASH: &str = "#4A4A4A";

pub(super) fn cv_adviser(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        block(d, p, (0.0, 0.0, W, 250.0), SILVER, 0.0);
        block(d, p, (0.0, 250.0, W, 50.0), OCHRE, 0.0);
        block(d, p, (0.0, 300.0, 330.0, H - 300.0), SILVER, 0.0);
        d.photo(p, (56.0, 46.0, 210.0, 230.0), rect_clip(24.0), "asesora", (0.0, 0.0));
        Doc::outline_last(p, WHITE, 6.0);
        d.text(
            p,
            (310.0, 74.0, W - 350.0),
            "JULIANA\nTORRES",
            font("Montserrat", 46.0, ASH).line(1.0).spaced(160.0),
        );
        d.text(
            p,
            (310.0, 263.0, W - 350.0),
            l.pick("ASESORA FINANCIERA", "FINANCIAL ADVISER"),
            font("Montserrat", 15.0, WHITE).bold().spaced(300.0),
        );
        let title = font("Montserrat", 14.0, ASH).bold().spaced(160.0);
        let body = font("Lato", 12.0, STONE).line(1.5);
        let (x, w) = (44.0, 250.0);
        contact(
            d,
            p,
            (x, 336.0, w),
            &[
                ("phone", "+57 314 909 1212"),
                ("mail", "juliana@correo.com"),
                ("map-pin", "Cartagena, Colombia"),
                ("world", "www.julianatorres.co"),
            ],
            (OCHRE, font("Lato", 12.0, ASH)),
            32.0,
        );
        d.text(p, (x, 476.0, w), l.pick("SOBRE MÍ", "ABOUT ME"), title);
        block(d, p, (x, 500.0, 40.0, 3.0), OCHRE, 1.5);
        d.text(
            p,
            (x, 514.0, w),
            l.pick(
                "Asesoro a familias y pequeñas\nempresas a ordenar sus\nfinanzas, invertir con criterio\ny planear su retiro. Hablo\nclaro y sin letra menuda.",
                "I help families and small\nbusinesses put their finances\nin order, invest with judgement\nand plan their retirement.\nPlain words, no small print.",
            ),
            body,
        );
        d.text(p, (x, 660.0, w), l.pick("EDUCACIÓN", "EDUCATION"), title);
        block(d, p, (x, 684.0, 40.0, 3.0), OCHRE, 1.5);
        entries(
            d,
            p,
            (x, 700.0, w),
            &[
                (
                    l.pick("Maestría en Finanzas", "MSc in Finance"),
                    "Universidad de los Andes  ·  2017",
                    "",
                ),
                (
                    l.pick("Economía", "BA in Economics"),
                    "Universidad de Cartagena  ·  2014",
                    "",
                ),
                (
                    l.pick("Asesora certificada", "Certified adviser"),
                    l.pick("Autorregulador del Mercado  ·  2018", "Market Self-Regulator  ·  2018"),
                    "",
                ),
            ],
            (
                font("Lato", 13.0, ASH).bold(),
                font("Lato", 11.5, STONE),
                body,
            ),
            12.0,
        );

        let (rx, rw) = (370.0, W - 410.0);
        d.text(p, (rx, 336.0, rw), l.pick("EXPERIENCIA", "EXPERIENCE"), title);
        block(d, p, (rx, 360.0, 40.0, 3.0), OCHRE, 1.5);
        let y = entries(
            d,
            p,
            (rx, 378.0, rw),
            &[
                (
                    l.pick("Asesora financiera independiente", "Independent financial adviser"),
                    l.pick("2020 – actual", "2020 – now"),
                    l.pick(
                        "Planes financieros para más de 150 familias.\nPortafolios de inversión a la medida.",
                        "Financial plans for more than 150 families.\nTailored investment portfolios.",
                    ),
                ),
                (
                    l.pick("Asesora de inversiones", "Investment adviser"),
                    l.pick("Banco del Litoral  ·  2016 – 2020", "Banco del Litoral  ·  2016 – 2020"),
                    l.pick(
                        "Clientes de banca personal con patrimonio alto.\nPrimer lugar regional en captación, 2019.",
                        "High-net-worth personal banking clients.\nFirst place in the region for new funds, 2019.",
                    ),
                ),
                (
                    l.pick("Analista de crédito", "Credit analyst"),
                    l.pick("Cooperativa Caribe  ·  2014 – 2016", "Cooperativa Caribe  ·  2014 – 2016"),
                    l.pick("Estudio de solicitudes y riesgo.", "Application and risk assessment."),
                ),
            ],
            (
                font("Lato", 14.0, ASH).bold(),
                font("Lato", 12.0, OCHRE).bold(),
                body,
            ),
            20.0,
        );
        d.text(p, (rx, y + 6.0, rw), l.pick("HABILIDADES", "SKILLS"), title);
        block(d, p, (rx, y + 30.0, 40.0, 3.0), OCHRE, 1.5);
        for (i, (skill, level)) in [
            (l.pick("Planeación financiera", "Financial planning"), 0.95),
            (l.pick("Análisis de riesgo", "Risk analysis"), 0.85),
            (l.pick("Inversiones", "Investments"), 0.9),
            (l.pick("Atención al cliente", "Client care"), 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let sy = y + 48.0 + i as f64 * 40.0;
            d.text(p, (rx, sy, rw), skill, font("Lato", 12.0, ASH));
            bar(d, p, (rx, sy + 20.0, rw, 6.0), level, (SILVER, OCHRE));
        }
    });
    d.document()
}

// ------------------------------------------------------------- 8. marketing

const CHARCOAL: &str = "#2F3136";
const CHARCOAL_SOFT: &str = "#3C3F46";
const AMBER: &str = "#F2A541";
const PEARL: &str = "#E4E6EA";

pub(super) fn cv_marketing(l: Lang) -> Document {
    let mut d = Doc::new();
    d.page(A4, solid(WHITE), |d, p| {
        block(d, p, (0.0, 0.0, W, 240.0), CHARCOAL, 0.0);
        let side = 280.0;
        block(d, p, (0.0, 240.0, side, H - 240.0), CHARCOAL_SOFT, 0.0);
        d.ellipse(p, (44.0, 36.0, 188.0, 188.0), AMBER, 1.0);
        Doc::lock_last(p);
        d.photo(p, (52.0, 44.0, 172.0, 172.0), round_clip(), "marketing", (0.0, 0.0));
        let (hx, hw) = (side, W - side - 40.0);
        d.text(p, (hx, 52.0, hw), "SOFÍA HERRERA", font("Bebas Neue", 62.0, WHITE).spaced(40.0));
        d.text(
            p,
            (hx, 124.0, hw),
            l.pick("MARKETING DIGITAL  ·  CONTENIDOS", "DIGITAL MARKETING  ·  CONTENT"),
            font("Montserrat", 12.0, AMBER).bold().spaced(240.0),
        );
        d.text(
            p,
            (hx, 160.0, hw),
            l.pick(
                "Hago que las marcas se encuentren con su público: estrategia,\ncontenido y datos para campañas que venden.",
                "I help brands meet their audience: strategy, content and\ndata for campaigns that sell.",
            ),
            font("Lato", 12.0, PEARL).line(1.5),
        );
        let title = font("Montserrat", 14.0, WHITE).bold().spaced(160.0);
        let (x, w) = (34.0, side - 62.0);
        d.text(p, (x, 280.0, w), l.pick("CONTACTO", "CONTACT"), title);
        contact(
            d,
            p,
            (x, 314.0, w),
            &[
                ("phone", "+57 316 300 4545"),
                ("mail", "sofia@correo.com"),
                ("world", "sofiaherrera.com"),
                ("map-pin", "Bogotá, Colombia"),
            ],
            (AMBER, font("Lato", 12.0, WHITE)),
            32.0,
        );
        d.text(p, (x, 464.0, w), l.pick("IDIOMAS", "LANGUAGES"), title);
        for (i, (name, level)) in [
            (l.pick("Español", "Spanish"), 1.0),
            (l.pick("Inglés", "English"), 0.9),
            (l.pick("Alemán", "German"), 0.4),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 498.0 + i as f64 * 42.0;
            d.text(p, (x, y, w), name, font("Lato", 12.0, WHITE));
            bar(d, p, (x, y + 20.0, w, 5.0), level, (CHARCOAL, AMBER));
        }
        d.text(p, (x, 646.0, w), l.pick("HABILIDADES", "SKILLS"), title);
        d.text(
            p,
            (x, 676.0, w),
            l.pick(
                "•  Estrategia de contenidos\n•  Pauta en redes y buscadores\n•  Analítica web\n•  Correo electrónico\n•  Comunicación de marca",
                "•  Content strategy\n•  Social and search ads\n•  Web analytics\n•  Email marketing\n•  Brand communication",
            ),
            font("Lato", 12.0, PEARL).line(1.7),
        );
        d.text(p, (x, 846.0, w), l.pick("REFERENCIAS", "REFERENCES"), title);
        d.text(
            p,
            (x, 876.0, w),
            l.pick(
                "Laura Pérez\nDirectora, Agencia Faro\n+57 300 000 0000",
                "Laura Pérez\nDirector, Agencia Faro\n+57 300 000 0000",
            ),
            font("Lato", 12.0, PEARL).line(1.5),
        );

        let (rx, rw) = (side + 40.0, W - side - 80.0);
        let section = |d: &mut Doc, p: &mut Page, y: f64, icon: &str, text: &str| {
            d.ellipse(p, (rx, y - 4.0, 34.0, 34.0), AMBER, 1.0);
            Doc::lock_last(p);
            d.icon_at(p, (rx + 17.0, y + 13.0, 18.0), icon, WHITE);
            d.text(p, (rx + 48.0, y + 2.0, rw - 48.0), text, font("Montserrat", 15.0, CHARCOAL).bold().spaced(140.0));
            block(d, p, (rx + 48.0, y + 30.0, rw - 48.0, 1.5), PEARL, 0.0);
        };
        let head = font("Lato", 14.0, CHARCOAL).bold();
        let meta = font("Lato", 12.0, AMBER).bold();
        let body = font("Lato", 12.0, STONE).line(1.45);
        section(d, p, 282.0, "briefcase", l.pick("EXPERIENCIA", "EXPERIENCE"));
        let y = entries(
            d,
            p,
            (rx + 48.0, 330.0, rw - 48.0),
            &[
                (
                    l.pick("Líder de marketing digital", "Digital marketing lead"),
                    l.pick("Agencia Faro  ·  2021 – actual", "Agencia Faro  ·  2021 – now"),
                    l.pick(
                        "Estrategia de 18 marcas; el tráfico orgánico\ncreció un 120 % en un año.",
                        "Strategy for 18 brands; organic traffic grew\n120% in a year.",
                    ),
                ),
                (
                    l.pick("Analista de contenidos", "Content analyst"),
                    l.pick("Moda Andina  ·  2018 – 2021", "Moda Andina  ·  2018 – 2021"),
                    l.pick(
                        "Calendario editorial, fotografía y pauta.\nLa comunidad pasó de 8.000 a 95.000 seguidores.",
                        "Editorial calendar, photography and ads.\nThe community grew from 8,000 to 95,000 followers.",
                    ),
                ),
                (
                    l.pick("Asistente de comunicación", "Communications assistant"),
                    l.pick("Revista Urbana  ·  2016 – 2018", "Revista Urbana  ·  2016 – 2018"),
                    l.pick("Notas de prensa y boletines.", "Press releases and newsletters."),
                ),
            ],
            (head, meta, body),
            20.0,
        );
        section(d, p, y + 10.0, "school", l.pick("EDUCACIÓN", "EDUCATION"));
        let y = entries(
            d,
            p,
            (rx + 48.0, y + 58.0, rw - 48.0),
            &[
                (
                    l.pick("Comunicación Social", "BA in Communication"),
                    "Universidad Javeriana  ·  2013 – 2018",
                    "",
                ),
                (
                    l.pick("Especialización en Marketing Digital", "Postgraduate in Digital Marketing"),
                    l.pick("Universidad EAN  ·  2020", "Universidad EAN  ·  2020"),
                    "",
                ),
            ],
            (head, meta, body),
            12.0,
        );
        section(d, p, y + 10.0, "certificate", l.pick("CURSOS", "COURSES"));
        d.text(
            p,
            (rx + 48.0, y + 58.0, rw - 48.0),
            l.pick(
                "•  Analítica de datos para marketing · 2023\n•  Publicidad en buscadores · 2022\n•  Redacción persuasiva · 2021",
                "•  Data analytics for marketing · 2023\n•  Search advertising · 2022\n•  Persuasive copywriting · 2021",
            ),
            body.line(1.7),
        );
    });
    d.document()
}
