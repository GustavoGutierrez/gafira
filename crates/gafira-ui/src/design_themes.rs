//! Themes (spec 136): the catalogue of palettes and font sets, the theme
//! a card gives a page, and the roles suggested for the elements of a
//! design that has none.
//!
//! Three things that do not know of each other:
//!
//! - the catalogue and [`theme_of`]: a table of colours and families by
//!   role, made from a card alone;
//! - [`suggest`]: which paints and letters of a page could follow which
//!   role. It reads the page and changes nothing; the person confirms it;
//! - [`low_contrast`]: what to look at once a theme shows.
//!
//! Choosing a theme never reads the elements: it replaces the table of
//! the page ([`gafira_edit::SetPageThemes`]).

use std::collections::BTreeMap;

use gafira_color::Color;
use gafira_doc::{
    ColorLink, ColorRole, FontLink, Node, NodeId, NodeKind, Page, PageBackground, PageTheme,
    PaintSlot, TextRole, ThemeLinks, text_family,
};

use crate::colors::hex;

/// The version of the catalogue: it grows when a table changes.
pub(crate) const VERSION: u32 = 1;

/// Where the colours of a card come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// A palette of Gafira's own.
    Gafira,
    /// A composition of Gafira from Open Color 1.9.1 (MIT).
    OpenColor,
    /// A composition of Gafira from Radix Colors 3.0.0 (MIT).
    Radix,
}

impl Source {
    /// The name shown as the origin of a card.
    pub(crate) const fn credit(self) -> &'static str {
        match self {
            Self::Gafira => "Gafira",
            Self::OpenColor => "Open Color 1.9.1",
            Self::Radix => "Radix Colors 3.0.0",
        }
    }
}

/// A card of the catalogue: ground, surface, text, first and second
/// accent, and the font set that goes with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Preset {
    pub(crate) id: &'static str,
    /// Its name in Spanish and in English.
    pub(crate) name: (&'static str, &'static str),
    pub(crate) colors: [u32; 5],
    /// The index of its font set in [`PROFILES`].
    pub(crate) profile: usize,
    pub(crate) source: Source,
    /// The scales and steps of the source its colours are, in order.
    pub(crate) steps: &'static str,
}

/// A second table of a card.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Variant {
    /// The id of the card it belongs to.
    pub(crate) of: &'static str,
    pub(crate) id: &'static str,
    pub(crate) name: (&'static str, &'static str),
    pub(crate) colors: [u32; 5],
}

/// A font set: the families of the title, the subtitle and the body, all
/// of them in Gafira's own library.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Profile {
    pub(crate) name: (&'static str, &'static str),
    pub(crate) title: &'static str,
    pub(crate) subtitle: &'static str,
    pub(crate) body: &'static str,
}

/// The eight font sets (§7). Where the spec names a family Gafira does
/// not carry, the closest one of its library stands in.
pub(crate) const PROFILES: [Profile; 8] = [
    Profile {
        name: ("Institucional", "Institutional"),
        title: "Inter",
        subtitle: "Inter",
        body: "Inter",
    },
    Profile {
        name: ("Editorial", "Editorial"),
        title: "DM Serif Display",
        subtitle: "Open Sans",
        body: "Open Sans",
    },
    Profile {
        name: ("Natural", "Natural"),
        title: "Source Serif 4",
        subtitle: "DM Sans",
        body: "DM Sans",
    },
    Profile {
        name: ("Lúdico", "Playful"),
        title: "Poppins",
        subtitle: "Poppins",
        body: "Poppins",
    },
    Profile {
        name: ("Contemporáneo", "Contemporary"),
        title: "Manrope",
        subtitle: "Inter",
        body: "Inter",
    },
    Profile {
        name: ("Técnico", "Technical"),
        title: "League Spartan",
        subtitle: "Roboto",
        body: "Roboto",
    },
    Profile {
        name: ("Retro", "Retro"),
        title: "Archivo Black",
        subtitle: "Arimo",
        body: "Arimo",
    },
    Profile {
        name: ("Ceremonial", "Ceremonial"),
        title: "Cormorant Garamond",
        subtitle: "EB Garamond",
        body: "EB Garamond",
    },
];

pub(crate) const PRESETS: [Preset; 54] = [
    Preset {
        id: "gala-de-bronce",
        name: ("Gala de Bronce", "Bronze Gala"),
        colors: [0x141A26, 0x252D39, 0xF3E9DA, 0xDBA253, 0xA86753],
        profile: 1,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "brisa-de-sal",
        name: ("Brisa de Sal", "Salt Breeze"),
        colors: [0xF1F7F5, 0xDCEAEC, 0x183740, 0x247C89, 0xDC875D],
        profile: 0,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "jardin-de-romero",
        name: ("Jardín de Romero", "Rosemary Garden"),
        colors: [0xF6F5E8, 0xE8EDD9, 0x263929, 0x517953, 0xB77946],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "mercado-de-guayaba",
        name: ("Mercado de Guayaba", "Guava Market"),
        colors: [0xFFF3EC, 0xFCE1D6, 0x51282D, 0xDB6470, 0x548873],
        profile: 4,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "leche-de-lavanda",
        name: ("Leche de Lavanda", "Lavender Milk"),
        colors: [0xF7F2FA, 0xECE0F3, 0x382D4E, 0x9276AA, 0xE19CA8],
        profile: 3,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "carbon-y-lino",
        name: ("Carbón y Lino", "Charcoal and Linen"),
        colors: [0xF8F6F0, 0xE8E4DC, 0x27292C, 0x5F7180, 0xA98061],
        profile: 5,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "taller-de-terracota",
        name: ("Taller de Terracota", "Terracotta Workshop"),
        colors: [0xFBF1E7, 0xECD8C9, 0x432821, 0xB45742, 0x5C7771],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "archivo-niebla",
        name: ("Archivo Niebla", "Mist Archive"),
        colors: [0xF2F4F7, 0xE1E8ED, 0x253440, 0x416582, 0x728E87],
        profile: 0,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "tropico-de-tarde",
        name: ("Trópico de Tarde", "Afternoon Tropic"),
        colors: [0xFFF8DF, 0xF3E8B0, 0x253B3A, 0x168B82, 0xE78C4F],
        profile: 4,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "ventana-polar",
        name: ("Ventana Polar", "Polar Window"),
        colors: [0x121D32, 0x24334D, 0xE9F4FC, 0x70B6E4, 0xB3D5C2],
        profile: 5,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "rosa-de-arcilla",
        name: ("Rosa de Arcilla", "Clay Rose"),
        colors: [0xFAF0EC, 0xF0DDD5, 0x512F38, 0xAC5E73, 0x7C7E65],
        profile: 7,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "cosecha-dorada",
        name: ("Cosecha Dorada", "Golden Harvest"),
        colors: [0xFFF7DB, 0xF4E5B5, 0x493521, 0xBA7934, 0x687749],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "cafe-de-patio",
        name: ("Café de Patio", "Courtyard Coffee"),
        colors: [0xF5EADF, 0xE8D0BA, 0x412B22, 0x936044, 0x618178],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "tinta-de-libreria",
        name: ("Tinta de Librería", "Bookshop Ink"),
        colors: [0xF7F4EF, 0xEEE6D9, 0x252740, 0x586394, 0xAD6F51],
        profile: 1,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "verde-de-montana",
        name: ("Verde de Montaña", "Mountain Green"),
        colors: [0xECF3ED, 0xD7E8DC, 0x17362E, 0x3B7D62, 0xBA8851],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "azul-de-ingenieria",
        name: ("Azul de Ingeniería", "Engineering Blue"),
        colors: [0xEEF4FF, 0xDCE7F8, 0x1C3457, 0x3470A8, 0xB97447],
        profile: 5,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "melon-suave",
        name: ("Melón Suave", "Soft Melon"),
        colors: [0xFFF3EA, 0xFCE3CE, 0x47343D, 0xDA8574, 0x789899],
        profile: 3,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "pizarra-cobalto",
        name: ("Pizarra Cobalto", "Cobalt Slate"),
        colors: [0x182340, 0x283653, 0xECEDF8, 0x7F9BE8, 0xEE9D72],
        profile: 5,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "bosque-de-niebla",
        name: ("Bosque de Niebla", "Misty Forest"),
        colors: [0x182C28, 0x2A4239, 0xF1F1E1, 0xA6BE85, 0xD6A76F],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "papel-de-algodon",
        name: ("Papel de Algodón", "Cotton Paper"),
        colors: [0xFDFAF0, 0xEEE7D8, 0x3B3430, 0x8A7565, 0x788F83],
        profile: 7,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "granate-de-gala",
        name: ("Granate de Gala", "Gala Garnet"),
        colors: [0x2B1825, 0x462536, 0xFAF0EE, 0xD899A4, 0xC59B67],
        profile: 7,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "menta-de-estudio",
        name: ("Menta de Estudio", "Studio Mint"),
        colors: [0xF1F9F3, 0xDDF0E7, 0x27433D, 0x388579, 0x9A71A7],
        profile: 4,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "mostaza-impresa",
        name: ("Mostaza Impresa", "Printed Mustard"),
        colors: [0xFAF2D9, 0xECDFB9, 0x372D24, 0xB17D29, 0x556E77],
        profile: 6,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "cometa-de-coral",
        name: ("Cometa de Coral", "Coral Kite"),
        colors: [0xFFF7F4, 0xFCE4DD, 0x502C34, 0xE57161, 0x4D80AE],
        profile: 6,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "ciruela-de-medianoche",
        name: ("Ciruela de Medianoche", "Midnight Plum"),
        colors: [0x231F38, 0x36314E, 0xEFE9F7, 0xA799DA, 0xE199B4],
        profile: 1,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "arena-de-taller",
        name: ("Arena de Taller", "Workshop Sand"),
        colors: [0xF3EEE5, 0xE6D8C4, 0x35403A, 0x89765E, 0x4F7F79],
        profile: 2,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "azul-de-biblioteca",
        name: ("Azul de Biblioteca", "Library Blue"),
        colors: [0xEEF2F7, 0xDAE4ED, 0x24394E, 0x4D739C, 0xB08764],
        profile: 1,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "durazno-de-papel",
        name: ("Durazno de Papel", "Paper Peach"),
        colors: [0xFFF7EB, 0xFBE6D1, 0x493444, 0xC97570, 0x729A71],
        profile: 3,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "marea-de-jade",
        name: ("Marea de Jade", "Jade Tide"),
        colors: [0x112F33, 0x214548, 0xE8F4ED, 0x79C3B4, 0xF0B17C],
        profile: 4,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "feria-violeta",
        name: ("Feria Violeta", "Violet Fair"),
        colors: [0xFBF3FA, 0xF2E0EF, 0x422B4E, 0x9D5BA4, 0x537F87],
        profile: 6,
        source: Source::Gafira,
        steps: "",
    },
    Preset {
        id: "indigo-de-direccion",
        name: ("Índigo de Dirección", "Boardroom Indigo"),
        colors: [0xEDF2FF, 0xBAC8FF, 0x212529, 0x4263EB, 0x12B886],
        profile: 0,
        source: Source::OpenColor,
        steps: "indigo-0 / indigo-2 / gray-9 / indigo-7 / teal-6",
    },
    Preset {
        id: "cian-de-expedicion",
        name: ("Cian de Expedición", "Expedition Cyan"),
        colors: [0xE3FAFC, 0x99E9F2, 0x212529, 0x0C8599, 0xFCC419],
        profile: 5,
        source: Source::OpenColor,
        steps: "cyan-0 / cyan-2 / gray-9 / cyan-8 / yellow-5",
    },
    Preset {
        id: "menta-de-laboratorio",
        name: ("Menta de Laboratorio", "Laboratory Mint"),
        colors: [0xE6FCF5, 0x96F2D7, 0x212529, 0x099268, 0x228BE6],
        profile: 5,
        source: Source::OpenColor,
        steps: "teal-0 / teal-2 / gray-9 / teal-8 / blue-6",
    },
    Preset {
        id: "oliva-de-mercado",
        name: ("Oliva de Mercado", "Market Olive"),
        colors: [0xF4FCE3, 0xD8F5A2, 0x212529, 0x66A80F, 0xFD7E14],
        profile: 2,
        source: Source::OpenColor,
        steps: "lime-0 / lime-2 / gray-9 / lime-8 / orange-6",
    },
    Preset {
        id: "naranja-tipografica",
        name: ("Naranja Tipográfica", "Letterpress Orange"),
        colors: [0xFFF4E6, 0xFFD8A8, 0x212529, 0xE8590C, 0xAE3EC9],
        profile: 6,
        source: Source::OpenColor,
        steps: "orange-0 / orange-2 / gray-9 / orange-8 / grape-7",
    },
    Preset {
        id: "frambuesa-de-estudio",
        name: ("Frambuesa de Estudio", "Studio Raspberry"),
        colors: [0xFFF0F6, 0xFCC2D7, 0x212529, 0xC2255C, 0x7950F2],
        profile: 4,
        source: Source::OpenColor,
        steps: "pink-0 / pink-2 / gray-9 / pink-8 / violet-6",
    },
    Preset {
        id: "violeta-de-escena",
        name: ("Violeta de Escena", "Stage Violet"),
        colors: [0xF3F0FF, 0xD0BFFF, 0x212529, 0x6741D9, 0xE64980],
        profile: 4,
        source: Source::OpenColor,
        steps: "violet-0 / violet-2 / gray-9 / violet-8 / pink-6",
    },
    Preset {
        id: "papel-de-azafran",
        name: ("Papel de Azafrán", "Saffron Paper"),
        colors: [0xFFF9DB, 0xFFEC99, 0x212529, 0xF08C00, 0x4C6EF5],
        profile: 1,
        source: Source::OpenColor,
        steps: "yellow-0 / yellow-2 / gray-9 / yellow-8 / indigo-6",
    },
    Preset {
        id: "zafiro-y-ladrillo",
        name: ("Zafiro y Ladrillo", "Sapphire and Brick"),
        colors: [0xE7F5FF, 0xA5D8FF, 0x212529, 0x1971C2, 0xF03E3E],
        profile: 0,
        source: Source::OpenColor,
        steps: "blue-0 / blue-2 / gray-9 / blue-8 / red-7",
    },
    Preset {
        id: "lapiz-digital",
        name: ("Lápiz Digital", "Digital Pencil"),
        colors: [0xF8F9FA, 0xE9ECEF, 0x212529, 0x1C7ED6, 0xBE4BDB],
        profile: 5,
        source: Source::OpenColor,
        steps: "gray-0 / gray-2 / gray-9 / blue-7 / grape-6",
    },
    Preset {
        id: "brote-y-flor",
        name: ("Brote y Flor", "Sprout and Bloom"),
        colors: [0xEBFBEE, 0xB2F2BB, 0x212529, 0x2F9E44, 0xF06595],
        profile: 3,
        source: Source::OpenColor,
        steps: "green-0 / green-2 / gray-9 / green-8 / pink-5",
    },
    Preset {
        id: "neblina-de-uva",
        name: ("Neblina de Uva", "Grape Haze"),
        colors: [0xF8F0FC, 0xEEBEFA, 0x212529, 0x9C36B5, 0x15AABF],
        profile: 7,
        source: Source::OpenColor,
        steps: "grape-0 / grape-2 / gray-9 / grape-8 / cyan-6",
    },
    Preset {
        id: "jade-arquitectonico",
        name: ("Jade Arquitectónico", "Architectural Jade"),
        colors: [0xFBFEFD, 0xE6E9E8, 0x1A211E, 0x29A383, 0xA18072],
        profile: 2,
        source: Source::Radix,
        steps: "jade-1 / sage-4 / sage-12 / jade-9 / bronze-9",
    },
    Preset {
        id: "tinta-indigo",
        name: ("Tinta Índigo", "Indigo Ink"),
        colors: [0x111113, 0x272A2D, 0xEDEEF0, 0x3E63DD, 0x23AFD0],
        profile: 5,
        source: Source::Radix,
        steps: "slate-dark-1 / slate-dark-4 / slate-dark-12 / indigo-dark-9 / cyan-dark-10",
    },
    Preset {
        id: "iris-de-galeria",
        name: ("Iris de Galería", "Gallery Iris"),
        colors: [0xFDFDFF, 0xE6E7FF, 0x272962, 0x5B5BD6, 0xAB4ABA],
        profile: 1,
        source: Source::Radix,
        steps: "iris-1 / iris-4 / iris-12 / iris-9 / plum-9",
    },
    Preset {
        id: "carmesi-de-pasarela",
        name: ("Carmesí de Pasarela", "Runway Crimson"),
        colors: [0xFFFCFD, 0xEAE7EC, 0x211F26, 0xE93D82, 0xE54666],
        profile: 1,
        source: Source::Radix,
        steps: "crimson-1 / mauve-4 / mauve-12 / crimson-9 / ruby-9",
    },
    Preset {
        id: "bronce-de-autor",
        name: ("Bronce de Autor", "Signature Bronze"),
        colors: [0xFDFDFC, 0xE9E8E6, 0x21201C, 0xA18072, 0xAD7F58],
        profile: 7,
        source: Source::Radix,
        steps: "sand-1 / sand-4 / sand-12 / bronze-9 / brown-9",
    },
    Preset {
        id: "tomate-y-trigo",
        name: ("Tomate y Trigo", "Tomato and Wheat"),
        colors: [0xFEFDFB, 0xE9E8E6, 0x21201C, 0xE54D2E, 0xFFC53D],
        profile: 6,
        source: Source::Radix,
        steps: "amber-1 / sand-4 / sand-12 / tomato-9 / amber-9",
    },
    Preset {
        id: "petroleo-escenico",
        name: ("Petróleo Escénico", "Stage Teal"),
        colors: [0x0D1514, 0x023B37, 0xADF0DD, 0x12A594, 0xFFC53D],
        profile: 4,
        source: Source::Radix,
        steps: "teal-dark-1 / teal-dark-4 / teal-dark-12 / teal-dark-9 / amber-dark-9",
    },
    Preset {
        id: "ciruela-de-club",
        name: ("Ciruela de Club", "Club Plum"),
        colors: [0x181118, 0x451D47, 0xF4D4F4, 0xAB4ABA, 0xDE51A8],
        profile: 4,
        source: Source::Radix,
        steps: "plum-dark-1 / plum-dark-4 / plum-dark-12 / plum-dark-9 / pink-dark-10",
    },
    Preset {
        id: "oro-mineral",
        name: ("Oro Mineral", "Mineral Gold"),
        colors: [0x111110, 0x2A2A28, 0xEEEEEC, 0x978365, 0xFFD60A],
        profile: 7,
        source: Source::Radix,
        steps: "sand-dark-1 / sand-dark-4 / sand-dark-12 / gold-dark-9 / amber-dark-10",
    },
    Preset {
        id: "citrino-de-primavera",
        name: ("Citrino de Primavera", "Spring Citrine"),
        colors: [0xFCFDFA, 0xE7E9E7, 0x1D211C, 0xBDEE63, 0x3E9B4F],
        profile: 3,
        source: Source::Radix,
        steps: "lime-1 / olive-4 / olive-12 / lime-9 / grass-10",
    },
    Preset {
        id: "cielo-civico",
        name: ("Cielo Cívico", "Civic Sky"),
        colors: [0xF9FEFF, 0xE8E8EC, 0x1C2024, 0x7CE2FE, 0x0588F0],
        profile: 0,
        source: Source::Radix,
        steps: "sky-1 / slate-4 / slate-12 / sky-9 / blue-10",
    },
    Preset {
        id: "noche-de-neon",
        name: ("Noche de Neón", "Neon Night"),
        colors: [0x111111, 0x2A2A2A, 0xEEEEEE, 0xBDEE63, 0x7D66D9],
        profile: 5,
        source: Source::Radix,
        steps: "gray-dark-1 / gray-dark-4 / gray-dark-12 / lime-dark-9 / violet-dark-10",
    },
];

pub(crate) const VARIANTS: [Variant; 6] = [
    Variant {
        of: "gala-de-bronce",
        id: "papel-calido",
        name: ("Papel cálido", "Warm paper"),
        colors: [0xF3E9DA, 0xE8D9C3, 0x141A26, 0xA86753, 0xDBA253],
    },
    Variant {
        of: "brisa-de-sal",
        id: "azul-nocturno",
        name: ("Azul nocturno", "Night blue"),
        colors: [0x183740, 0x254C56, 0xF1F7F5, 0x80BBBC, 0xDC875D],
    },
    Variant {
        of: "jardin-de-romero",
        id: "invernadero",
        name: ("Invernadero", "Greenhouse"),
        colors: [0x263929, 0x394F3E, 0xF6F5E8, 0xB4C68E, 0xC9935A],
    },
    Variant {
        of: "leche-de-lavanda",
        id: "lavanda-nocturna",
        name: ("Lavanda nocturna", "Night lavender"),
        colors: [0x382D4E, 0x514365, 0xF7F2FA, 0xBBA2D1, 0xE19CA8],
    },
    Variant {
        of: "carbon-y-lino",
        id: "carbon",
        name: ("Carbón", "Charcoal"),
        colors: [0x27292C, 0x3F4348, 0xF8F6F0, 0xB3C2CF, 0xBF9D7A],
    },
    Variant {
        of: "marea-de-jade",
        id: "mar-en-calma",
        name: ("Mar en calma", "Calm sea"),
        colors: [0xE8F4ED, 0xD4E8DF, 0x112F33, 0x3D827B, 0xC47F4F],
    },
];

/// The inks a text on a solid colour is given, in the order they are
/// tried: dark, white, and pure black as the last resort.
const INKS: [u32; 3] = [0x11_1827, 0xFF_FFFF, 0x00_0000];

/// The least contrast of normal text and of large text (WCAG 2.2).
pub(crate) const NORMAL_TEXT: f64 = 4.5;
pub(crate) const LARGE_TEXT: f64 = 3.0;

/// The relative luminance of an sRGB colour `0xRRGGBB`.
fn luminance(code: u32) -> f64 {
    let channel = |shift: u32| {
        let v = f64::from((code >> shift) & 0xFF) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// The contrast ratio of two sRGB colours, 1 to 21.
pub(crate) fn contrast(a: u32, b: u32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `color` as `0xRRGGBB`, its alpha left out.
pub(crate) fn code_of(color: Color) -> u32 {
    let Color::Srgb(c) = color.convert(gafira_color::ColorSpaceId::Srgb) else {
        return 0;
    };
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b)
}

/// The ink for text on `ground`: the first of [`INKS`] that reads on it.
pub(crate) fn ink_on(ground: u32) -> u32 {
    INKS.into_iter()
        .find(|ink| contrast(*ink, ground) >= NORMAL_TEXT)
        .unwrap_or(INKS[2])
}

/// The card with this id.
pub(crate) fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.id == id)
}

/// The variants of the card `id`, in their order.
pub(crate) fn variants(id: &str) -> impl Iterator<Item = &'static Variant> {
    VARIANTS.iter().filter(move |variant| variant.of == id)
}

/// Whether the ground of these colours is a dark one.
pub(crate) fn dark(colors: &[u32; 5]) -> bool {
    luminance(colors[0]) < 0.18
}

/// The colours by role of a table of five: ground, surface, text and the
/// two accents as given; the text on the surface and on each accent is
/// the ink that reads on it.
fn colors_by_role(colors: &[u32; 5]) -> BTreeMap<ColorRole, Color> {
    let [ground, surface, text, first, second] = *colors;
    [
        (ColorRole::Canvas, ground),
        (ColorRole::Surface, surface),
        (ColorRole::TextPrimary, text),
        (ColorRole::TextSecondary, text),
        (ColorRole::TextOnSurface, ink_on(surface)),
        (ColorRole::TextOnAccent1, ink_on(first)),
        (ColorRole::TextOnAccent2, ink_on(second)),
        (ColorRole::Accent1, first),
        (ColorRole::Accent2, second),
        (ColorRole::Border, text),
    ]
    .into_iter()
    .map(|(role, code)| (role, hex(code)))
    .collect()
}

/// A colour of a palette this close to the ground is a surface on it,
/// not an accent.
const NEAR_GROUND: f64 = 1.6;
/// A colour of a palette reads as text from this contrast on.
const BRAND_TEXT: f64 = 7.0;

/// `a` with this share of `b` in it.
fn mixed(a: u32, b: u32, share: f64) -> u32 {
    let channel = |shift: u32| {
        let (x, y) = (
            f64::from((a >> shift) & 0xFF),
            f64::from((b >> shift) & 0xFF),
        );
        ((x + (y - x) * share).round() as u32).min(255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// The table of five a palette of a brand gives, light or dark: ground,
/// surface, text and two accents. `None` for an empty palette.
///
/// - The ground is the lightest colour of the palette (the darkest for
///   the dark table) when it is light (dark) enough, or else a neutral.
/// - The text is the colour of the palette that reads best on the
///   ground, when it reads well; or else the ink that does.
/// - The accents are the other colours that tell from the ground, the
///   in the order of the palette; with one, it is both; with none, the
///   text.
/// - The surface is a colour of the palette close to the ground, or the
///   ground with a little of the first accent.
pub(crate) fn brand_table(palette: &[u32], dark: bool) -> Option<[u32; 5]> {
    if palette.is_empty() {
        return None;
    }
    let by_light = |a: &u32, b: &u32| luminance(*a).total_cmp(&luminance(*b));
    let ground = if dark {
        palette
            .iter()
            .copied()
            .min_by(by_light)
            .filter(|c| luminance(*c) <= 0.05)
            .unwrap_or(INKS[0])
    } else {
        palette
            .iter()
            .copied()
            .max_by(by_light)
            .filter(|c| luminance(*c) >= 0.8)
            .unwrap_or(0xFF_FFFF)
    };
    let text = palette
        .iter()
        .copied()
        .filter(|c| contrast(*c, ground) >= BRAND_TEXT)
        .max_by(|a, b| contrast(*a, ground).total_cmp(&contrast(*b, ground)))
        .unwrap_or_else(|| ink_on(ground));
    let mut rest: Vec<u32> = Vec::new();
    for color in palette {
        if *color != ground && *color != text && !rest.contains(color) {
            rest.push(*color);
        }
    }
    // In the order of the palette: a brand lists its main colour first.
    let accents: Vec<u32> = rest
        .iter()
        .copied()
        .filter(|c| contrast(*c, ground) >= NEAR_GROUND)
        .collect();
    let first = accents.first().copied().unwrap_or(text);
    let second = accents.get(1).copied().unwrap_or(first);
    let surface = rest
        .iter()
        .copied()
        .find(|c| contrast(*c, ground) < NEAR_GROUND)
        .unwrap_or_else(|| mixed(ground, first, 0.1));
    Some([ground, surface, text, first, second])
}

/// The theme the palette `palette` of the brand `kit` gives, light or
/// dark: its colours by [`brand_table`] and the families of its text
/// styles, the first the title and the last the body. `None` when the
/// kit has no such palette or it is empty.
pub(crate) fn brand_theme(
    kit: &crate::brand::BrandKit,
    palette: usize,
    dark: bool,
) -> Option<PageTheme> {
    let codes: Vec<u32> = kit
        .palettes
        .get(palette)?
        .colors
        .iter()
        .map(|color| color.rgb)
        .collect();
    let table = brand_table(&codes, dark)?;
    let mut fonts = BTreeMap::new();
    if let (Some(title), Some(body)) = (kit.styles.first(), kit.styles.last()) {
        let subtitle = kit.styles.get(1).filter(|_| kit.styles.len() > 2);
        fonts.insert(TextRole::Title, title.font.clone());
        fonts.insert(TextRole::Subtitle, subtitle.unwrap_or(title).font.clone());
        fonts.insert(TextRole::Body, body.font.clone());
    }
    Some(PageTheme {
        id: format!("{BRAND}{}", kit.id),
        version: VERSION,
        variant: Some(format!("{palette}:{}", if dark { "dark" } else { "light" })),
        colors: colors_by_role(&table),
        fonts,
    })
}

/// What the id of a theme of a brand starts with.
pub(crate) const BRAND: &str = "brand:";

/// What of a card is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Mode {
    /// «Tema completo».
    #[default]
    Full,
    /// «Solo colores».
    Colors,
    /// «Solo tipografía».
    Fonts,
}

/// The theme the card `preset`, in its `variant` if any, gives a page
/// whose theme was `current`: the whole card, or its colours or families
/// alone over what the page had.
///
/// It takes the card and the table of the page, never its elements.
pub(crate) fn theme_of(
    preset: &Preset,
    variant: Option<&Variant>,
    mode: Mode,
    current: Option<&PageTheme>,
) -> PageTheme {
    let colors = variant.map_or(&preset.colors, |v| &v.colors);
    let profile = &PROFILES[preset.profile.min(PROFILES.len() - 1)];
    let fonts: BTreeMap<TextRole, String> = [
        (TextRole::Title, profile.title),
        (TextRole::Subtitle, profile.subtitle),
        (TextRole::Body, profile.body),
    ]
    .into_iter()
    .map(|(role, family)| (role, family.to_owned()))
    .collect();
    let whole = PageTheme {
        id: preset.id.to_owned(),
        version: VERSION,
        variant: variant.map(|v| v.id.to_owned()),
        colors: colors_by_role(colors),
        fonts,
    };
    match (mode, current) {
        (Mode::Full, _) => whole,
        // The colours of the card over the families the page had: it is
        // no longer the whole card, so it keeps no name of its own.
        (Mode::Colors, current) => PageTheme {
            fonts: current.map(|c| c.fonts.clone()).unwrap_or_default(),
            ..whole
        },
        (Mode::Fonts, current) => PageTheme {
            id: current.map(|c| c.id.clone()).unwrap_or_default(),
            version: current.map_or(VERSION, |c| c.version),
            variant: current.and_then(|c| c.variant.clone()),
            colors: current.map(|c| c.colors.clone()).unwrap_or_default(),
            fonts: whole.fonts,
        },
    }
}

/// The roles suggested for a page: the links of each element that would
/// get any, and the colour the solid background would be linked with.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Suggestion {
    pub(crate) nodes: Vec<(NodeId, ThemeLinks)>,
    pub(crate) ground: Option<Color>,
}

/// A shape covering this share of the page is its ground.
const GROUND: f64 = 0.9;
/// A shape covering this share of the page is a surface.
const SURFACE: f64 = 0.12;
/// A text this many times the size of the body is a title.
const TITLE: f64 = 1.45;
/// A text this many times the size of the body is a subtitle.
const SUBTITLE: f64 = 1.15;

/// The nodes of `page` back to front, each before what it holds.
fn in_order(page: &Page) -> Vec<&Node> {
    let mut out = Vec::new();
    let mut stack: Vec<NodeId> = page.roots.iter().rev().copied().collect();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(node) = page.node(id) {
            out.push(node);
            stack.extend(node.children.iter().rev().copied());
        }
    }
    out
}

/// How much of the box of `inner` lies in the box of `outer`, 0 to 1.
fn held(inner: &Node, outer: &Node) -> f64 {
    let (a, b) = (&inner.base.placement, &outer.base.placement);
    let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    let area = a.w * a.h;
    if area > 0.0 && w > 0.0 && h > 0.0 {
        w * h / area
    } else {
        0.0
    }
}

/// The roles a page could take (spec 136, §4.1): what a paint is for is
/// read from what the element is and where it sits, never from how often
/// its colour shows.
///
/// - The solid background of the page and a shape that covers it are the
///   ground. A large shape is a surface; of the other colours of shapes,
///   the one that covers most is the first accent and the next the
///   second. A colour beyond those stays as it is.
/// - A text takes the role of what it sits on: the ground, a surface or
///   an accent. On the ground, letters of an accent colour follow that
///   accent, the colour of most letters is the text and every other one
///   the supporting text, so none is left behind when the ground turns.
///   A text over a photo, or over a shape of a fixed colour, stays as it
///   is.
/// - Outlines and lines of a colour with a role follow it; the first
///   other colour is the border.
/// - The body is the size most letters are; larger texts are subtitles
///   and titles.
///
/// The same page gives the same suggestion. Nothing is changed.
pub(crate) fn suggest(page: &Page, (w, h): (f64, f64)) -> Suggestion {
    let nodes = in_order(page);
    let page_area = w * h;
    // The white of a page without a background is its ground too.
    let ground = page.ground();
    let mut ground_color: Option<Color> = None;
    if let Some(PageBackground::Solid(color)) = page.background {
        ground_color = Some(color);
    }
    // The fills, by what they are.
    let mut fills: BTreeMap<NodeId, ColorRole> = BTreeMap::new();
    let mut surface_color: Option<Color> = None;
    let mut areas: Vec<(Color, f64)> = Vec::new();
    // The bands of a gauge say something with their colours (S154-03).
    let banded = |node: &Node| {
        matches!(&node.kind, NodeKind::Shape(shape)
            if shape.gauge.as_ref().is_some_and(|g| g.role == gafira_doc::GaugeRole::Band))
    };
    for node in nodes.iter().filter(|node| !banded(node)) {
        let Some(color) = PaintSlot::Fill.color(node) else {
            continue;
        };
        let area = node.base.placement.w * node.base.placement.h;
        if page_area > 0.0 && area >= GROUND * page_area {
            fills.insert(node.base.id, ColorRole::Canvas);
            ground_color.get_or_insert(color);
        } else if page_area > 0.0 && area >= SURFACE * page_area && surface_color.is_none() {
            surface_color = Some(color);
        }
        match areas.iter_mut().find(|(c, _)| *c == color) {
            Some((_, total)) => *total += area,
            None => areas.push((color, area)),
        }
    }
    // The accents: the colours that are neither ground nor surface, the
    // one that covers most first; a tie keeps the order they appear in.
    let mut rest: Vec<(Color, f64)> = areas
        .iter()
        .copied()
        .filter(|(c, _)| Some(*c) != ground_color && Some(*c) != surface_color)
        .collect();
    rest.sort_by(|a, b| b.1.total_cmp(&a.1));
    let accents: Vec<Color> = rest.iter().map(|(c, _)| *c).take(2).collect();
    let role_of = |color: Color| -> Option<ColorRole> {
        if Some(color) == ground_color {
            Some(ColorRole::Canvas)
        } else if Some(color) == surface_color {
            Some(ColorRole::Surface)
        } else if accents.first() == Some(&color) {
            Some(ColorRole::Accent1)
        } else if accents.get(1) == Some(&color) {
            Some(ColorRole::Accent2)
        } else {
            None
        }
    };
    for node in &nodes {
        if let Some(color) = PaintSlot::Fill.color(node)
            && !banded(node)
            && !fills.contains_key(&node.base.id)
            && let Some(role) = role_of(color)
        {
            fills.insert(node.base.id, role);
        }
    }
    // What a text reads on: the topmost thing under it that holds it.
    let on = |at: usize| -> Option<ColorRole> {
        let text = nodes[at];
        for under in nodes[..at].iter().rev() {
            if held(text, under) < 0.6 {
                continue;
            }
            match &under.kind {
                NodeKind::Image(_) | NodeKind::Frame(_) | NodeKind::Model3d(_) => return None,
                NodeKind::Shape(shape) if shape.fill.is_some() || shape.gradient.is_some() => {
                    return fills.get(&under.base.id).copied();
                }
                _ => {}
            }
        }
        match page.background {
            None | Some(PageBackground::Solid(_)) => Some(ColorRole::Canvas),
            _ => None,
        }
    };
    let text_on = |ground: ColorRole| match ground {
        ColorRole::Surface => Some(ColorRole::TextOnSurface),
        ColorRole::Accent1 => Some(ColorRole::TextOnAccent1),
        ColorRole::Accent2 => Some(ColorRole::TextOnAccent2),
        ColorRole::Canvas => Some(ColorRole::TextPrimary),
        _ => None,
    };
    // The letters on the ground: the colour of most of them is the text,
    // the others the supporting text.
    let mut inks: Vec<(Color, f64)> = Vec::new();
    for (at, node) in nodes.iter().enumerate() {
        if let (NodeKind::Text(text), Some(color)) = (&node.kind, PaintSlot::Text.color(node))
            && on(at) == Some(ColorRole::Canvas)
            && !matches!(
                role_of(color),
                Some(ColorRole::Accent1 | ColorRole::Accent2)
            )
        {
            let weight = text.content.plain_text().chars().count() as f64;
            match inks.iter_mut().find(|(c, _)| *c == color) {
                Some((_, total)) => *total += weight,
                None => inks.push((color, weight)),
            }
        }
    }
    inks.sort_by(|a, b| b.1.total_cmp(&a.1));
    // The body: the size most letters are.
    let mut sizes: Vec<(f64, f64)> = Vec::new();
    for node in &nodes {
        if let NodeKind::Text(text) = &node.kind
            && let Some(style) = text.content.first_style()
        {
            let weight = text.content.plain_text().chars().count() as f64;
            match sizes.iter_mut().find(|(s, _)| *s == style.size) {
                Some((_, total)) => *total += weight,
                None => sizes.push((style.size, weight)),
            }
        }
    }
    // With as many letters at two sizes, the smaller one is the body.
    let body = sizes
        .iter()
        .copied()
        .fold(
            None,
            |best: Option<(f64, f64)>, (size, weight)| match best {
                Some((least, most)) if most > weight || (most == weight && least <= size) => best,
                _ => Some((size, weight)),
            },
        )
        .map(|(size, _)| size);
    let largest = sizes.iter().map(|(s, _)| *s).fold(0.0f64, f64::max);

    let mut border: Option<Color> = None;
    let mut line_role = |color: Color| -> Option<ColorRole> {
        match role_of(color).filter(|role| *role != ColorRole::Canvas) {
            Some(role) => Some(role),
            None if inks.first().map(|(c, _)| *c) == Some(color) => Some(ColorRole::Border),
            None => (*border.get_or_insert(color) == color).then_some(ColorRole::Border),
        }
    };
    let mut out = Vec::new();
    for (at, node) in nodes.iter().enumerate() {
        let mut links = ThemeLinks::default();
        let mut link = |slot: PaintSlot, role: ColorRole| {
            if let Some(at) = slot.color(node) {
                links.colors.push(ColorLink { slot, role, at });
            }
        };
        match &node.kind {
            NodeKind::Shape(_) => {
                let fill = fills.get(&node.base.id).copied();
                if let Some(role) = fill {
                    link(PaintSlot::Fill, role);
                }
                if let Some(color) = PaintSlot::Stroke.color(node)
                    && let Some(role) = line_role(color)
                {
                    link(PaintSlot::Stroke, role);
                }
                if let Some(role) = fill.and_then(text_on) {
                    link(PaintSlot::InnerText, role);
                }
            }
            NodeKind::Frame(_) => {
                if let Some(color) = PaintSlot::Stroke.color(node)
                    && let Some(role) = line_role(color)
                {
                    link(PaintSlot::Stroke, role);
                }
            }
            NodeKind::Line(line) => {
                if let Some(role) = line_role(line.color) {
                    link(PaintSlot::Line, role);
                }
            }
            NodeKind::Text(text) => {
                if let Some(color) = PaintSlot::Text.color(node) {
                    let role = match on(at) {
                        Some(ColorRole::Canvas) => match role_of(color) {
                            Some(role @ (ColorRole::Accent1 | ColorRole::Accent2)) => Some(role),
                            _ if inks.first().map(|(c, _)| *c) == Some(color) => {
                                Some(ColorRole::TextPrimary)
                            }
                            // Any other letters on the ground are text
                            // too: left as they are, a dark ground would
                            // hide them.
                            _ => Some(ColorRole::TextSecondary),
                        },
                        Some(ground) => text_on(ground),
                        None => None,
                    };
                    if let Some(role) = role {
                        link(PaintSlot::Text, role);
                    }
                }
                if let (Some(body), Some(style)) = (body, text.content.first_style()) {
                    let role = if style.size >= TITLE * body && style.size >= 0.8 * largest {
                        TextRole::Title
                    } else if style.size > SUBTITLE * body {
                        TextRole::Subtitle
                    } else {
                        TextRole::Body
                    };
                    if let Some(family) = text_family(node) {
                        links.font = Some(FontLink {
                            role,
                            at: family.to_owned(),
                        });
                    }
                }
            }
            _ => {}
        }
        if !links.is_empty() && links != node.base.theme {
            out.push((node.base.id, links));
        }
    }
    Suggestion {
        nodes: out,
        ground: ground.filter(|color| page.ground_link != Some(*color)),
    }
}

/// The roles `page` still lacks: of what [`suggest`] gives, only the
/// paints and families that follow no role yet. A link already made is
/// the person's and stays as it is.
pub(crate) fn pending(page: &Page, size: (f64, f64)) -> Suggestion {
    let suggested = suggest(page, size);
    let nodes = suggested
        .nodes
        .into_iter()
        .filter_map(|(id, links)| {
            let had = &page.node(id)?.base.theme;
            let mut all = had.clone();
            for link in links.colors {
                if !all.colors.iter().any(|l| l.slot == link.slot) {
                    all.colors.push(link);
                }
            }
            if all.font.is_none() {
                all.font = links.font;
            }
            (all != *had).then_some((id, all))
        })
        .collect();
    Suggestion {
        nodes,
        ground: suggested.ground.filter(|_| page.ground_link.is_none()),
    }
}

/// How a diagram goes on `page`: whether it follows the theme, and the
/// colour of the ground to link along with it. The ground follows too when
/// all that is on the page does; where it cannot, a diagram on a page with a
/// theme keeps its own colours, which read on that ground (S154-03).
pub(crate) fn with_diagram(page: &Page) -> (bool, Option<Color>) {
    if page.ground_link.is_some() {
        return (true, None);
    }
    let linked = |node: &std::sync::Arc<Node>| {
        matches!(node.kind, NodeKind::Group(_)) || !node.base.theme.is_empty()
    };
    match page.ground() {
        Some(color) if page.nodes.values().all(linked) => (true, Some(color)),
        _ => (page.theme.is_none(), None),
    }
}

/// How many paints and letters of `page` follow a role.
pub(crate) fn linked(page: &Page) -> usize {
    usize::from(page.ground_link.is_some())
        + page
            .nodes
            .values()
            .filter(|node| !node.base.theme.is_empty())
            .count()
}

/// The texts of `page`, as its theme shows it, whose letters do not read
/// on what their role says they sit on: normal text under 4.5 to 1,
/// large text (24 px and up) under 3 to 1. In the order of the page.
pub(crate) fn low_contrast(page: &Page) -> Vec<NodeId> {
    let Some(theme) = &page.theme else {
        return Vec::new();
    };
    let color = |role: ColorRole| theme.colors.get(&role).copied().map(code_of);
    in_order(page)
        .into_iter()
        .filter(|node| {
            let Some(link) = node
                .base
                .theme
                .colors
                .iter()
                .find(|link| matches!(link.slot, PaintSlot::Text | PaintSlot::InnerText))
            else {
                return false;
            };
            let under = match link.role {
                ColorRole::TextOnSurface => ColorRole::Surface,
                ColorRole::TextOnAccent1 => ColorRole::Accent1,
                ColorRole::TextOnAccent2 => ColorRole::Accent2,
                _ => ColorRole::Canvas,
            };
            let (Some(ink), Some(ground)) = (color(link.role), color(under)) else {
                return false;
            };
            let large = match &node.kind {
                NodeKind::Text(text) => text
                    .content
                    .first_style()
                    .is_some_and(|style| style.size >= 24.0),
                _ => false,
            };
            contrast(ink, ground) < if large { LARGE_TEXT } else { NORMAL_TEXT }
        })
        .map(|node| node.base.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_doc::{
        ElementBase, PageId, PageSize, Placement, ShapeGeometry, ShapeNode, ShapeText, SpanStyle,
        TextNode,
    };
    use gafira_geom::{Length, Unit};

    use super::*;

    /// Every table of the catalogue: the cards and their variants.
    fn tables() -> Vec<(&'static str, [u32; 5])> {
        PRESETS
            .iter()
            .map(|preset| (preset.id, preset.colors))
            .chain(VARIANTS.iter().map(|variant| (variant.id, variant.colors)))
            .collect()
    }

    // CA-15: 54 cards and 6 variants, with ids and names of their own,
    // font sets that exist and families Gafira carries.
    #[test]
    fn s136_01_the_catalogue_is_whole() {
        assert_eq!(PRESETS.len(), 54);
        assert_eq!(VARIANTS.len(), 6);
        let mut ids = std::collections::BTreeSet::new();
        let mut names = std::collections::BTreeSet::new();
        for preset in &PRESETS {
            assert!(ids.insert(preset.id), "{} twice", preset.id);
            assert!(names.insert(preset.name.0), "{} twice", preset.name.0);
            assert!(names.insert(preset.name.1), "{} twice", preset.name.1);
            assert!(preset.profile < PROFILES.len(), "{}", preset.id);
            assert_eq!(
                preset.steps.is_empty(),
                preset.source == Source::Gafira,
                "{}: a composition names its steps",
                preset.id
            );
        }
        let count = |source| PRESETS.iter().filter(|p| p.source == source).count();
        assert_eq!(count(Source::Gafira), 30);
        assert_eq!(count(Source::OpenColor), 12);
        assert_eq!(count(Source::Radix), 12);
        for variant in &VARIANTS {
            assert!(preset(variant.of).is_some(), "{} of no card", variant.id);
            assert_eq!(variants(variant.of).count(), 1);
        }
        let families: std::collections::BTreeSet<&str> = gafira_theme::library()
            .iter()
            .map(|face| face.family)
            .collect();
        for profile in &PROFILES {
            for family in [profile.title, profile.subtitle, profile.body] {
                assert!(families.contains(family), "{family} is not in the library");
            }
        }
    }

    // CA-15: on the ground, the surface and each accent of every table,
    // the text its role gives reads at 4.5 to 1 or more.
    #[test]
    fn s136_02_the_text_of_every_table_reads() {
        for (id, [ground, surface, text, first, second]) in tables() {
            assert!(
                contrast(text, ground) >= NORMAL_TEXT,
                "{id}: text on ground {:.2}",
                contrast(text, ground)
            );
            for under in [surface, first, second] {
                let ink = ink_on(under);
                assert!(
                    contrast(ink, under) >= NORMAL_TEXT,
                    "{id}: #{ink:06X} on #{under:06X} {:.2}",
                    contrast(ink, under)
                );
            }
        }
    }

    // §5.3: the contrast ratio of WCAG, at its ends and at its thresholds.
    #[test]
    fn s136_03_contrast_is_the_ratio_of_luminances() {
        assert!((contrast(0x00_0000, 0xFF_FFFF) - 21.0).abs() < 1e-9);
        assert!((contrast(0x12_3456, 0x12_3456) - 1.0).abs() < 1e-12);
        assert_eq!(
            contrast(0x11_1827, 0xDB_A253),
            contrast(0xDB_A253, 0x11_1827)
        );
        // #767676 on white is the well-known grey just over 4.5 to 1.
        assert!(contrast(0x76_7676, 0xFF_FFFF) >= NORMAL_TEXT);
        assert!(contrast(0x77_7777, 0xFF_FFFF) < NORMAL_TEXT);
        // The dark ink first, then white.
        assert_eq!(ink_on(0xDB_A253), 0x11_1827);
        assert_eq!(ink_on(0x25_2D39), 0xFF_FFFF);
        assert_eq!(code_of(hex(0xDB_A253)), 0xDB_A253);
    }

    // RF-03, §5.2: a card gives the same theme every time; «Solo colores»
    // keeps the families of the page and «Solo tipografía» its colours.
    #[test]
    fn s136_04_a_card_gives_its_theme_by_mode() {
        let gala = preset("gala-de-bronce").expect("the card");
        let whole = theme_of(gala, None, Mode::Full, None);
        assert_eq!(whole, theme_of(gala, None, Mode::Full, None));
        assert_eq!(whole.id, "gala-de-bronce");
        assert_eq!(whole.version, VERSION);
        assert_eq!(whole.colors[&ColorRole::Canvas], hex(0x14_1A26));
        assert_eq!(whole.colors[&ColorRole::Accent1], hex(0xDB_A253));
        // The spec's example: dark ink on the bronze button.
        assert_eq!(whole.colors[&ColorRole::TextOnAccent1], hex(0x11_1827));
        assert_eq!(whole.colors.len(), ColorRole::ALL.len());
        assert_eq!(whole.fonts[&TextRole::Title], "DM Serif Display");
        let paper = variants("gala-de-bronce").next();
        let warm = theme_of(gala, paper, Mode::Full, None);
        assert_eq!(warm.variant.as_deref(), Some("papel-calido"));
        assert_eq!(warm.colors[&ColorRole::Canvas], hex(0xF3_E9DA));
        // Over a page that had another theme.
        let salt = preset("brisa-de-sal").expect("the card");
        let before = theme_of(salt, None, Mode::Full, None);
        let colors = theme_of(gala, None, Mode::Colors, Some(&before));
        assert_eq!(colors.colors, whole.colors);
        assert_eq!(colors.fonts, before.fonts);
        let fonts = theme_of(gala, None, Mode::Fonts, Some(&before));
        assert_eq!(fonts.colors, before.colors);
        assert_eq!(fonts.fonts, whole.fonts);
        assert_eq!(fonts.id, before.id);
        // «Solo tipografía» on a page without theme brings no colour.
        assert!(theme_of(gala, None, Mode::Fonts, None).colors.is_empty());
    }

    fn style(letters: f64, color: u32) -> SpanStyle {
        SpanStyle {
            font: "Lato".to_owned(),
            size: letters,
            color: hex(color),
            bold: false,
            italic: false,
            gradient: None,
        }
    }

    fn shape(fill: u32) -> NodeKind {
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.fill = Some(hex(fill));
        NodeKind::Shape(shape)
    }

    fn text(words: &str, letters: f64, color: u32) -> NodeKind {
        NodeKind::Text(TextNode::plain(words, &style(letters, color)))
    }

    /// A 1000 × 1000 page: a white ground, a grey card with words on it,
    /// a red button with its label, a title in black, a line of body and
    /// a red word. The same white is ground and label.
    fn poster() -> Page {
        let size = PageSize {
            width: Length::new(1000.0, Unit::Px),
            height: Length::new(1000.0, Unit::Px),
        };
        let mut page = Page::new(PageId::new(1), String::new(), size);
        let mut button = ShapeNode::new(ShapeGeometry::Rect);
        button.fill = Some(hex(0xE6_3946));
        button.text = Some(ShapeText::plain("Comprar", &style(24.0, 0xFF_FFFF)));
        let nodes = vec![
            (Placement::new(0.0, 0.0, 1000.0, 1000.0), shape(0xFF_FFFF)),
            (Placement::new(100.0, 500.0, 800.0, 300.0), shape(0xEE_EEEE)),
            (
                Placement::new(140.0, 540.0, 600.0, 60.0),
                text("Una tarjeta con su texto", 24.0, 0x22_2222),
            ),
            (
                Placement::new(100.0, 850.0, 300.0, 80.0),
                NodeKind::Shape(button),
            ),
            (
                Placement::new(100.0, 80.0, 800.0, 120.0),
                text("Título", 96.0, 0x00_0000),
            ),
            (
                Placement::new(100.0, 240.0, 800.0, 60.0),
                text(
                    "El cuerpo del diseño, con más letras que nadie",
                    24.0,
                    0x00_0000,
                ),
            ),
            (
                Placement::new(100.0, 320.0, 800.0, 60.0),
                text("Oferta", 40.0, 0xE6_3946),
            ),
        ];
        for (at, (placement, kind)) in nodes.into_iter().enumerate() {
            let id = NodeId::new(at as u64 + 2);
            page.nodes.insert(
                id,
                Arc::new(Node::new(ElementBase::new(id, placement), kind)),
            );
            page.roots.push(id);
        }
        page
    }

    fn roles(suggestion: &Suggestion, id: u64) -> Vec<(PaintSlot, ColorRole)> {
        suggestion
            .nodes
            .iter()
            .find(|(node, _)| *node == NodeId::new(id))
            .map(|(_, links)| links.colors.iter().map(|l| (l.slot, l.role)).collect())
            .unwrap_or_default()
    }

    // CA-02, §4.1: a text on the ground always follows the theme, so a
    // dark ground never leaves dark letters behind: a title of the colour
    // of a band, or of a third colour, is still text.
    #[test]
    fn s136_14_every_text_on_the_ground_follows_the_theme() {
        let size = PageSize {
            width: Length::new(1000.0, Unit::Px),
            height: Length::new(1000.0, Unit::Px),
        };
        let mut page = Page::new(PageId::new(1), String::new(), size);
        page.background = Some(PageBackground::Solid(hex(0xFF_F7EE)));
        let nodes = vec![
            (Placement::new(0.0, 700.0, 1000.0, 300.0), shape(0x2A_1F3D)),
            (
                Placement::new(80.0, 760.0, 600.0, 40.0),
                text("Episodio 12, con todas sus letras", 24.0, 0xFF_FFFF),
            ),
            (
                Placement::new(80.0, 200.0, 500.0, 200.0),
                text("Ideas que suman", 96.0, 0x2A_1F3D),
            ),
            (
                Placement::new(80.0, 140.0, 300.0, 40.0),
                text("Podcast", 24.0, 0x6B_5B7A),
            ),
            (
                Placement::new(80.0, 440.0, 300.0, 40.0),
                text("Hoy", 24.0, 0x8A_4B2A),
            ),
        ];
        for (at, (placement, kind)) in nodes.into_iter().enumerate() {
            let id = NodeId::new(at as u64 + 2);
            page.nodes.insert(
                id,
                Arc::new(Node::new(ElementBase::new(id, placement), kind)),
            );
            page.roots.push(id);
        }
        let suggestion = suggest(&page, (1000.0, 1000.0));
        assert_eq!(
            roles(&suggestion, 4),
            vec![(PaintSlot::Text, ColorRole::TextPrimary)],
            "the title, of the colour of the band"
        );
        assert_eq!(
            roles(&suggestion, 5),
            vec![(PaintSlot::Text, ColorRole::TextSecondary)]
        );
        assert_eq!(
            roles(&suggestion, 6),
            vec![(PaintSlot::Text, ColorRole::TextSecondary)],
            "a third colour"
        );
    }

    // §4.1: a link already made is the person's, yet a paint that follows
    // no role still gets its own: a text with only its family linked
    // takes the role of its letters.
    #[test]
    fn s136_15_only_the_missing_roles_are_pending() {
        let mut page = poster();
        let all = suggest(&page, (1000.0, 1000.0));
        assert_eq!(pending(&page, (1000.0, 1000.0)), all);
        // The title keeps a family role of its own and no colour role.
        let title = NodeId::new(6);
        let mine = ThemeLinks {
            colors: Vec::new(),
            font: Some(FontLink {
                role: TextRole::Body,
                at: "Lato".to_owned(),
            }),
        };
        Arc::make_mut(page.nodes.get_mut(&title).expect("title"))
            .base
            .theme = mine.clone();
        let left = pending(&page, (1000.0, 1000.0));
        let links = &left
            .nodes
            .iter()
            .find(|(id, _)| *id == title)
            .expect("the title")
            .1;
        assert_eq!(links.font, mine.font, "the link made stays");
        assert_eq!(
            links.colors.iter().map(|l| l.role).collect::<Vec<_>>(),
            vec![ColorRole::TextPrimary]
        );
        // With everything linked nothing is pending.
        for (id, links) in &all.nodes {
            Arc::make_mut(page.nodes.get_mut(id).expect("node"))
                .base
                .theme = links.clone();
        }
        assert!(pending(&page, (1000.0, 1000.0)).nodes.is_empty());
    }

    // §12.6: a palette of a brand, in whatever order and number, gives a
    // light and a dark table whose text always reads.
    #[test]
    fn s136_16_a_brand_palette_gives_a_light_and_a_dark_table() {
        let brand = [0x1D_4ED8, 0xF9_7316, 0xF8_FAFC, 0x0F_172A];
        assert_eq!(
            brand_table(&brand, false),
            Some([0xF8_FAFC, 0xE2_E9F8, 0x0F_172A, 0x1D_4ED8, 0xF9_7316]),
            "light: its lightest is the ground, its darkest the text"
        );
        let dark = brand_table(&brand, true).expect("dark");
        assert_eq!((dark[0], dark[2]), (0x0F_172A, 0xF8_FAFC));
        assert_eq!((dark[3], dark[4]), (0x1D_4ED8, 0xF9_7316));
        // Without a light or a dark of its own, the ground is a neutral.
        let only = brand_table(&[0xE6_3946], false).expect("one colour");
        assert_eq!(
            (only[0], only[3], only[4]),
            (0xFF_FFFF, 0xE6_3946, 0xE6_3946)
        );
        assert_eq!(brand_table(&[0xE6_3946], true).expect("dark")[0], 0x11_1827);
        assert_eq!(brand_table(&[], false), None);
        // Whatever the palette, the text reads on the ground and the
        // accents tell from it.
        for palette in [
            vec![0x80_8080],
            vec![0xFF_FFFF, 0x00_0000],
            vec![0xFA_F3E0, 0xF5_E6CC, 0xEE_D9B7],
            vec![0x10_1010, 0x20_2020, 0x1A_1A2E],
            vec![0xFF_D166, 0x06_D6A0, 0x11_8AB2, 0xEF_476F, 0x07_3B4C],
        ] {
            for dark in [false, true] {
                let table = brand_table(&palette, dark).expect("a table");
                assert!(
                    contrast(table[2], table[0]) >= NORMAL_TEXT,
                    "{palette:06X?} {dark}: {table:06X?}"
                );
                assert_eq!(super::dark(&table), dark, "{palette:06X?}: {table:06X?}");
            }
        }
    }

    // §12.6: the theme of a brand takes the families of its text styles:
    // the first is the title, the last the body.
    #[test]
    fn s136_17_a_brand_gives_its_theme() {
        let mut kit = crate::brand::BrandKit::new("acme".to_owned(), "Acme".to_owned());
        kit.styles[0].font = "Anton".to_owned();
        kit.styles[1].font = "Lora".to_owned();
        kit.styles.last_mut().expect("body").font = "Inter".to_owned();
        kit.palettes.push(crate::brand::BrandPalette {
            name: "Principal".to_owned(),
            colors: [0x1D_4ED8, 0xF8_FAFC, 0x0F_172A]
                .map(crate::brand::BrandColor::rgb)
                .to_vec(),
        });
        assert_eq!(brand_theme(&kit, 1, false), None, "no such palette");
        let theme = brand_theme(&kit, 0, true).expect("a theme");
        assert_eq!(theme.id, "brand:acme");
        assert_eq!(theme.variant.as_deref(), Some("0:dark"));
        assert_eq!(theme.colors[&ColorRole::Canvas], hex(0x0F_172A));
        assert_eq!(theme.colors[&ColorRole::TextPrimary], hex(0xF8_FAFC));
        assert_eq!(theme.colors[&ColorRole::Accent1], hex(0x1D_4ED8));
        assert_eq!(theme.fonts[&TextRole::Title], "Anton");
        assert_eq!(theme.fonts[&TextRole::Subtitle], "Lora");
        assert_eq!(theme.fonts[&TextRole::Body], "Inter");
    }

    // CA-02, §4.1: the role of a paint is what it is for: the same white
    // is ground under the page and text on the button.
    #[test]
    fn s136_05_roles_are_suggested_by_what_a_paint_is_for() {
        let page = poster();
        let before = page.clone();
        let suggestion = suggest(&page, (1000.0, 1000.0));
        assert_eq!(page, before, "suggesting changes nothing");
        assert_eq!(
            suggestion,
            suggest(&page, (1000.0, 1000.0)),
            "the same again"
        );
        assert_eq!(
            roles(&suggestion, 2),
            vec![(PaintSlot::Fill, ColorRole::Canvas)]
        );
        assert_eq!(
            roles(&suggestion, 3),
            vec![(PaintSlot::Fill, ColorRole::Surface)]
        );
        assert_eq!(
            roles(&suggestion, 4),
            vec![(PaintSlot::Text, ColorRole::TextOnSurface)]
        );
        assert_eq!(
            roles(&suggestion, 5),
            vec![
                (PaintSlot::Fill, ColorRole::Accent1),
                (PaintSlot::InnerText, ColorRole::TextOnAccent1),
            ]
        );
        assert_eq!(
            roles(&suggestion, 6),
            vec![(PaintSlot::Text, ColorRole::TextPrimary)]
        );
        assert_eq!(
            roles(&suggestion, 8),
            vec![(PaintSlot::Text, ColorRole::Accent1)]
        );
        // The hierarchy: the largest is the title, the size of most
        // letters the body, the one between a subtitle.
        let font = |id: u64| {
            suggestion
                .nodes
                .iter()
                .find(|(node, _)| *node == NodeId::new(id))
                .and_then(|(_, links)| links.font.as_ref().map(|font| font.role))
        };
        assert_eq!(font(6), Some(TextRole::Title));
        assert_eq!(font(7), Some(TextRole::Body));
        assert_eq!(font(8), Some(TextRole::Subtitle));
        // Every link holds the colour the paint has now.
        for (id, links) in &suggestion.nodes {
            let node = page.node(*id).expect("the node");
            for link in &links.colors {
                assert_eq!(link.slot.color(node), Some(link.at));
            }
        }
        assert_eq!(linked(&page), 0);
    }

    // CA-01, CA-02: with its roles, a page under a theme shows the colour
    // of each role, and its elements hold what they held.
    #[test]
    fn s136_06_a_theme_shows_through_the_roles() {
        let mut page = poster();
        let suggestion = suggest(&page, (1000.0, 1000.0));
        for (id, links) in &suggestion.nodes {
            Arc::make_mut(page.nodes.get_mut(id).expect("node"))
                .base
                .theme = links.clone();
        }
        assert_eq!(
            suggest(&page, (1000.0, 1000.0)).nodes,
            Vec::new(),
            "nothing left"
        );
        let stored = page.clone();
        let gala = preset("gala-de-bronce").expect("the card");
        page.theme = Some(theme_of(gala, None, Mode::Full, None));
        // The elements are what they were: only the table is new.
        assert_eq!(page.nodes, stored.nodes);
        let shown = page.themed().expect("the theme shows");
        let fill = |id: u64| PaintSlot::Fill.color(shown.node(NodeId::new(id)).expect("node"));
        assert_eq!(fill(2), Some(hex(0x14_1A26)), "the ground");
        assert_eq!(fill(3), Some(hex(0x25_2D39)), "the surface");
        assert_eq!(fill(5), Some(hex(0xDB_A253)), "the button");
        let button = shown.node(NodeId::new(5)).expect("button");
        assert_eq!(
            PaintSlot::InnerText.color(button),
            Some(hex(0x11_1827)),
            "the label reads on the button, not as the ground"
        );
        let title = shown.node(NodeId::new(6)).expect("title");
        assert_eq!(PaintSlot::Text.color(title), Some(hex(0xF3_E9DA)));
        assert_eq!(text_family(title), Some("DM Serif Display"));
        assert!(
            low_contrast(&shown).is_empty(),
            "{:?}",
            low_contrast(&shown)
        );
        // A theme whose accent is as dark as its ground is told: the label
        // of the button, and the word in the accent colour.
        let mut weak = theme_of(gala, None, Mode::Full, None);
        weak.colors.insert(ColorRole::Accent1, hex(0x20_2633));
        page.theme = Some(weak);
        let shown = page.themed().expect("shown");
        assert_eq!(low_contrast(&shown), vec![NodeId::new(5), NodeId::new(8)]);
    }
}
