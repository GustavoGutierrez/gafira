#!/usr/bin/env python3
"""Builds Elementos → Emojis (spec 165) from a checkout of the Noto Emoji
repository: assets/emoji/noto/{emoji.bin,emoji.json.gz,LICENSE}.

    git clone --depth 1 --branch v2026-09-24-unicode18_0 \\
        https://github.com/googlefonts/noto-emoji noto
    # Unicode data: emoji-test.txt and the CLDR annotations of es and en
    python3 -I tools/gen_noto_emoji.py noto data work

`data` holds emoji-test.txt, ann-{es,en}.json and annd-{es,en}.json (the
annotations and the derived annotations of cldr-json); `work` is an empty
folder for the drawings made smaller by `npx svgo@4`.

emoji.bin is one zlib stream per emoji: its drawing and the ones of its skin
tones, apart by a zero byte. emoji.json.gz is the index, in the order of
Unicode.
"""
import collections
import gzip
import json
import re
import shutil
import subprocess
import sys
import zlib
from pathlib import Path

TONES = {f"1f3f{c}": str(i + 1) for i, c in enumerate("bcdef")}
SVGO = """export default { multipass: true, floatPrecision: 2, plugins: [
  { name: 'preset-default', params: { overrides: {
    convertPathData: { floatPrecision: 2 },
    convertTransform: { floatPrecision: 4, transformPrecision: 5 },
    mergePaths: false } } },
  'removeDimensions' ] };
"""


def key(codes: str) -> str:
    """The name of a drawing in the repository, from code points."""
    return "_".join(c.lower().zfill(4) for c in codes.split() if c != "FE0F")


def main(repo: Path, data: Path, work: Path) -> None:
    source = work / "in"
    small = work / "out"
    source.mkdir()
    for folder in (repo / "third_party/region-flags/waved-svg", repo / "2D/svg"):
        for svg in folder.glob("*.svg"):
            shutil.copy(svg, source / svg.name)
    config = work / "svgo.config.mjs"
    config.write_text(SVGO)
    subprocess.run(
        ["npx", "--yes", "svgo@4", "--config", str(config), "-q",
         "-f", str(source), "-o", str(small)],
        check=True,
    )
    words = {}
    for lang in ("es", "en"):
        said = {}
        for name, root in (("annd", "annotationsDerived"), ("ann", "annotations")):
            said |= json.loads((data / f"{name}-{lang}.json").read_text())[root]["annotations"]
        words[lang] = said

    def names(text: str, lang: str) -> tuple[str, str]:
        found = words[lang].get(text) or words[lang].get(text.replace("\ufe0f", "")) or {}
        name = (found.get("tts") or [""])[0]
        return name, " ".join(w for w in found.get("default", []) if w != name)

    groups, emojis = [], []
    for line in (data / "emoji-test.txt").read_text().splitlines():
        if line.startswith("# group: "):
            groups.append(line[9:])
            continue
        m = re.match(r"([0-9A-F ]+?)\s*; fully-qualified\s*# \S+ E[\d.]+ (.*)", line)
        if not m:
            continue
        codes = m[1].lower().split()
        text = "".join(chr(int(c, 16)) for c in codes)
        drawing = (small / f"emoji_u{key(m[1])}.svg").read_text()
        tones = "".join(TONES[c] for c in codes if c in TONES)
        if tones:
            # Unicode lists the skin tones right after their emoji.
            emojis[-1]["tones"].append((text, tones, drawing))
            continue
        emojis.append({"text": text, "group": len(groups) - 1, "name": m[2],
                       "tones": [], "drawing": drawing})

    out = Path(__file__).resolve().parent.parent / "assets/emoji/noto"
    out.mkdir(parents=True, exist_ok=True)
    blob, index = bytearray(), []
    for e in emojis:
        parts = [e["drawing"], *(t[2] for t in e["tones"])]
        packed = zlib.compress("\0".join(parts).encode(), 9)
        es, es_words = names(e["text"], "es")
        en, en_words = names(e["text"], "en")
        index.append([
            e["text"], e["group"], es or en or e["name"], en or e["name"],
            es_words, en_words, len(blob), len(packed),
            [[t[0], t[1]] for t in e["tones"]],
        ])
        blob += packed
    used = sorted({e["group"] for e in emojis})
    for entry in index:
        entry[1] = used.index(entry[1])
    (out / "emoji.bin").write_bytes(blob)
    body = json.dumps({"groups": [groups[g] for g in used], "emojis": index},
                      ensure_ascii=False, separators=(",", ":")).encode()
    (out / "emoji.json.gz").write_bytes(gzip.compress(body, 9, mtime=0))
    shutil.copy(repo / "2D/svg/LICENSE", out / "LICENSE")
    count = collections.Counter(e["group"] for e in emojis)
    print(len(emojis), "emojis,", sum(len(e["tones"]) for e in emojis), "skin tones,",
          len(blob), "bytes;", [(groups[g], n) for g, n in sorted(count.items())])
    print("no Spanish name:", [e[0] for e in index if e[2] == e[3]][:40])


if __name__ == "__main__":
    main(*(Path(a) for a in sys.argv[1:4]))
