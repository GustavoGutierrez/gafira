//! The languages Gafira checks (spec 167): the two that come with it and the
//! ones downloaded when the person asks.
//!
//! The dictionaries are the ones of <https://github.com/wooorm/dictionaries>,
//! the origin of the two inside, at fixed versions: each file is compared
//! with its size and SHA-256 before it is used. They are not part of Gafira:
//! each has its own licence, shown beside its name.

/// A file of a dictionary: where it is and what it must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File {
    pub url: &'static str,
    pub size: u64,
    /// In hexadecimal.
    pub sha256: &'static str,
}

/// A language the spelling is checked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its tag (`"es-CO"`), as a document writes it.
    pub tag: &'static str,
    /// Its name in Spanish and in English.
    pub es: &'static str,
    pub en: &'static str,
    /// The licence of the dictionary.
    pub license: &'static str,
    /// The rules and the words to download; `None` when Gafira has them.
    pub files: Option<[File; 2]>,
}

impl Entry {
    /// The bytes to download.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.files.iter().flatten().map(|file| file.size).sum()
    }
}

/// The language of `tag`, if there is a dictionary for it; the name of a
/// language alone is its first variety (`"en"`, `"pt"`).
#[must_use]
pub fn find(tag: &str) -> Option<&'static Entry> {
    let same = |entry: &&Entry| entry.tag.eq_ignore_ascii_case(tag);
    LANGUAGES
        .iter()
        .find(same)
        .or_else(|| match tag.to_ascii_lowercase().as_str() {
            "es-es" => find("es"),
            "en" => find("en-US"),
            "pt" => find("pt-BR"),
            "no" => find("nb"),
            _ => None,
        })
}

/// The language of `tag` without its variety: `"es"` for `"es-CO"`.
#[must_use]
pub fn base(tag: &str) -> &str {
    tag.split('-').next().unwrap_or(tag)
}

/// Every language, the varieties of one together.
pub const LANGUAGES: &[Entry] = &[
    Entry {
        tag: "es",
        es: "Español",
        en: "Spanish",
        license: "GPL-3.0-or-later",
        files: None,
    },
    Entry {
        tag: "es-AR",
        es: "Español (Argentina)",
        en: "Spanish (Argentina)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ar@2.0.0/index.aff",
                size: 169460,
                sha256: "9d210c1a32da44bf8a0baa992c2bf3e9ae4730beb392c5e7e948948b48ff5474",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ar@2.0.0/index.dic",
                size: 698035,
                sha256: "f4c9cd45bd56ad670200798f271a33360692ab29bdbc15661ac98fedc03ef714",
            },
        ]),
    },
    Entry {
        tag: "es-BO",
        es: "Español (Bolivia)",
        en: "Spanish (Bolivia)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-bo@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-bo@2.0.0/index.dic",
                size: 693089,
                sha256: "8096a7bdd06aec4fdfab48586d0703da445eda8aaf9398bd210a96b3759f6d4e",
            },
        ]),
    },
    Entry {
        tag: "es-CL",
        es: "Español (Chile)",
        en: "Spanish (Chile)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cl@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cl@2.0.0/index.dic",
                size: 695714,
                sha256: "e52d2a4c4cefdd1a5fab9e66f13a13e2af7f41078781cf0b59bc2f285e90063a",
            },
        ]),
    },
    Entry {
        tag: "es-CO",
        es: "Español (Colombia)",
        en: "Spanish (Colombia)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-co@2.0.0/index.aff",
                size: 158014,
                sha256: "4dc9ddafc140e0fc27a40fe808ff3d77138e12bf3db5748832f03d780aadecfa",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-co@2.0.0/index.dic",
                size: 742304,
                sha256: "3fbc134bbdd2c6724e6f8cc5375bdaef05b33e59aefb007a2ed1864b5a4f6d8e",
            },
        ]),
    },
    Entry {
        tag: "es-CR",
        es: "Español (Costa Rica)",
        en: "Spanish (Costa Rica)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cr@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cr@2.0.0/index.dic",
                size: 691139,
                sha256: "9e5f628c5e43cc185530f788e6ae25407ab1eae9b8dfae291f61b31517d25b57",
            },
        ]),
    },
    Entry {
        tag: "es-CU",
        es: "Español (Cuba)",
        en: "Spanish (Cuba)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cu@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-cu@2.0.0/index.dic",
                size: 693050,
                sha256: "277f32d936d004ab345d6c0c35bc21455fb0451fe395ebe9a7e085588a1f34be",
            },
        ]),
    },
    Entry {
        tag: "es-EC",
        es: "Español (Ecuador)",
        en: "Spanish (Ecuador)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ec@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ec@2.0.0/index.dic",
                size: 691730,
                sha256: "05f56b308775ed9320f50e7107148385a7ded87dcb18d96c9dacba11817c6337",
            },
        ]),
    },
    Entry {
        tag: "es-SV",
        es: "Español (El Salvador)",
        en: "Spanish (El Salvador)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-sv@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-sv@2.0.0/index.dic",
                size: 691130,
                sha256: "7642f7cb031166ae3960e2354f98c80ab7511c57690d0c9a43ca70a4ac28672d",
            },
        ]),
    },
    Entry {
        tag: "es-US",
        es: "Español (Estados Unidos)",
        en: "Spanish (United States)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-us@2.0.0/index.aff",
                size: 169457,
                sha256: "459fcfa76382eb2333a3c2833053b3c37bb92345add3f8ad61e94e4413402c40",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-us@2.0.0/index.dic",
                size: 686440,
                sha256: "37e8e1cb67121f37a622fc559ffb80bab26144883bf723bbfe184e8645215dc0",
            },
        ]),
    },
    Entry {
        tag: "es-GT",
        es: "Español (Guatemala)",
        en: "Spanish (Guatemala)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-gt@2.0.0/index.aff",
                size: 160328,
                sha256: "c8bdd478feef7731fa0e6c8f029ec6a62e7b32488c0d976e3b0edbcbbf4dd4e2",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-gt@2.0.0/index.dic",
                size: 690768,
                sha256: "674714464aae795aaaf442a0b08cfef2a178e08c6e6313160bc32df96bf4de6a",
            },
        ]),
    },
    Entry {
        tag: "es-HN",
        es: "Español (Honduras)",
        en: "Spanish (Honduras)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-hn@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-hn@2.0.0/index.dic",
                size: 692774,
                sha256: "9364e9c6d3d76793f502669e250338b257054ee0b37cb392aca0abe66381444b",
            },
        ]),
    },
    Entry {
        tag: "es-MX",
        es: "Español (México)",
        en: "Spanish (Mexico)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-mx@2.0.0/index.aff",
                size: 158014,
                sha256: "4dc9ddafc140e0fc27a40fe808ff3d77138e12bf3db5748832f03d780aadecfa",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-mx@2.0.0/index.dic",
                size: 714044,
                sha256: "bfb17f2e285505fbe7a2d8c1785906e7ed2cd7f6fd6182afb9d8ac0e7e16d202",
            },
        ]),
    },
    Entry {
        tag: "es-NI",
        es: "Español (Nicaragua)",
        en: "Spanish (Nicaragua)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ni@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ni@2.0.0/index.dic",
                size: 691690,
                sha256: "7ab17d5634d2e1bf4f9e7b4d124eb0c69079d61bf9590818a8dac2e8b7192337",
            },
        ]),
    },
    Entry {
        tag: "es-PA",
        es: "Español (Panamá)",
        en: "Spanish (Panama)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pa@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pa@2.0.0/index.dic",
                size: 690426,
                sha256: "6ff67ff57bfed406a740815a7f1f58deeea0a88262b60e555b7442830b4334e7",
            },
        ]),
    },
    Entry {
        tag: "es-PY",
        es: "Español (Paraguay)",
        en: "Spanish (Paraguay)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-py@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-py@2.0.0/index.dic",
                size: 690557,
                sha256: "3bcce5995c0f3382ded300ceb9a0fd48b47e04fb1bc516d8a0f42dc3934457eb",
            },
        ]),
    },
    Entry {
        tag: "es-PE",
        es: "Español (Perú)",
        en: "Spanish (Peru)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pe@2.0.0/index.aff",
                size: 158014,
                sha256: "4dc9ddafc140e0fc27a40fe808ff3d77138e12bf3db5748832f03d780aadecfa",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pe@2.0.0/index.dic",
                size: 705766,
                sha256: "ef7bcc2f62bfa4de1a6266ba4dd8a0d2f65b22e005a3946d9572fb7fcbbbc6f9",
            },
        ]),
    },
    Entry {
        tag: "es-PR",
        es: "Español (Puerto Rico)",
        en: "Spanish (Puerto Rico)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pr@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-pr@2.0.0/index.dic",
                size: 689965,
                sha256: "7da63fd40658d0487862db0da3b42bf3046322eb68390ff123595d14732bfde4",
            },
        ]),
    },
    Entry {
        tag: "es-DO",
        es: "Español (República Dominicana)",
        en: "Spanish (Dominican Republic)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-do@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-do@2.0.0/index.dic",
                size: 689843,
                sha256: "4ff3ecbe2087bc139e4b1e9580a0d1e28a5a875c85895ac48ac998612446e5ba",
            },
        ]),
    },
    Entry {
        tag: "es-UY",
        es: "Español (Uruguay)",
        en: "Spanish (Uruguay)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-uy@2.0.0/index.aff",
                size: 160328,
                sha256: "7b52471a40dde29f06dc5ca5071fd4124225ad1dedaaaa932009eb4acc4e1bb7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-uy@2.0.0/index.dic",
                size: 692682,
                sha256: "8ed4cc0c6a95dca239312a99b21d860c0c6cc93e5ad70f44cf34ec6cf8970a8a",
            },
        ]),
    },
    Entry {
        tag: "es-VE",
        es: "Español (Venezuela)",
        en: "Spanish (Venezuela)",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ve@2.0.0/index.aff",
                size: 158014,
                sha256: "4dc9ddafc140e0fc27a40fe808ff3d77138e12bf3db5748832f03d780aadecfa",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-es-ve@2.0.0/index.dic",
                size: 694769,
                sha256: "1a855f3a06e48a341f4d509729cfd65a309bf544d90faef67499071226f482de",
            },
        ]),
    },
    Entry {
        tag: "en-US",
        es: "Inglés (Estados Unidos)",
        en: "English (United States)",
        license: "MIT AND BSD",
        files: None,
    },
    Entry {
        tag: "en-AU",
        es: "Inglés (Australia)",
        en: "English (Australia)",
        license: "MIT AND BSD",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-au@3.0.0/index.aff",
                size: 3086,
                sha256: "8ae1f19d4840d957728ad90555d5a8dff6cc5c046279c95ff0c00fc0a0136c7b",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-au@3.0.0/index.dic",
                size: 554336,
                sha256: "aa07c46571f306b79fc1bc534357ed357af15687381b26f891ba66e8a2caed89",
            },
        ]),
    },
    Entry {
        tag: "en-CA",
        es: "Inglés (Canadá)",
        en: "English (Canada)",
        license: "MIT AND BSD",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-ca@3.0.0/index.aff",
                size: 3086,
                sha256: "8ae1f19d4840d957728ad90555d5a8dff6cc5c046279c95ff0c00fc0a0136c7b",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-ca@3.0.0/index.dic",
                size: 551583,
                sha256: "53096689870246a78fa408b1e7a8c49bc140bd466a84a384cfb509445fff7173",
            },
        ]),
    },
    Entry {
        tag: "en-GB",
        es: "Inglés (Reino Unido)",
        en: "English (United Kingdom)",
        license: "MIT AND BSD",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-gb@3.0.0/index.aff",
                size: 3086,
                sha256: "8ae1f19d4840d957728ad90555d5a8dff6cc5c046279c95ff0c00fc0a0136c7b",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-gb@3.0.0/index.dic",
                size: 552106,
                sha256: "869fe17ba4ee4b5401c60a666ee2d6a3dcc237f460b7294435df1cc6a799aa57",
            },
        ]),
    },
    Entry {
        tag: "en-ZA",
        es: "Inglés (Sudáfrica)",
        en: "English (South Africa)",
        license: "LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-za@3.0.0/index.aff",
                size: 35805,
                sha256: "d39436eedc236c02e5d2b904352a51c487e421ca33e803f500713b5a21c007d1",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-en-za@3.0.0/index.dic",
                size: 596444,
                sha256: "cde2b8460049ec0f87933f56b20396fbb693e322f852b4878706eb5b2acfd768",
            },
        ]),
    },
    Entry {
        tag: "de",
        es: "Alemán",
        en: "German",
        license: "GPL-2.0 OR GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de@3.0.0/index.aff",
                size: 19199,
                sha256: "57fdd1b16aac2131003c91e0cf2a488becb970382a402a9ce089307301cb3ef0",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de@3.0.0/index.dic",
                size: 1118194,
                sha256: "b5c781a0cf6f285fb6b9b8ab02fbea104b987104a1efdda8a835837e89e3ec77",
            },
        ]),
    },
    Entry {
        tag: "de-AT",
        es: "Alemán (Austria)",
        en: "German (Austria)",
        license: "GPL-2.0 OR GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de-at@3.0.0/index.aff",
                size: 19199,
                sha256: "04ebc966a0b1130d8fc62886bb801e77bf7d6a11accf205954c364d3c0c68864",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de-at@3.0.0/index.dic",
                size: 1121822,
                sha256: "02cbbeb74af85497b861b5782413b6c8c8ffab5c9423ef2e92265599b9359870",
            },
        ]),
    },
    Entry {
        tag: "de-CH",
        es: "Alemán (Suiza)",
        en: "German (Switzerland)",
        license: "GPL-2.0 OR GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de-ch@3.0.0/index.aff",
                size: 19199,
                sha256: "11d773a903ece02c71b5094d71dcf3afe27cad0383cfe063fddbde26b8443785",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-de-ch@3.0.0/index.dic",
                size: 1119710,
                sha256: "abb1abcc1951abba255d4e6289e5d44293338ae29d1331dea16c75bd89a43e1c",
            },
        ]),
    },
    Entry {
        tag: "bg",
        es: "Búlgaro",
        en: "Bulgarian",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-bg@2.0.0/index.aff",
                size: 58189,
                sha256: "cb6bfc56d6b1e70c812061086d7ec5ad6aaf6d35acd927a035f1cee0188ea477",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-bg@2.0.0/index.dic",
                size: 1566242,
                sha256: "44408b1ee50301e8f9a133b0ec92565bb8be49818c444d91821876d447f58906",
            },
        ]),
    },
    Entry {
        tag: "ca",
        es: "Catalán",
        en: "Catalan",
        license: "GPL-2.0 OR LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ca@3.0.0/index.aff",
                size: 49922,
                sha256: "bfc7d8412c9450ec63e00d13f2153191a11d04868b14d51cf6c50eace71efdb2",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ca@3.0.0/index.dic",
                size: 2876608,
                sha256: "e272aeff4b2d1a92b428a22b52c685292d04936e34dfe7786e27539175cbef2e",
            },
        ]),
    },
    Entry {
        tag: "ca-valencia",
        es: "Catalán (Valencia)",
        en: "Catalan (Valencia)",
        license: "GPL-2.0 OR LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ca-valencia@3.0.0/index.aff",
                size: 50122,
                sha256: "b4c50941df5a8e3116b706ceb6010b09a8e6b15a99e20c4f281fcbee2d2544e4",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ca-valencia@3.0.0/index.dic",
                size: 2881104,
                sha256: "80ada66b789096a526ab05d106e4658cd39bcc2c4442c4c893051bf4e8fa514c",
            },
        ]),
    },
    Entry {
        tag: "cs",
        es: "Checo",
        en: "Czech",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-cs@4.0.0/index.aff",
                size: 112714,
                sha256: "175e02acb4786042a9c87e3cb6d3746e3a5b3079752118c2d4f0bb2c756ce72b",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-cs@4.0.0/index.dic",
                size: 3648134,
                sha256: "bbc0a495671c29337279182799e171c173a21ae8968c89dd0fb7c713b40c7832",
            },
        ]),
    },
    Entry {
        tag: "hr",
        es: "Croata",
        en: "Croatian",
        license: "LGPL-2.1 OR SISSL",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-hr@2.0.0/index.aff",
                size: 96099,
                sha256: "230a7f0ca65159ecf8f3eea4afd79f7436415e83129b1d6b2424892074d8194d",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-hr@2.0.0/index.dic",
                size: 732589,
                sha256: "fb436f3a758cd4faf9ef4cd5c2e6e2a1e3abe535ee183095a2f59fd18dad0731",
            },
        ]),
    },
    Entry {
        tag: "da",
        es: "Danés",
        en: "Danish",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-da@6.0.0/index.aff",
                size: 81584,
                sha256: "cb5ef704de0ab8575c883c97981d5d242260c7ebe47b28c15c205443aca15976",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-da@6.0.0/index.dic",
                size: 3719300,
                sha256: "9a12345e1881c96f18cc460dbd062e47509571d5f2a2a9bf041da169856dc19e",
            },
        ]),
    },
    Entry {
        tag: "sk",
        es: "Eslovaco",
        en: "Slovak",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sk@2.0.0/index.aff",
                size: 99298,
                sha256: "a79dc992b849aa2355db38eea9c4722239993639d77bc81c9c1aa79f213e723c",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sk@2.0.0/index.dic",
                size: 3502147,
                sha256: "b6cdb6fb512c44881cc91329aea0b179840f5f9a3e6cb024c2ab8547f96f5d94",
            },
        ]),
    },
    Entry {
        tag: "sl",
        es: "Esloveno",
        en: "Slovenian",
        license: "GPL-3.0 OR LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sl@3.0.0/index.aff",
                size: 15054,
                sha256: "511043a4f9c64a966599e3d53fa1f4e9a172a87de4a7a0c2cf327098a3a605d1",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sl@3.0.0/index.dic",
                size: 3084448,
                sha256: "5bac615dbd301ddbefbdaafdae242a89e46605916d77958df22778e770a95b9e",
            },
        ]),
    },
    Entry {
        tag: "et",
        es: "Estonio",
        en: "Estonian",
        license: "LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-et@2.0.0/index.aff",
                size: 240016,
                sha256: "f568a1003d9d49d377e87e35a4b712a243b4490ef0647992c85169d46ed948e3",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-et@2.0.0/index.dic",
                size: 4457441,
                sha256: "237ff31093ec03c7f992919b8e7c9a4d3df90cdef9859edab571ebff42c9f5e8",
            },
        ]),
    },
    Entry {
        tag: "eu",
        es: "Euskera",
        en: "Basque",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-eu@4.0.0/index.aff",
                size: 2729393,
                sha256: "ba68948c642828c80e5b5fc7ea19876bd38ce6f874f4453c662395adca8fef2a",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-eu@4.0.0/index.dic",
                size: 2303418,
                sha256: "2f046ed070c11f9dc6f502577462bdc11a0966be50e0d9750823922a22d9e948",
            },
        ]),
    },
    Entry {
        tag: "fo",
        es: "Feroés",
        en: "Faroese",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fo@3.0.0/index.aff",
                size: 170213,
                sha256: "6e459e5a3346ee0b7ad3ddc98dd0a412226060c6e7be6e096cfdf039f877b491",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fo@3.0.0/index.dic",
                size: 1716099,
                sha256: "3b62983af6b5c093e2ec020ff35869cc3068167e7cc7f8cc9585456a6b1368db",
            },
        ]),
    },
    Entry {
        tag: "fr",
        es: "Francés",
        en: "French",
        license: "MPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fr@3.0.0/index.aff",
                size: 199870,
                sha256: "05a735d34c912e4e381ff08ee7c747923ccf5cf9dca81d8467982fa1ca51c2b7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fr@3.0.0/index.dic",
                size: 1229133,
                sha256: "984e933237bc1224a48f42828233be9b03228260ef67aa8e2bdddcd03a26230d",
            },
        ]),
    },
    Entry {
        tag: "fy",
        es: "Frisón",
        en: "Frisian",
        license: "GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fy@2.0.0/index.aff",
                size: 7020461,
                sha256: "10264e8cf0a21a448da15840422382c44c6f7592070a1cb8c103cf4f19ed03fd",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-fy@2.0.0/index.dic",
                size: 3612120,
                sha256: "529dd768a52b833fd3be90074dfeaaace18a785bd881e3d92ec1691312b901b1",
            },
        ]),
    },
    Entry {
        tag: "cy",
        es: "Galés",
        en: "Welsh",
        license: "LGPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-cy@2.0.0/index.aff",
                size: 7489,
                sha256: "757c350b84889c4d0711c93760509fe532863079262695c069550f9a9c1c5222",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-cy@2.0.0/index.dic",
                size: 888651,
                sha256: "ef8f01db311cf17c617377d22b11f6752b01c65f5457820cc04d877bba6b92ff",
            },
        ]),
    },
    Entry {
        tag: "gl",
        es: "Gallego",
        en: "Galician",
        license: "GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-gl@3.0.0/index.aff",
                size: 1159910,
                sha256: "e2abc4122548c5f9e914fbbbcbebad3486b1492ac352fef72b95be93e32a0617",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-gl@3.0.0/index.dic",
                size: 8636406,
                sha256: "ca5f8d735a13225c1dabab042ddac8c58fd5e820ffba807ba8024d0fa0a68170",
            },
        ]),
    },
    Entry {
        tag: "el",
        es: "Griego",
        en: "Greek",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-el@4.0.0/index.aff",
                size: 20058,
                sha256: "5d2e3580af6d3523ac4470335a4b05968e59dddc58e1a7f2b260c81342e80063",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-el@4.0.0/index.dic",
                size: 19421967,
                sha256: "f08daefb302600beb1b345e4fd77f4ecf6617aa080a72efe6ae7eec0ad5b2ac7",
            },
        ]),
    },
    Entry {
        tag: "hu",
        es: "Húngaro",
        en: "Hungarian",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-hu@3.0.0/index.aff",
                size: 807730,
                sha256: "625a5fb8bf77cf1a4d73288883b8abeff4753f736579a35ec285088fb9098d2c",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-hu@3.0.0/index.dic",
                size: 3114250,
                sha256: "b6bda85603bb293de53b6deed5043771b1a61958f76e09aa8058c26e563f63e1",
            },
        ]),
    },
    Entry {
        tag: "ga",
        es: "Irlandés",
        en: "Irish",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ga@3.0.0/index.aff",
                size: 20537,
                sha256: "1c48edbeb0e4225e612bb92d21f819fec58c9121b236db5ac0bba458982623b7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ga@3.0.0/index.dic",
                size: 1582329,
                sha256: "3ca59ca30da8875020f83697d9f817d44b4efa02d78fe9fb52a2c5a86527349d",
            },
        ]),
    },
    Entry {
        tag: "is",
        es: "Islandés",
        en: "Icelandic",
        license: "CC-BY-SA-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-is@2.0.0/index.aff",
                size: 309734,
                sha256: "0168050c64a369c55b5aeb61f9dfe484d2aa7512d78bb3fa36779ea24b467c50",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-is@2.0.0/index.dic",
                size: 2454138,
                sha256: "8447594fd7eb1d6d43725c4ca49b00d3f00c4c4f3ac2f2b6dfe3f56eb211d280",
            },
        ]),
    },
    Entry {
        tag: "it",
        es: "Italiano",
        en: "Italian",
        license: "GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-it@2.0.0/index.aff",
                size: 70020,
                sha256: "5770cd3e16d494c045b4a9a4a9fcd7962577e642d0384a7129c020a12cdd2c79",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-it@2.0.0/index.dic",
                size: 1295754,
                sha256: "b1348fbdb6f441ea9dd7e33b2cfcb96ead39ccd5e48bf894972774cd5aa86abb",
            },
        ]),
    },
    Entry {
        tag: "lv",
        es: "Letón",
        en: "Latvian",
        license: "LGPL-2.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lv@2.0.0/index.aff",
                size: 130475,
                sha256: "a11f646c6905d6c96f3218ada4a6cf84129c9e6169720ac1a17f1707940a2890",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lv@2.0.0/index.dic",
                size: 1844831,
                sha256: "bf7d054e28bc5e44df19410f3ed9d5fd8d6a4d8c051676650388c4e8d65c3148",
            },
        ]),
    },
    Entry {
        tag: "lt",
        es: "Lituano",
        en: "Lithuanian",
        license: "BSD-3-Clause",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lt@2.0.0/index.aff",
                size: 99714,
                sha256: "79c6f8304490d1c8b27ec93e509b2f635d9bb21d45a2d41c15162b18c8ff897c",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lt@2.0.0/index.dic",
                size: 1181184,
                sha256: "a751750b040623cf408cf1a3b6f6336141b55ac9519e54068dbeaa52eb395ccd",
            },
        ]),
    },
    Entry {
        tag: "lb",
        es: "Luxemburgués",
        en: "Luxembourgish",
        license: "EUPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lb@4.0.0/index.aff",
                size: 79066,
                sha256: "0f32ab1e7e9e3a0e6f8ddf2d062897291587d8db60f6b04d0bfbcac14965a643",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-lb@4.0.0/index.dic",
                size: 3704091,
                sha256: "fdcfb369bf6d4f38ad0ae3d831e40b55e9c0a97680f2f339e5bed9eecccd96fc",
            },
        ]),
    },
    Entry {
        tag: "mk",
        es: "Macedonio",
        en: "Macedonian",
        license: "GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-mk@2.0.0/index.aff",
                size: 181552,
                sha256: "4774871b7cafa2d59bd2f539be7a2293f4aa2b2e2a331f1d11f8bcb849b4105e",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-mk@2.0.0/index.dic",
                size: 2279845,
                sha256: "5008053d3b4e4be163c32b23a9d0551ae7aefceaa7d0760c07f2ebc10af7afb5",
            },
        ]),
    },
    Entry {
        tag: "nl",
        es: "Neerlandés",
        en: "Dutch",
        license: "BSD-3-Clause OR CC-BY-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nl@2.0.0/index.aff",
                size: 46732,
                sha256: "b430d9cf5f4170d9e5072397927e1402b34aa877d1f4c8fbc00dab6370d87312",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nl@2.0.0/index.dic",
                size: 2489166,
                sha256: "be192fdc36efd39dde0fb9a5a113143e0a906782e81ed68a74a710edced378d0",
            },
        ]),
    },
    Entry {
        tag: "nb",
        es: "Noruego (bokmål)",
        en: "Norwegian (Bokmål)",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nb@3.0.0/index.aff",
                size: 17381,
                sha256: "515a1e5f32ffa555d253c827830420dc5bb1d9a59ea9f720729acb0874c6a8c3",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nb@3.0.0/index.dic",
                size: 5349724,
                sha256: "e97fdf7f441b3c46e1d0761a8ad25fa1883d0977d70ea8cb04751cb1c47fa10e",
            },
        ]),
    },
    Entry {
        tag: "nn",
        es: "Noruego (nynorsk)",
        en: "Norwegian (Nynorsk)",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nn@3.0.0/index.aff",
                size: 13615,
                sha256: "e50821655063f5680a3e4cf775b0a69c87de74bd6d2bbbb5da14ff8de4633beb",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-nn@3.0.0/index.dic",
                size: 3338635,
                sha256: "eaf1dc7ee7c848358df9aa231640b054ca4e388f2a870185528e4b229626faa6",
            },
        ]),
    },
    Entry {
        tag: "oc",
        es: "Occitano",
        en: "Occitan",
        license: "GPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-oc@2.0.0/index.aff",
                size: 19560,
                sha256: "aad666af536d132640941b2231287600dd226fcd432f6ca5c96281ac4bfbe13f",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-oc@2.0.0/index.dic",
                size: 2767078,
                sha256: "986e7947c13682f4a56ac46737480475ec599b51e99a146e07d66f5ed2417b7f",
            },
        ]),
    },
    Entry {
        tag: "pl",
        es: "Polaco",
        en: "Polish",
        license: "GPL-3.0 OR LGPL-3.0 OR MPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pl@2.0.0/index.aff",
                size: 268824,
                sha256: "de7b54a8fa37562d58b481cf3d87a63e3dcc2d74021f6403eb0e4f5df9ecc225",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pl@2.0.0/index.dic",
                size: 4683579,
                sha256: "74b6155391025419967c26913541b55b36d58e80b1028037d4a0b8ddcb18d0b7",
            },
        ]),
    },
    Entry {
        tag: "pt-BR",
        es: "Portugués (Brasil)",
        en: "Portuguese (Brazil)",
        license: "LGPL-3.0 OR MPL-2.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pt@4.0.0/index.aff",
                size: 979789,
                sha256: "a9f3621b94eb4d6838474bf9982027758e77dcb248815f49409b1a4a477dbd27",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pt@4.0.0/index.dic",
                size: 4477692,
                sha256: "32e2edd83541d58613bcc83ef731a79aadf85ed57e977a16c6b5f711a7a36cee",
            },
        ]),
    },
    Entry {
        tag: "pt-PT",
        es: "Portugués (Portugal)",
        en: "Portuguese (Portugal)",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pt-pt@2.0.0/index.aff",
                size: 95089,
                sha256: "975a209fcc892cb382fa5f34a28c391a39668661ce373ae071287809c5fcae24",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-pt-pt@2.0.0/index.dic",
                size: 1475328,
                sha256: "fcac21564163586df74ba88cde362bb75560548b35bcaa780558c8f97f43de04",
            },
        ]),
    },
    Entry {
        tag: "ro",
        es: "Rumano",
        en: "Romanian",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ro@3.0.0/index.aff",
                size: 55040,
                sha256: "3ee127a667bdec829faee546ae32033e8f10f7c63117f9b572ef03ad9df2b76b",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ro@3.0.0/index.dic",
                size: 2202394,
                sha256: "c26a9356f598a0ae89e7be650f6bdd9ba70acce66b41d7ab14c0c68639b6ed33",
            },
        ]),
    },
    Entry {
        tag: "ru",
        es: "Ruso",
        en: "Russian",
        license: "BSD-3-Clause",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ru@3.0.0/index.aff",
                size: 71236,
                sha256: "38ce7d4af78e211e9bafe4bf7e3d6a2c420591136cb738ec6648f8fdf6524cd7",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-ru@3.0.0/index.dic",
                size: 3473191,
                sha256: "f6047416a0204adbecf3a451b874ec8a97ee37e2cbc714466ef04d8dbcc0d6fc",
            },
        ]),
    },
    Entry {
        tag: "sr",
        es: "Serbio",
        en: "Serbian",
        license: "GPL-2.0 OR LGPL-2.1 OR MPL-1.1 OR CC-BY-SA-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sr@4.0.0/index.aff",
                size: 1296,
                sha256: "10e11edbd55742975f0720b26a2b6669187e9b91fabc5063ee81f0db2f73279f",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sr@4.0.0/index.dic",
                size: 4447970,
                sha256: "8bdbbe464f20a5a600ccad1ff0257883c42bb6170a55440d45b4b39e002f433a",
            },
        ]),
    },
    Entry {
        tag: "sv",
        es: "Sueco",
        en: "Swedish",
        license: "LGPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sv@4.0.0/index.aff",
                size: 18581,
                sha256: "ff8ddb979daa9f128e7489ece5edd666ada7af787933221543b7cecb2b3ed478",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-sv@4.0.0/index.dic",
                size: 2344199,
                sha256: "540ff8d0d9b05aae66dd919625d3a0bd25026d1e157027e6602e5dd11a07b645",
            },
        ]),
    },
    Entry {
        tag: "uk",
        es: "Ucraniano",
        en: "Ukrainian",
        license: "GPL-3.0",
        files: Some([
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-uk@4.0.0/index.aff",
                size: 203526,
                sha256: "cd22837ffdbf96d57f3f7c5702f37f9069eb480cb3078668b32e1c69b0549fc1",
            },
            File {
                url: "https://cdn.jsdelivr.net/npm/dictionary-uk@4.0.0/index.dic",
                size: 8448957,
                sha256: "38fc49e64b54f7154a045edfd6e51f47ed4cb1e33c013a0e6de942713a82e199",
            },
        ]),
    },
];
