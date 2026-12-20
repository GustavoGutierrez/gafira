//! The photo mockups that come with Gafira (spec 151): the first
//! collection, built in; later ones come in `.gafpack` packages.

/// A built-in mockup: its descriptor, its preview and the files the
/// descriptor names, by the path it names them with.
pub(crate) struct Bundled {
    pub(crate) id: &'static str,
    pub(crate) name_es: &'static str,
    pub(crate) name_en: &'static str,
    /// Words that find it, Spanish and English.
    pub(crate) tags: &'static str,
    pub(crate) descriptor: &'static [u8],
    pub(crate) preview: &'static [u8],
    pub(crate) files: &'static [(&'static str, &'static [u8])],
}

/// The built-in mockups, in the order of the grid.
pub(crate) const BUNDLED: [Bundled; 28] = [
    Bundled {
        id: "m01",
        name_es: "Crema blanca 250 g",
        name_en: "White cream 250 g",
        tags: "cream jar white tarro",
        descriptor: include_bytes!("../../../assets/mockups/m01/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m01/preview.webp"),
        files: &[
            (
                "assets/m01/base.png",
                include_bytes!("../../../assets/mockups/m01/base.png"),
            ),
            (
                "assets/m01/mask.png",
                include_bytes!("../../../assets/mockups/m01/mask.png"),
            ),
            (
                "assets/m01/displacement.png",
                include_bytes!("../../../assets/mockups/m01/displacement.png"),
            ),
            (
                "assets/m01/shadows.png",
                include_bytes!("../../../assets/mockups/m01/shadows.png"),
            ),
            (
                "assets/m01/texture.png",
                include_bytes!("../../../assets/mockups/m01/texture.png"),
            ),
            (
                "assets/m01/highlights.png",
                include_bytes!("../../../assets/mockups/m01/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m02",
        name_es: "Crema blanca 500 g",
        name_en: "White cream 500 g",
        tags: "cream jar white tarro",
        descriptor: include_bytes!("../../../assets/mockups/m02/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m02/preview.webp"),
        files: &[
            (
                "assets/m02/base.png",
                include_bytes!("../../../assets/mockups/m02/base.png"),
            ),
            (
                "assets/m02/mask.png",
                include_bytes!("../../../assets/mockups/m02/mask.png"),
            ),
            (
                "assets/m02/displacement.png",
                include_bytes!("../../../assets/mockups/m02/displacement.png"),
            ),
            (
                "assets/m02/shadows.png",
                include_bytes!("../../../assets/mockups/m02/shadows.png"),
            ),
            (
                "assets/m02/texture.png",
                include_bytes!("../../../assets/mockups/m02/texture.png"),
            ),
            (
                "assets/m02/highlights.png",
                include_bytes!("../../../assets/mockups/m02/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m03",
        name_es: "Polvo tapa azul 250 g",
        name_en: "Powder blue lid 250 g",
        tags: "powder jar lid tarro",
        descriptor: include_bytes!("../../../assets/mockups/m03/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m03/preview.webp"),
        files: &[
            (
                "assets/m03/base.png",
                include_bytes!("../../../assets/mockups/m03/base.png"),
            ),
            (
                "assets/m03/mask.png",
                include_bytes!("../../../assets/mockups/m03/mask.png"),
            ),
            (
                "assets/m03/displacement.png",
                include_bytes!("../../../assets/mockups/m03/displacement.png"),
            ),
            (
                "assets/m03/shadows.png",
                include_bytes!("../../../assets/mockups/m03/shadows.png"),
            ),
            (
                "assets/m03/texture.png",
                include_bytes!("../../../assets/mockups/m03/texture.png"),
            ),
            (
                "assets/m03/highlights.png",
                include_bytes!("../../../assets/mockups/m03/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m04",
        name_es: "Polvo tapa azul 500 g",
        name_en: "Powder blue lid 500 g",
        tags: "powder jar lid tarro",
        descriptor: include_bytes!("../../../assets/mockups/m04/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m04/preview.webp"),
        files: &[
            (
                "assets/m04/base.png",
                include_bytes!("../../../assets/mockups/m04/base.png"),
            ),
            (
                "assets/m04/mask.png",
                include_bytes!("../../../assets/mockups/m04/mask.png"),
            ),
            (
                "assets/m04/displacement.png",
                include_bytes!("../../../assets/mockups/m04/displacement.png"),
            ),
            (
                "assets/m04/shadows.png",
                include_bytes!("../../../assets/mockups/m04/shadows.png"),
            ),
            (
                "assets/m04/texture.png",
                include_bytes!("../../../assets/mockups/m04/texture.png"),
            ),
            (
                "assets/m04/highlights.png",
                include_bytes!("../../../assets/mockups/m04/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m05",
        name_es: "Crema domo fondo azul",
        name_en: "Dome cream on blue",
        tags: "cream jar dome tarro",
        descriptor: include_bytes!("../../../assets/mockups/m05/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m05/preview.webp"),
        files: &[
            (
                "assets/m05/base.png",
                include_bytes!("../../../assets/mockups/m05/base.png"),
            ),
            (
                "assets/m05/mask.png",
                include_bytes!("../../../assets/mockups/m05/mask.png"),
            ),
            (
                "assets/m05/displacement.png",
                include_bytes!("../../../assets/mockups/m05/displacement.png"),
            ),
            (
                "assets/m05/shadows.png",
                include_bytes!("../../../assets/mockups/m05/shadows.png"),
            ),
            (
                "assets/m05/texture.png",
                include_bytes!("../../../assets/mockups/m05/texture.png"),
            ),
            (
                "assets/m05/highlights.png",
                include_bytes!("../../../assets/mockups/m05/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m06",
        name_es: "Crema vidrio menta y bambú",
        name_en: "Glass cream with mint and bamboo",
        tags: "cream glass jar bamboo vidrio",
        descriptor: include_bytes!("../../../assets/mockups/m06/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m06/preview.webp"),
        files: &[
            (
                "assets/m06/base.png",
                include_bytes!("../../../assets/mockups/m06/base.png"),
            ),
            (
                "assets/m06/mask.png",
                include_bytes!("../../../assets/mockups/m06/mask.png"),
            ),
            (
                "assets/m06/displacement.png",
                include_bytes!("../../../assets/mockups/m06/displacement.png"),
            ),
            (
                "assets/m06/shadows.png",
                include_bytes!("../../../assets/mockups/m06/shadows.png"),
            ),
            (
                "assets/m06/texture.png",
                include_bytes!("../../../assets/mockups/m06/texture.png"),
            ),
            (
                "assets/m06/highlights.png",
                include_bytes!("../../../assets/mockups/m06/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m07",
        name_es: "Crema borde dorado",
        name_en: "Cream with golden rim",
        tags: "cream jar gold tarro",
        descriptor: include_bytes!("../../../assets/mockups/m07/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m07/preview.webp"),
        files: &[
            (
                "assets/m07/base.png",
                include_bytes!("../../../assets/mockups/m07/base.png"),
            ),
            (
                "assets/m07/mask.png",
                include_bytes!("../../../assets/mockups/m07/mask.png"),
            ),
            (
                "assets/m07/displacement.png",
                include_bytes!("../../../assets/mockups/m07/displacement.png"),
            ),
            (
                "assets/m07/shadows.png",
                include_bytes!("../../../assets/mockups/m07/shadows.png"),
            ),
            (
                "assets/m07/texture.png",
                include_bytes!("../../../assets/mockups/m07/texture.png"),
            ),
            (
                "assets/m07/highlights.png",
                include_bytes!("../../../assets/mockups/m07/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m08",
        name_es: "Crema dosificador airless",
        name_en: "Airless cream dispenser",
        tags: "cream airless pump bottle botella dispenser",
        descriptor: include_bytes!("../../../assets/mockups/m08/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m08/preview.webp"),
        files: &[
            (
                "assets/m08/base.png",
                include_bytes!("../../../assets/mockups/m08/base.png"),
            ),
            (
                "assets/m08/mask.png",
                include_bytes!("../../../assets/mockups/m08/mask.png"),
            ),
            (
                "assets/m08/displacement.png",
                include_bytes!("../../../assets/mockups/m08/displacement.png"),
            ),
            (
                "assets/m08/shadows.png",
                include_bytes!("../../../assets/mockups/m08/shadows.png"),
            ),
            (
                "assets/m08/texture.png",
                include_bytes!("../../../assets/mockups/m08/texture.png"),
            ),
            (
                "assets/m08/highlights.png",
                include_bytes!("../../../assets/mockups/m08/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m09",
        name_es: "Tarro tapa naranja",
        name_en: "Jar with orange lid",
        tags: "jar lid tarro",
        descriptor: include_bytes!("../../../assets/mockups/m09/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m09/preview.webp"),
        files: &[
            (
                "assets/m09/base.png",
                include_bytes!("../../../assets/mockups/m09/base.png"),
            ),
            (
                "assets/m09/mask.png",
                include_bytes!("../../../assets/mockups/m09/mask.png"),
            ),
            (
                "assets/m09/displacement.png",
                include_bytes!("../../../assets/mockups/m09/displacement.png"),
            ),
            (
                "assets/m09/shadows.png",
                include_bytes!("../../../assets/mockups/m09/shadows.png"),
            ),
            (
                "assets/m09/texture.png",
                include_bytes!("../../../assets/mockups/m09/texture.png"),
            ),
            (
                "assets/m09/highlights.png",
                include_bytes!("../../../assets/mockups/m09/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m10",
        name_es: "Frasco tapa azul",
        name_en: "Bottle with blue lid",
        tags: "bottle jar frasco botella",
        descriptor: include_bytes!("../../../assets/mockups/m10/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m10/preview.webp"),
        files: &[
            (
                "assets/m10/base.png",
                include_bytes!("../../../assets/mockups/m10/base.png"),
            ),
            (
                "assets/m10/mask.png",
                include_bytes!("../../../assets/mockups/m10/mask.png"),
            ),
            (
                "assets/m10/displacement.png",
                include_bytes!("../../../assets/mockups/m10/displacement.png"),
            ),
            (
                "assets/m10/shadows.png",
                include_bytes!("../../../assets/mockups/m10/shadows.png"),
            ),
            (
                "assets/m10/texture.png",
                include_bytes!("../../../assets/mockups/m10/texture.png"),
            ),
            (
                "assets/m10/highlights.png",
                include_bytes!("../../../assets/mockups/m10/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m11",
        name_es: "Crema abierta tapa amarilla",
        name_en: "Open cream with yellow lid",
        tags: "cream jar open tarro",
        descriptor: include_bytes!("../../../assets/mockups/m11/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m11/preview.webp"),
        files: &[
            (
                "assets/m11/base.png",
                include_bytes!("../../../assets/mockups/m11/base.png"),
            ),
            (
                "assets/m11/mask.png",
                include_bytes!("../../../assets/mockups/m11/mask.png"),
            ),
            (
                "assets/m11/displacement.png",
                include_bytes!("../../../assets/mockups/m11/displacement.png"),
            ),
            (
                "assets/m11/shadows.png",
                include_bytes!("../../../assets/mockups/m11/shadows.png"),
            ),
            (
                "assets/m11/texture.png",
                include_bytes!("../../../assets/mockups/m11/texture.png"),
            ),
            (
                "assets/m11/highlights.png",
                include_bytes!("../../../assets/mockups/m11/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m12",
        name_es: "Tarro de suplementos",
        name_en: "Supplement jar",
        tags: "supplement jar vitamins tarro",
        descriptor: include_bytes!("../../../assets/mockups/m12/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m12/preview.webp"),
        files: &[
            (
                "assets/m12/base.png",
                include_bytes!("../../../assets/mockups/m12/base.png"),
            ),
            (
                "assets/m12/mask.png",
                include_bytes!("../../../assets/mockups/m12/mask.png"),
            ),
            (
                "assets/m12/displacement.png",
                include_bytes!("../../../assets/mockups/m12/displacement.png"),
            ),
            (
                "assets/m12/shadows.png",
                include_bytes!("../../../assets/mockups/m12/shadows.png"),
            ),
            (
                "assets/m12/texture.png",
                include_bytes!("../../../assets/mockups/m12/texture.png"),
            ),
            (
                "assets/m12/highlights.png",
                include_bytes!("../../../assets/mockups/m12/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m13",
        name_es: "Atomizador",
        name_en: "Spray bottle",
        tags: "spray bottle mist botella",
        descriptor: include_bytes!("../../../assets/mockups/m13/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m13/preview.webp"),
        files: &[
            (
                "assets/m13/base.png",
                include_bytes!("../../../assets/mockups/m13/base.png"),
            ),
            (
                "assets/m13/mask.png",
                include_bytes!("../../../assets/mockups/m13/mask.png"),
            ),
            (
                "assets/m13/displacement.png",
                include_bytes!("../../../assets/mockups/m13/displacement.png"),
            ),
            (
                "assets/m13/shadows.png",
                include_bytes!("../../../assets/mockups/m13/shadows.png"),
            ),
            (
                "assets/m13/texture.png",
                include_bytes!("../../../assets/mockups/m13/texture.png"),
            ),
            (
                "assets/m13/highlights.png",
                include_bytes!("../../../assets/mockups/m13/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m14",
        name_es: "Balde alto con asa",
        name_en: "Tall bucket with handle",
        tags: "bucket pail cubeta",
        descriptor: include_bytes!("../../../assets/mockups/m14/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m14/preview.webp"),
        files: &[
            (
                "assets/m14/base.png",
                include_bytes!("../../../assets/mockups/m14/base.png"),
            ),
            (
                "assets/m14/mask.png",
                include_bytes!("../../../assets/mockups/m14/mask.png"),
            ),
            (
                "assets/m14/displacement.png",
                include_bytes!("../../../assets/mockups/m14/displacement.png"),
            ),
            (
                "assets/m14/shadows.png",
                include_bytes!("../../../assets/mockups/m14/shadows.png"),
            ),
            (
                "assets/m14/texture.png",
                include_bytes!("../../../assets/mockups/m14/texture.png"),
            ),
            (
                "assets/m14/highlights.png",
                include_bytes!("../../../assets/mockups/m14/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m15",
        name_es: "Aerosol",
        name_en: "Aerosol can",
        tags: "aerosol spray can lata",
        descriptor: include_bytes!("../../../assets/mockups/m15/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m15/preview.webp"),
        files: &[
            (
                "assets/m15/base.png",
                include_bytes!("../../../assets/mockups/m15/base.png"),
            ),
            (
                "assets/m15/mask.png",
                include_bytes!("../../../assets/mockups/m15/mask.png"),
            ),
            (
                "assets/m15/displacement.png",
                include_bytes!("../../../assets/mockups/m15/displacement.png"),
            ),
            (
                "assets/m15/shadows.png",
                include_bytes!("../../../assets/mockups/m15/shadows.png"),
            ),
            (
                "assets/m15/texture.png",
                include_bytes!("../../../assets/mockups/m15/texture.png"),
            ),
            (
                "assets/m15/highlights.png",
                include_bytes!("../../../assets/mockups/m15/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m16",
        name_es: "Balde bajo con asa",
        name_en: "Low bucket with handle",
        tags: "bucket pail cubeta",
        descriptor: include_bytes!("../../../assets/mockups/m16/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m16/preview.webp"),
        files: &[
            (
                "assets/m16/base.png",
                include_bytes!("../../../assets/mockups/m16/base.png"),
            ),
            (
                "assets/m16/mask.png",
                include_bytes!("../../../assets/mockups/m16/mask.png"),
            ),
            (
                "assets/m16/displacement.png",
                include_bytes!("../../../assets/mockups/m16/displacement.png"),
            ),
            (
                "assets/m16/shadows.png",
                include_bytes!("../../../assets/mockups/m16/shadows.png"),
            ),
            (
                "assets/m16/texture.png",
                include_bytes!("../../../assets/mockups/m16/texture.png"),
            ),
            (
                "assets/m16/highlights.png",
                include_bytes!("../../../assets/mockups/m16/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m17",
        name_es: "Tubo cosmético",
        name_en: "Cosmetic tube",
        tags: "tube cosmetic cream",
        descriptor: include_bytes!("../../../assets/mockups/m17/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m17/preview.webp"),
        files: &[
            (
                "assets/m17/base.png",
                include_bytes!("../../../assets/mockups/m17/base.png"),
            ),
            (
                "assets/m17/mask.png",
                include_bytes!("../../../assets/mockups/m17/mask.png"),
            ),
            (
                "assets/m17/displacement.png",
                include_bytes!("../../../assets/mockups/m17/displacement.png"),
            ),
            (
                "assets/m17/shadows.png",
                include_bytes!("../../../assets/mockups/m17/shadows.png"),
            ),
            (
                "assets/m17/texture.png",
                include_bytes!("../../../assets/mockups/m17/texture.png"),
            ),
            (
                "assets/m17/highlights.png",
                include_bytes!("../../../assets/mockups/m17/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m18",
        name_es: "Bolsa de aluminio",
        name_en: "Foil pouch",
        tags: "pouch bag foil doypack bolsa",
        descriptor: include_bytes!("../../../assets/mockups/m18/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m18/preview.webp"),
        files: &[
            (
                "assets/m18/base.png",
                include_bytes!("../../../assets/mockups/m18/base.png"),
            ),
            (
                "assets/m18/mask.png",
                include_bytes!("../../../assets/mockups/m18/mask.png"),
            ),
            (
                "assets/m18/displacement.png",
                include_bytes!("../../../assets/mockups/m18/displacement.png"),
            ),
            (
                "assets/m18/shadows.png",
                include_bytes!("../../../assets/mockups/m18/shadows.png"),
            ),
            (
                "assets/m18/texture.png",
                include_bytes!("../../../assets/mockups/m18/texture.png"),
            ),
            (
                "assets/m18/highlights.png",
                include_bytes!("../../../assets/mockups/m18/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m19",
        name_es: "Lata metálica",
        name_en: "Metal tin",
        tags: "tin can lata metal",
        descriptor: include_bytes!("../../../assets/mockups/m19/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m19/preview.webp"),
        files: &[
            (
                "assets/m19/base.png",
                include_bytes!("../../../assets/mockups/m19/base.png"),
            ),
            (
                "assets/m19/mask.png",
                include_bytes!("../../../assets/mockups/m19/mask.png"),
            ),
            (
                "assets/m19/displacement.png",
                include_bytes!("../../../assets/mockups/m19/displacement.png"),
            ),
            (
                "assets/m19/shadows.png",
                include_bytes!("../../../assets/mockups/m19/shadows.png"),
            ),
            (
                "assets/m19/texture.png",
                include_bytes!("../../../assets/mockups/m19/texture.png"),
            ),
            (
                "assets/m19/highlights.png",
                include_bytes!("../../../assets/mockups/m19/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m20",
        name_es: "Tubo de pintura",
        name_en: "Paint tube",
        tags: "tube paint pintura",
        descriptor: include_bytes!("../../../assets/mockups/m20/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m20/preview.webp"),
        files: &[
            (
                "assets/m20/base.png",
                include_bytes!("../../../assets/mockups/m20/base.png"),
            ),
            (
                "assets/m20/mask.png",
                include_bytes!("../../../assets/mockups/m20/mask.png"),
            ),
            (
                "assets/m20/displacement.png",
                include_bytes!("../../../assets/mockups/m20/displacement.png"),
            ),
            (
                "assets/m20/shadows.png",
                include_bytes!("../../../assets/mockups/m20/shadows.png"),
            ),
            (
                "assets/m20/texture.png",
                include_bytes!("../../../assets/mockups/m20/texture.png"),
            ),
            (
                "assets/m20/highlights.png",
                include_bytes!("../../../assets/mockups/m20/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m21",
        name_es: "Dispensador ámbar",
        name_en: "Amber dispenser",
        tags: "dispenser pump bottle amber botella vidrio",
        descriptor: include_bytes!("../../../assets/mockups/m21/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m21/preview.webp"),
        files: &[
            (
                "assets/m21/base.png",
                include_bytes!("../../../assets/mockups/m21/base.png"),
            ),
            (
                "assets/m21/mask.png",
                include_bytes!("../../../assets/mockups/m21/mask.png"),
            ),
            (
                "assets/m21/displacement.png",
                include_bytes!("../../../assets/mockups/m21/displacement.png"),
            ),
            (
                "assets/m21/shadows.png",
                include_bytes!("../../../assets/mockups/m21/shadows.png"),
            ),
            (
                "assets/m21/texture.png",
                include_bytes!("../../../assets/mockups/m21/texture.png"),
            ),
            (
                "assets/m21/highlights.png",
                include_bytes!("../../../assets/mockups/m21/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m22",
        name_es: "Mug cerámico",
        name_en: "Ceramic mug",
        tags: "mug cup taza ceramic",
        descriptor: include_bytes!("../../../assets/mockups/m22/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m22/preview.webp"),
        files: &[
            (
                "assets/m22/base.png",
                include_bytes!("../../../assets/mockups/m22/base.png"),
            ),
            (
                "assets/m22/mask.png",
                include_bytes!("../../../assets/mockups/m22/mask.png"),
            ),
            (
                "assets/m22/displacement.png",
                include_bytes!("../../../assets/mockups/m22/displacement.png"),
            ),
            (
                "assets/m22/shadows.png",
                include_bytes!("../../../assets/mockups/m22/shadows.png"),
            ),
            (
                "assets/m22/texture.png",
                include_bytes!("../../../assets/mockups/m22/texture.png"),
            ),
            (
                "assets/m22/highlights.png",
                include_bytes!("../../../assets/mockups/m22/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m23",
        name_es: "Bolsa resellable",
        name_en: "Resealable pouch",
        tags: "pouch bag doypack zipper bolsa",
        descriptor: include_bytes!("../../../assets/mockups/m23/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m23/preview.webp"),
        files: &[
            (
                "assets/m23/base.png",
                include_bytes!("../../../assets/mockups/m23/base.png"),
            ),
            (
                "assets/m23/mask.png",
                include_bytes!("../../../assets/mockups/m23/mask.png"),
            ),
            (
                "assets/m23/displacement.png",
                include_bytes!("../../../assets/mockups/m23/displacement.png"),
            ),
            (
                "assets/m23/shadows.png",
                include_bytes!("../../../assets/mockups/m23/shadows.png"),
            ),
            (
                "assets/m23/texture.png",
                include_bytes!("../../../assets/mockups/m23/texture.png"),
            ),
            (
                "assets/m23/highlights.png",
                include_bytes!("../../../assets/mockups/m23/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m24",
        name_es: "Mujer camiseta blanca",
        name_en: "Woman in a white T-shirt",
        tags: "tshirt t-shirt shirt camiseta remera playera woman",
        descriptor: include_bytes!("../../../assets/mockups/m24/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m24/preview.webp"),
        files: &[
            (
                "assets/m24/base.png",
                include_bytes!("../../../assets/mockups/m24/base.png"),
            ),
            (
                "assets/m24/mask.png",
                include_bytes!("../../../assets/mockups/m24/mask.png"),
            ),
            (
                "assets/m24/displacement.png",
                include_bytes!("../../../assets/mockups/m24/displacement.png"),
            ),
            (
                "assets/m24/shadows.png",
                include_bytes!("../../../assets/mockups/m24/shadows.png"),
            ),
            (
                "assets/m24/texture.png",
                include_bytes!("../../../assets/mockups/m24/texture.png"),
            ),
            (
                "assets/m24/highlights.png",
                include_bytes!("../../../assets/mockups/m24/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m25",
        name_es: "Mujer camiseta amarilla",
        name_en: "Woman in a yellow T-shirt",
        tags: "tshirt t-shirt shirt camiseta remera playera woman",
        descriptor: include_bytes!("../../../assets/mockups/m25/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m25/preview.webp"),
        files: &[
            (
                "assets/m25/base.png",
                include_bytes!("../../../assets/mockups/m25/base.png"),
            ),
            (
                "assets/m25/mask.png",
                include_bytes!("../../../assets/mockups/m25/mask.png"),
            ),
            (
                "assets/m25/displacement.png",
                include_bytes!("../../../assets/mockups/m25/displacement.png"),
            ),
            (
                "assets/m25/shadows.png",
                include_bytes!("../../../assets/mockups/m25/shadows.png"),
            ),
            (
                "assets/m25/texture.png",
                include_bytes!("../../../assets/mockups/m25/texture.png"),
            ),
            (
                "assets/m25/highlights.png",
                include_bytes!("../../../assets/mockups/m25/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m26",
        name_es: "Mujer camiseta rosa",
        name_en: "Woman in a pink T-shirt",
        tags: "tshirt t-shirt shirt camiseta remera playera woman",
        descriptor: include_bytes!("../../../assets/mockups/m26/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m26/preview.webp"),
        files: &[
            (
                "assets/m26/base.png",
                include_bytes!("../../../assets/mockups/m26/base.png"),
            ),
            (
                "assets/m26/mask.png",
                include_bytes!("../../../assets/mockups/m26/mask.png"),
            ),
            (
                "assets/m26/displacement.png",
                include_bytes!("../../../assets/mockups/m26/displacement.png"),
            ),
            (
                "assets/m26/shadows.png",
                include_bytes!("../../../assets/mockups/m26/shadows.png"),
            ),
            (
                "assets/m26/texture.png",
                include_bytes!("../../../assets/mockups/m26/texture.png"),
            ),
            (
                "assets/m26/highlights.png",
                include_bytes!("../../../assets/mockups/m26/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m27",
        name_es: "Mujer camiseta cuello V",
        name_en: "Woman in a V-neck T-shirt",
        tags: "tshirt t-shirt shirt camiseta remera playera woman v-neck",
        descriptor: include_bytes!("../../../assets/mockups/m27/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m27/preview.webp"),
        files: &[
            (
                "assets/m27/base.png",
                include_bytes!("../../../assets/mockups/m27/base.png"),
            ),
            (
                "assets/m27/mask.png",
                include_bytes!("../../../assets/mockups/m27/mask.png"),
            ),
            (
                "assets/m27/displacement.png",
                include_bytes!("../../../assets/mockups/m27/displacement.png"),
            ),
            (
                "assets/m27/shadows.png",
                include_bytes!("../../../assets/mockups/m27/shadows.png"),
            ),
            (
                "assets/m27/texture.png",
                include_bytes!("../../../assets/mockups/m27/texture.png"),
            ),
            (
                "assets/m27/highlights.png",
                include_bytes!("../../../assets/mockups/m27/highlights.png"),
            ),
        ],
    },
    Bundled {
        id: "m28",
        name_es: "Hombre camiseta blanca",
        name_en: "Man in a white T-shirt",
        tags: "tshirt t-shirt shirt camiseta remera playera man",
        descriptor: include_bytes!("../../../assets/mockups/m28/mockup.json"),
        preview: include_bytes!("../../../assets/mockups/m28/preview.webp"),
        files: &[
            (
                "assets/m28/base.png",
                include_bytes!("../../../assets/mockups/m28/base.png"),
            ),
            (
                "assets/m28/mask.png",
                include_bytes!("../../../assets/mockups/m28/mask.png"),
            ),
            (
                "assets/m28/displacement.png",
                include_bytes!("../../../assets/mockups/m28/displacement.png"),
            ),
            (
                "assets/m28/shadows.png",
                include_bytes!("../../../assets/mockups/m28/shadows.png"),
            ),
            (
                "assets/m28/texture.png",
                include_bytes!("../../../assets/mockups/m28/texture.png"),
            ),
            (
                "assets/m28/highlights.png",
                include_bytes!("../../../assets/mockups/m28/highlights.png"),
            ),
        ],
    },
];
