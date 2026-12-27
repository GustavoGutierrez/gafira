#!/usr/bin/env python3
"""Writes the maps of assets/maps/ but the one of Colombia, from two files of
Natural Earth (public domain): the first-level divisions, 1:10m, and the
countries, 1:50m:

    python3 -I tools/gen_maps.py ne_10m_admin_1_states_provinces.geojson \
        ne_50m_admin_0_countries.geojson assets/maps

Each map is drawn on an equal-area projection around its middle, and scaled to
17 units on its longest side, so all of them have the same detail. The points
are snapped to a grid, the same for both sides of a border: no gap opens
between neighbours. A file holds, line by line:

    =|step              how many 1/10000 of a unit a step is
    #|x0 y0 x1 y1       a box around what is drawn apart, in 1/10000
    code|iso|name in Spanish|name in English|x y     a region, and its name's place
    dx dy dx dy ...     a ring of it, in steps
"""

import json
import math
import sys
from pathlib import Path

SIDE = 17.0

# id: (code of the country in Natural Earth, how many regions it has)
COUNTRIES = {
    "mx": ("MEX", 32), "gt": ("GTM", 22), "hn": ("HND", 18), "sv": ("SLV", 14),
    "ni": ("NIC", 17), "cr": ("CRI", 7), "pa": ("PAN", 12), "cu": ("CUB", 16),
    "do": ("DOM", 32), "ve": ("VEN", 25), "ec": ("ECU", 24), "pe": ("PER", 26),
    "bo": ("BOL", 9), "cl": ("CHL", 16), "ar": ("ARG", 24), "py": ("PRY", 18),
    "uy": ("URY", 19), "br": ("BRA", 27), "es": ("ESP", 52), "pt": ("PRT", 20),
    "us": ("USA", 51), "ca": ("CAN", 13),
}
# The countries whose regions are called otherwise in English.
IN_ENGLISH = {"us", "ca"}
# (map, code): (code, Spanish, English); None keeps what there is.
FIXED = {
    ("mx", "DIF"): ("CMX", "Ciudad de México", "Ciudad de México"),
    ("mx", "MEX"): ("MEX", "Estado de México", "Estado de México"),
    ("gt", "QZ"): (None, "Quetzaltenango", "Quetzaltenango"),
    ("ni", "AN"): (None, "Costa Caribe Norte", "Costa Caribe Norte"),
    ("ni", "AS"): (None, "Costa Caribe Sur", "Costa Caribe Sur"),
    ("ni", "SJ"): (None, "Río San Juan", "Río San Juan"),
    ("pa", "8"): (None, "Panamá", "Panamá"),
    ("pa", "EM"): (None, "Emberá-Wounaan", "Emberá-Wounaan"),
    ("pa", "KY"): (None, "Guna Yala", "Guna Yala"),
    ("pa", "NB"): (None, "Ngäbe-Buglé", "Ngäbe-Buglé"),
    ("cu", "03"): (None, "La Habana", "La Habana"),
    ("do", "08"): (None, "El Seibo", "El Seibo"),
    ("do", "07"): (None, "Elías Piña", "Elías Piña"),
    ("do", "19"): (None, "Hermanas Mirabal", "Hermanas Mirabal"),
    ("ve", "X"): (None, "La Guaira", "La Guaira"),
    ("ec", "B"): (None, "Bolívar", "Bolívar"),
    ("ec", "M"): (None, "Manabí", "Manabí"),
    ("ec", "R"): (None, "Los Ríos", "Los Ríos"),
    ("ec", "U"): (None, "Sucumbíos", "Sucumbíos"),
    ("bo", "B"): (None, "Beni", "Beni"),
    ("cl", "AI"): (None, "Aysén", "Aysén"),
    ("cl", "BI"): (None, "Biobío", "Biobío"),
    ("cl", "LI"): (None, "O'Higgins", "O'Higgins"),
    ("cl", "MA"): (None, "Magallanes", "Magallanes"),
    ("cl", "RM"): (None, "Metropolitana de Santiago", "Metropolitana de Santiago"),
    ("es", "PM"): (None, "Illes Balears", "Illes Balears"),
    ("us", "DC"): (None, "Distrito de Columbia", "District of Columbia"),
    ("ca", "QC"): (None, "Quebec", "Quebec"),
}
# Far from the rest and very small: left out. (map, west, south, east, north)
LEFT_OUT = [
    ("cl", -120, -40, -76.5, -20), ("br", -34, -25, -25, 5),
    ("cr", -90, 3, -86.5, 7), ("ve", -65, 15, -63, 17),
    ("hn", -84.5, 17, -83, 18), ("mx", -120, 15, -108.5, 21),
    ("mx", -119, 28.5, -117.6, 29.5), ("us", 170, 40, 181, 60), ("pt", -17, 29, -15, 31),
    ("us", -181, 15, -161, 28.7),
]
# Drawn apart: (map, box in degrees, scale, where the middle of its frame goes
# in shares of the rest of the map: across from the left, down from the top).
APART = [
    ("es", (-19, 27, -13, 30), 1.0, (0.02, 1.06)),
    ("pt", (-32, 36, -24, 40.5), 0.45, (-0.95, 0.25)),
    ("pt", (-18, 32, -16, 33.5), 1.0, (-0.95, 0.6)),
    ("ec", (-93, -2, -88, 2), 1.0, (-0.24, 0.16)),
    ("us", (-181, 50, -129, 73), 0.33, (0.10, 0.90)),
    ("us", (-161, 18, -154, 23), 1.0, (0.30, 0.95)),
]
# id: (the continents, middle, box in degrees along the middle or None)
CONTINENTS = {
    "world": (None, None, None),
    "latam": (("South America", "Latin"), (-75, -12), (-118, -56.5, -29, 33)),
    "south_america": (("South America",), (-60, -20), (-84, -56.5, -29, 13)),
    "north_america": (("North America",), (-95, 45), (-168, 7, -52, 82)),
    "europe": (("Europe", "Near"), (15, 53), (-24, 35, 45, 71.5)),
    "africa": (("Africa",), (17, 2), (-26, -35, 58, 38)),
    "asia": (("Asia", "RU"), (90, 35), (24, -11, 148, 60)),
    "oceania": (("Oceania",), (150, -22), (112, -48, 180, 1)),
}
LATIN = "MX GT BZ HN SV NI CR PA CU DO HT PR JM BS TT".split()
NEAR = "TR CY".split()
# The territories that are on the maps besides the states.
TERRITORIES = "PR GL EH XK PS TW FK NC".split()
NAMES = {
    "TW": ("Taiwán", "Taiwan"), "CN": ("China", "China"),
    "FM": ("Micronesia", "Micronesia"), "SZ": ("Esuatini", "Eswatini"),
    "CZ": ("Chequia", "Czechia"), "US": ("Estados Unidos", "United States"),
    "CD": ("R. D. del Congo", "DR Congo"), "CG": ("Congo", "Congo"),
    "GM": ("Gambia", "Gambia"), "BS": ("Bahamas", "Bahamas"),
    "GF": ("Guayana Francesa", "French Guiana"),
}
# Pieces that belong with a country on every map.
JOINED = {"SOL": "SO", "CYN": "CY"}


def laea(lon0, lat0):
    """Lambert's azimuthal equal-area projection around a point."""
    f0 = math.radians(lat0)

    def to(lon, lat):
        l, f = math.radians(lon - lon0), math.radians(lat)
        c = 1 + math.sin(f0) * math.sin(f) + math.cos(f0) * math.cos(f) * math.cos(l)
        k = math.sqrt(2 / max(c, 1e-6))
        return (
            k * math.cos(f) * math.sin(l),
            k * (math.cos(f0) * math.sin(f) - math.sin(f0) * math.cos(f) * math.cos(l)),
        )

    return to


def equal_earth(lon, lat):
    a = (1.340264, -0.081106, 0.000893, 0.003796)
    t = math.asin(math.sqrt(3) / 2 * math.sin(math.radians(lat)))
    t2, t6 = t * t, t**6
    d = 9 * a[3] * t6 * t2 + 7 * a[2] * t6 + 3 * a[1] * t2 + a[0]
    x = 2 * math.sqrt(3) * math.radians(lon) * math.cos(t) / (3 * d)
    return x, t * (a[3] * t6 * t2 + a[2] * t6 + a[1] * t2 + a[0])


def rings_of(feature):
    shape = feature["geometry"]
    shapes = shape["coordinates"]
    if shape["type"] == "Polygon":
        shapes = [shapes]
    return [[(p[0], p[1]) for p in ring] for polygon in shapes for ring in polygon]


def area(ring):
    ends = zip(ring, ring[1:] + ring[:1])
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in ends)) / 2


def bounds(rings):
    xs = [p[0] for r in rings for p in r]
    ys = [p[1] for r in rings for p in r]
    return min(xs), min(ys), max(xs), max(ys)


def clipped(ring, box):
    """What of a ring is inside a box."""
    x0, y0, x1, y1 = box
    for axis, edge, sign in ((0, x0, 1), (0, x1, -1), (1, y0, 1), (1, y1, -1)):
        out = []
        for i, b in enumerate(ring):
            a = ring[i - 1]
            ina, inb = ((p[axis] - edge) * sign >= 0 for p in (a, b))
            if ina != inb:
                t = (edge - a[axis]) / (b[axis] - a[axis])
                cut = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
                cut[axis] = edge
                out.append(tuple(cut))
            if inb:
                out.append(b)
        ring = out
        if len(ring) < 3:
            return []
    return ring


def snapped(ring, step):
    out = []
    for x, y in ring:
        p = (round(x * 10000 / step), round(y * 10000 / step))
        if out and out[-1] == p:
            continue
        out.append(p)
    if len(out) > 1 and out[0] == out[-1]:
        out.pop()
    return out if len(out) > 2 else []


def written(path, regions, frames, step):
    """`regions`: code -> (iso, es, en, place of the name, rings), scaled."""
    lines = [f"=|{step}"]
    for f in frames:
        lines.append("#|" + " ".join(str(round(v * 10000)) for v in f))
    for code, (iso, es, en, at, rings) in sorted(regions.items()):
        lines.append(f"{code}|{iso}|{es}|{en}|{round(at[0] * 10000)} {round(at[1] * 10000)}")
        kept = [s for s in (snapped(r, step) for r in rings if area(r) > 2e-4) if s]
        if not kept:
            # The smallest ones are a dot: a square of three steps.
            x, y = (round(v * 10000 / step) for v in at)
            kept = [[(x - 1, y - 1), (x + 2, y - 1), (x + 2, y + 2), (x - 1, y + 2)]]
        for ring in kept:
            x, y, steps = 0, 0, []
            for px, py in ring:
                steps.append(f"{px - x} {py - y}")
                x, y = px, py
            lines.append(" ".join(steps))
    text = "\n".join(lines) + "\n"
    path.write_text(text, encoding="utf-8")
    print(f"{path.name}: {len(regions)} regions, {len(text) // 1024} KB")


def inside(p, box):
    return box[0] <= p[0] <= box[2] and box[1] <= p[1] <= box[3]


def middle(ring):
    x0, y0, x1, y1 = bounds([ring])
    return (x0 + x1) / 2, (y0 + y1) / 2


def best(ring):
    """The place of a ring with the most room for words, that are wide."""
    x0, y0, x1, y1 = bounds([ring])
    ends = [(a, b) for a, b in zip(ring, ring[1:] + ring[:1]) if a != b]
    found = (-1.0, middle(ring))
    for i in range(1, 24):
        for j in range(1, 24):
            x, y = x0 + (x1 - x0) * i / 24, y0 + (y1 - y0) * j / 24
            within, near = False, math.inf
            for a, b in ends:
                if (a[1] > y) != (b[1] > y):
                    within ^= x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
                dx, dy = (b[0] - a[0]) / 3, b[1] - a[1]
                px, py = (x - a[0]) / 3, y - a[1]
                t = max(0.0, min(1.0, (px * dx + py * dy) / (dx * dx + dy * dy)))
                near = min(near, math.hypot(px - t * dx, py - t * dy))
            if within and near > found[0]:
                found = (near, (x, y))
    return found[1]


def country(name, features, count, target):
    found = {}
    for f in features:
        p = f["properties"]
        iso = p["iso_3166_2"].split("-", 1)[1]
        if "~" in iso:
            continue
        if name == "pe" and p["name"] == "Lima Province":
            iso = "LMA"
        es = p["name_es"] if name in IN_ENGLISH else p["name"]
        code, es, en = FIXED.get((name, iso), (None, es, p["name"]))
        if name == "pe" and iso == "LMA":
            es = en = "Lima Metropolitana"
        rings = [
            r for r in rings_of(f)
            if not any(m == name and inside(middle(r), box) for m, *box in LEFT_OUT)
        ]
        assert (code or iso) not in found, (name, iso)
        found[code or iso] = [iso, es, en, None, rings]
    assert len(found) == count, (name, len(found))
    sets = [a for a in APART if a[0] == name]
    group = lambda r: next((i for i, a in enumerate(sets) if inside(middle(r), a[1])), None)
    main = [r for v in found.values() for r in v[4] if group(r) is None]
    x0, y0, x1, y1 = bounds(main)
    to = laea((x0 + x1) / 2, (y0 + y1) / 2)
    flat = [[to(*p) for p in r] for r in main]
    x0, y0, x1, y1 = bounds(flat)
    wide, tall = x1 - x0, y1 - y0
    moves, frames = [], []
    for i, (_, box, scale, (across, down)) in enumerate(sets):
        near = laea((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)
        own = [[near(*p) for p in r] for v in found.values() for r in v[4] if group(r) == i]
        a0, b0, a1, b1 = bounds(own)
        cx, cy = x0 + wide * across, y1 - tall * down
        w, h = (a1 - a0) * scale, (b1 - b0) * scale
        pad = max(wide, tall) * 0.015
        frames.append((cx - w / 2 - pad, cy - h / 2 - pad, cx + w / 2 + pad, cy + h / 2 + pad))
        ax, ay = (a0 + a1) / 2, (b0 + b1) / 2
        moves.append(
            lambda *p, near=near, s=scale, a=(ax, ay), c=(cx, cy): tuple(
                (v - m) * s + n for v, m, n in zip(near(*p), a, c)
            )
        )
    every = flat + [[(f[0], f[1]), (f[2], f[3])] for f in frames]
    x0, y0, x1, y1 = bounds(every)
    k = SIDE / max(x1 - x0, y1 - y0)
    fit = lambda p: ((p[0] - x0) * k, (p[1] - y0) * k)
    regions = {}
    for code, (iso, es, en, _, rings) in found.items():
        # The name goes with the largest piece.
        most = max(rings, key=area)
        place = to if group(most) is None else moves[group(most)]
        thin = most[:: max(1, len(most) // 300)]
        name_at = best([fit(place(*p)) for p in thin])
        out = []
        for r in rings:
            move = to if group(r) is None else moves[group(r)]
            out.append([fit(move(*p)) for p in r])
        regions[code] = (iso, es, en, name_at, out)
    frames = [(*fit(f[:2]), *fit(f[2:])) for f in frames]
    written(target / f"{name}.txt", regions, frames, 100)


def continent(name, features, target):
    kinds, centre, box = CONTINENTS[name]
    to = equal_earth if centre is None else laea(*centre)
    found = {}
    for f in features:
        p = f["properties"]
        iso2 = JOINED.get(p["ADM0_A3"], p["ISO_A2_EH"])
        if p["ADM0_A3"] in ("IOA", "ATC", "KAS", "IOT") or iso2 == "AQ":
            continue
        state = p["TYPE"] in ("Sovereign country", "Country", "Disputed", "Sovereignty")
        small = p["TYPE"] == "Dependency" or iso2 in "AW CW SX AX HK MO MF BL JE GG IM PF WF".split()
        if (small or not state) and iso2 not in TERRITORIES and p["ADM0_A3"] not in JOINED:
            continue
        rings = rings_of(f)
        at = (p["LABEL_X"], p["LABEL_Y"])
        parts = [(iso2, p["ISO_A3_EH"], p["CONTINENT"], at, rings)]
        if iso2 == "FR":
            guiana = [r for r in rings if inside(middle(r), (-56, 1, -50, 7))]
            assert guiana
            parts.append(("GF", "GUF", "South America", (-53.1, 3.9), guiana))
            rest = [r for r in rings if r not in guiana]
            parts[0] = (iso2, "FRA", "Europe", at, rest)
        for code, iso, where, at, rings in parts:
            wanted = kinds is None or where in kinds or code in kinds
            wanted = wanted or "Latin" in (kinds or ()) and code in LATIN
            wanted = wanted or "Near" in (kinds or ()) and code in NEAR
            if not wanted:
                continue
            es, en = NAMES.get(code, (p["NAME_ES"], p["NAME_EN"]))
            if code == "XK":
                iso = "XKX"
            if code in found:
                # A piece of a country already there, or the country of one.
                if p["ADM0_A3"] in JOINED:
                    found[code][4].extend(rings)
                    continue
                rings = rings + found[code][4]
            found[code] = [iso, es, en, at, rings]
    for iso2 in JOINED.values():
        assert kinds is not None or iso2 in found
    flat = {c: [[to(*p) for p in r] for r in v[4]] for c, v in found.items()}
    if box is None:
        frame = bounds([r for v in flat.values() for r in v])
    else:
        west, south, east, north = box
        lon, lat = centre
        frame = (to(west, lat)[0], to(lon, south)[1], to(east, lat)[0], to(lon, north)[1])
    x0, y0, x1, y1 = frame
    k = SIDE / max(x1 - x0, y1 - y0)
    fit = lambda p: ((p[0] - x0) * k, (p[1] - y0) * k)
    regions = {}
    for code, (iso, es, en, at, _) in found.items():
        rings = [clipped(r, frame) for r in flat[code]]
        rings = [[fit(p) for p in r] for r in rings if r]
        if not rings:
            continue
        place = to(*at)
        if inside(place, frame):
            place = fit(place)
        else:
            place = middle(max(rings, key=area))
        regions[code] = (iso, es, en, place, rings)
    written(target / f"{name}.txt", regions, [], 60 if name == "world" else 100)


def main():
    divisions, countries, target = sys.argv[1:]
    target = Path(target)
    with open(divisions, encoding="utf-8") as f:
        found = json.load(f)["features"]
    for name, (code, count) in COUNTRIES.items():
        own = [f for f in found if f["properties"]["adm0_a3"] == code]
        country(name, own, count, target)
    with open(countries, encoding="utf-8") as f:
        found = json.load(f)["features"]
    for name in CONTINENTS:
        continent(name, found, target)


main()
