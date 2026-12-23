#!/usr/bin/env python3
"""Builds Elementos → Símbolos (spec 165): assets/symbols/symbols.json, the
special characters by category with their names in Spanish and English, and
assets/fonts/symbols/GafiraSymbols.ttf, which draws the ones a font lacks.

    python3 tools/gen_symbols.py fonts data

`fonts` holds the Noto files named in FONTS, from https://github.com/google/fonts;
`data` holds the CLDR annotations ann-{es,en}.json of cldr-json.
"""
import json
import sys
import tempfile
import unicodedata
from pathlib import Path

from fontTools import merge, subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

# In order: a character comes from the first that has it.
FONTS = [
    "NotoSans%5Bwdth,wght%5D.ttf",
    "NotoSansMath-Regular.ttf",
    "NotoSansSymbols2-Regular.ttf",
    "NotoSansSymbols%5Bwght%5D.ttf",
    "NotoMusic-Regular.ttf",
]

KEPT = {"GlyphOrder", "head", "hhea", "maxp", "OS/2", "hmtx", "cmap", "loca", "glyf",
        "name", "post"}

CATEGORIES = [

    ("punctuation", "¿¡…–—‘’‚“”„‹›«»·•‣◦§¶†‡‰‱′″‴‖¦°ºª№ℓ※⁂‽⸮¨´`^~¸¬¯_"),
    ("currency", "$¢£€¥₿₡₢₣₤₥₦₧₨₩₪₫₭₮₱₲₳₴₵₸₹₺₼₽₾¤"),
    ("math", "+−±∓×÷=≠≈≡≢≅≃∼∝<>≤≥≪≫≦≧⊕⊖⊗⊙√∛∜∞∑∏∐∫∬∭∮∯∂∇∆∅∈∉∋∌⊂⊃⊆⊇⊄⊅∪∩∖∀∃∄∴∵∧∨¬⊻⊢⊣⊤⊥⊨∥∦∠∡∢∟⋅∘⋯⋮⋱∗⋆⌈⌉⌊⌋⟨⟩ℕℤℚℝℂℙℵℏℑℜ℘ƒ"),
    ("arrows", "←→↑↓↔↕↖↗↘↙⇐⇒⇑⇓⇔⇕⇠⇢⇡⇣↩↪↰↱↲↳↵↶↷↺↻⟲⟳⟵⟶⟷⟸⟹⟺↦⇄⇅⇆⇇⇈⇉⇊➔➜➙➛➝➞➟➠➡➢➣➤➥➦➧➨➲➳➵➸➺➻➼➽➾"),
    ("greek", "αβγδεζηθικλμνξοπρςστυφχψωϑϕϖϱϵΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ"),
    ("scripts", "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱ₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₒₓₕₖₗₘₙₚₛₜ"),
    ("fractions", "½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅐⅛⅜⅝⅞⅑⅒⁄%‰"),
    ("marks", "©®™℠℗✓✔✗✘✕✖☐☑☒★☆✦✧✩✪✫✬✭✮✯✰✱✲✳✴✵✶✷✸✹✺✻✼✽✾✿❀❁❂❃❇❈❉❊❋❖❥❦❧☙♥♡♠♤♣♧♦♢"),
    ("shapes", "■□▢▣▤▥▦▧▨▩▪▫▬▭▮▯▲△▴▵▶▷▸▹►▻▼▽▾▿◀◁◂◃◆◇◈◉◊○◌◍◎●◐◑◒◓◔◕◖◗◘◙◚◛◜◝◞◟◠◡◢◣◤◥◦◯⬒⬓⬔⬕⬖⬗⬘⬙⬟⬠⬡⬢⬣"),
    ("numbers", "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳⓪❶❷❸❹❺❻❼❽❾❿➀➁➂➃➄➅➆➇➈➉ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩⅪⅫⅬⅭⅮⅯⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ"),
    ("latin", "ÁÀÂÄÃÅĀĂĄÆÇĆČĈĊÐĎÉÈÊËĒĖĘĚĞĢÍÌÎÏĪĮİĶŁĹĻĽÑŃŅŇÓÒÔÖÕØŌŐŒŔŘŚŞŠȘßŤȚÞÚÙÛÜŪŮŰŲŴÝŶŸŹŻŽáàâäãåāăąæçćčĉċðďéèêëēėęěğģíìîïīįıķłĺļľñńņňóòôöõøōőœŕřśşšșťțþúùûüūůűųŵýŷÿźżž"),
    ("technical", "⌘⌥⇧⌃⎋⏎⌫⌦⇥⇤␣⏏⌂⌀⌖⎈⏻⚙⚡☎✆✉✎✏✐✑✒✂✄⌛⌚℃℉Å℮Ω℧µ℞⚕⚗⚛☢☣⚠⚖⚒⚔⚓"),
    ("music", "♩♪♫♬♭♮♯𝄞𝄢𝄡𝄐𝄑𝄆𝄇𝄀𝄂𝄽𝄾𝅝"),
    ("signs", "☀☁☂☃☄☼☽☾♁♀♂⚥⚧☿♃♄♅♆♇♈♉♊♋♌♍♎♏♐♑♒♓☮☯☸✝☪✡☥☦♔♕♖♗♘♙♚♛♜♝♞♟⚀⚁⚂⚃⚄⚅☚☛☜☝☞☟☹☺☻"),
]

GREEK = dict(zip("αβγδεζηθικλμνξοπρςστυφχψω", [
    "alfa", "beta", "gamma", "delta", "épsilon", "zeta", "eta", "theta", "iota", "kappa",
    "lambda", "mi", "ni", "xi", "ómicron", "pi", "ro", "sigma final", "sigma", "tau",
    "ípsilon", "fi", "ji", "psi", "omega"]))
GREEK |= {"ϑ": "theta cursiva", "ϕ": "fi recta", "ϖ": "pi cursiva", "ϱ": "ro cursiva",
          "ϵ": "épsilon lunar"}
MARKS = {"\u0301": "acento agudo", "\u0300": "acento grave", "\u0302": "circunflejo",
         "\u0308": "diéresis", "\u0303": "tilde", "\u030a": "anillo", "\u0304": "macrón",
         "\u0306": "breve", "\u0328": "ogonek", "\u0327": "cedilla", "\u030c": "carón",
         "\u0307": "punto encima", "\u030b": "doble agudo", "\u0326": "coma debajo"}
FRACTIONS = dict(zip("½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅐⅛⅜⅝⅞⅑⅒", [
    "un medio", "un tercio", "dos tercios", "un cuarto", "tres cuartos", "un quinto",
    "dos quintos", "tres quintos", "cuatro quintos", "un sexto", "cinco sextos",
    "un séptimo", "un octavo", "tres octavos", "cinco octavos", "siete octavos",
    "un noveno", "un décimo"]))
# What CLDR does not name in Spanish.
SPANISH = {
    "‹": "comilla angular simple de apertura", "›": "comilla angular simple de cierre",
    "‣": "viñeta triangular", "‱": "por diez mil", "‖": "doble barra vertical",
    "¦": "barra partida", "ª": "ordinal femenino", "º": "ordinal masculino",
    "№": "número", "ℓ": "litro", "⸮": "interrogación invertida", "¸": "cedilla",
    "¯": "macrón", "¤": "moneda genérica", "₡": "colón", "₦": "naira", "₧": "peseta",
    "₪": "séquel", "₫": "dong", "₭": "kip", "₮": "tugrik", "₲": "guaraní", "₴": "grivna",
    "₵": "cedi", "₸": "tenge", "₺": "lira turca", "₼": "manat", "₾": "lari",
    "≢": "no idéntico a", "∛": "raíz cúbica", "∜": "raíz cuarta", "∐": "coproducto",
    "∭": "integral triple", "∮": "integral de contorno", "∯": "integral de superficie",
    "∌": "no contiene como elemento", "⊄": "no es subconjunto de",
    "⊅": "no es superconjunto de", "∖": "diferencia de conjuntos", "∄": "no existe",
    "∨": "o lógico", "⊻": "o exclusivo", "⊢": "demuestra", "⊣": "tachuela izquierda",
    "⊤": "verdadero", "⊨": "modela", "∦": "no paralelo a", "∡": "ángulo medido",
    "∢": "ángulo esférico", "⌈": "techo izquierdo", "⌉": "techo derecho",
    "⌊": "suelo izquierdo", "⌋": "suelo derecho", "⟨": "corchete angular izquierdo",
    "⟩": "corchete angular derecho", "ℕ": "números naturales", "ℤ": "números enteros",
    "ℚ": "números racionales", "ℝ": "números reales", "ℂ": "números complejos",
    "ℙ": "números primos", "ℵ": "álef, infinito", "ℏ": "constante de Planck reducida",
    "ℑ": "parte imaginaria", "ℜ": "parte real", "℘": "función de Weierstrass",
    "ƒ": "función, florín", "⇕": "flecha doble arriba y abajo",
    "⟲": "girar a la izquierda", "⟳": "girar a la derecha",
    "⟵": "flecha larga izquierda", "⟶": "flecha larga derecha",
    "⟷": "flecha larga izquierda y derecha", "⟸": "flecha doble larga izquierda",
    "⟹": "flecha doble larga derecha, implica", "⟺": "si y solo si",
    "℠": "marca de servicio", "✓": "marca de verificación", "✗": "equis",
    "✘": "equis gruesa", "✕": "multiplicación, cerrar", "☐": "casilla vacía",
    "☒": "casilla con equis", "★": "estrella rellena", "☆": "estrella vacía",
    "✦": "destello relleno", "✧": "destello vacío", "✿": "flor rellena",
    "❀": "flor blanca", "❁": "flor con contorno", "❖": "rombos", "❦": "hoja, corazón floral",
    "❧": "hoja girada", "☙": "hoja invertida", "♡": "corazón vacío", "❥": "corazón girado",
    "♤": "pica vacía", "♧": "trébol vacío", "♢": "diamante vacío",
    "⌘": "tecla Comando", "⌥": "tecla Opción", "⌃": "tecla Control", "⎋": "tecla Escape",
    "⏎": "tecla Intro", "⌫": "borrar a la izquierda", "⌦": "borrar a la derecha",
    "␣": "espacio", "⌂": "casa, inicio", "⌀": "diámetro", "⌖": "posición, mira",
    "⎈": "timón", "⏻": "encendido", "✆": "teléfono", "✎": "lápiz", "✐": "lápiz arriba",
    "✑": "plumilla vacía", "✄": "tijeras", "℃": "grados Celsius", "℉": "grados Fahrenheit",
    "Å": "ángstrom", "℮": "cantidad estimada", "Ω": "ohmio", "℧": "siemens, mho",
    "℞": "receta médica", "♩": "negra", "♫": "corcheas unidas", "♬": "semicorcheas unidas",
    "♮": "becuadro", "𝄞": "clave de sol", "𝄢": "clave de fa", "𝄡": "clave de do",
    "𝄐": "calderón", "𝄑": "calderón invertido", "𝄆": "inicio de repetición",
    "𝄇": "fin de repetición", "𝄀": "barra de compás", "𝄂": "barra final",
    "𝄽": "silencio de negra", "𝄾": "silencio de corchea", "𝅝": "redonda",
    "☼": "sol con rayos", "☽": "cuarto creciente", "☾": "cuarto menguante",
    "♁": "Tierra", "⚥": "hombre y mujer", "☿": "Mercurio", "♃": "Júpiter", "♄": "Saturno",
    "♅": "Urano", "♆": "Neptuno", "♇": "Plutón", "☥": "anj, cruz egipcia",
    "♔": "rey blanco", "♕": "dama blanca", "♖": "torre blanca", "♗": "alfil blanco",
    "♘": "caballo blanco", "♙": "peón blanco", "♚": "rey negro", "♛": "dama negra",
    "♜": "torre negra", "♝": "alfil negro", "♞": "caballo negro", "♟": "peón negro",
    "☚": "mano rellena a la izquierda", "☛": "mano rellena a la derecha",
    "☜": "mano a la izquierda", "☞": "mano a la derecha", "☟": "mano hacia abajo",
    "☻": "cara sonriente rellena", "⓪": "0 en círculo",
    **{c: f"dado con {i + 1}" for i, c in enumerate("⚀⚁⚂⚃⚄⚅")},
}


def spanish(char: str, category: str, said: dict) -> str:
    """The Spanish name of `char`; empty when there is none better than its
    category."""
    if char in SPANISH:
        return SPANISH[char]
    if category == "greek":
        low = char if char in GREEK else char.lower()
        return GREEK[low] + ("" if low == char else " mayúscula")
    if char in FRACTIONS:
        return FRACTIONS[char]
    if category == "latin":
        base = unicodedata.normalize("NFD", char)
        if len(base) == 2 and base[1] in MARKS:
            return f"{base[0]} con {MARKS[base[1]]}"
        return ""
    plain = unicodedata.normalize("NFKC", char)
    if category == "scripts":
        kind = "superíndice" if "SUPERSCRIPT" in unicodedata.name(char) else "subíndice"
        return f"{plain} {kind}"
    if category == "numbers":
        if "ROMAN" in unicodedata.name(char):
            return f"número romano {plain}"
        value = unicodedata.numeric(char, None)
        shown = plain if value is None else str(int(value))
        filled = "relleno" if "NEGATIVE" in unicodedata.name(char) else ""
        return f"{shown} en círculo {filled}".strip()
    return (said.get(char, {}).get("tts") or [""])[0]


def main(fonts: Path, data: Path) -> None:
    root = Path(__file__).resolve().parent.parent
    said = {lang: json.loads((data / f"ann-{lang}.json").read_text())
            ["annotations"]["annotations"] for lang in ("es", "en")}
    wanted = {ord(c) for _, chars in CATEGORIES for c in chars}
    left, parts = set(wanted), []
    with tempfile.TemporaryDirectory() as folder:
        for i, name in enumerate(FONTS):
            font = TTFont(fonts / name)
            take = left & set(font.getBestCmap())
            left -= take
            if "fvar" in font:
                axes = {a.axisTag: a.defaultValue for a in font["fvar"].axes}
                font = instancer.instantiateVariableFont(font, axes)
            for table in set(font.keys()) - KEPT:
                del font[table]
            options = subset.Options(layout_features=[], hinting=False, notdef_outline=True)
            cut = subset.Subsetter(options)
            cut.populate(unicodes=take)
            cut.subset(font)
            assert font["head"].unitsPerEm == 1000, name
            parts.append(str(Path(folder) / f"{i}.ttf"))
            font.save(parts[-1])
        whole = merge.Merger().merge(parts)
        for record in whole["name"].names:
            if record.nameID in (1, 3, 4, 6, 16):
                record.string = "GafiraSymbols" if record.nameID == 6 else "Gafira Symbols"
        out = root / "assets/fonts/symbols/GafiraSymbols.ttf"
        out.parent.mkdir(parents=True, exist_ok=True)
        whole["head"].modified = whole["head"].created
        whole.recalcTimestamp = False
        whole.save(out)
    print("in no font:", "".join(map(chr, sorted(left))))
    table, bare = [], []
    for category, chars in CATEGORIES:
        rows = []
        for c in dict.fromkeys(chars):
            if ord(c) in left:
                continue
            en = (said["en"].get(c, {}).get("tts") or [unicodedata.name(c).lower()])[0]
            es = spanish(c, category, said["es"])
            if not es:
                bare.append(c)
            more = " ".join(said["es"].get(c, {}).get("default", []))
            rows.append([c, es, en, more])
        table.append({"key": category, "chars": rows})
    target = root / "assets/symbols/symbols.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    lines = [json.dumps(t, ensure_ascii=False, separators=(",", ":")) for t in table]
    target.write_text("[\n" + ",\n".join(lines) + "\n]\n")
    print(sum(len(t["chars"]) for t in table), "characters,", out.stat().st_size,
          "bytes; no Spanish name:", "".join(bare))


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
