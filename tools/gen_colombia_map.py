#!/usr/bin/env python3
"""Writes assets/maps/colombia.txt from the first-level divisions of Natural
Earth (public domain), 1:10m:

    python3 -I tools/gen_colombia_map.py ne_10m_admin_1_states_provinces.geojson assets/maps/colombia.txt

The points are snapped to a grid of 0.005 degrees, the same for both sides of
a border, so no gap opens between neighbours. The codes are the ones of the
political and administrative division of DANE (DIVIPOLA). The islands keep all
their points.
"""

import json
import sys

CODES = {
    "ANT": ("05", "Antioquia"), "ATL": ("08", "Atlántico"),
    "BOL": ("13", "Bolívar"), "BOY": ("15", "Boyacá"),
    "CAL": ("17", "Caldas"), "CAQ": ("18", "Caquetá"),
    "CAU": ("19", "Cauca"), "CES": ("20", "Cesar"),
    "COR": ("23", "Córdoba"), "CUN": ("25", "Cundinamarca"),
    "CHO": ("27", "Chocó"), "HUI": ("41", "Huila"),
    "LAG": ("44", "La Guajira"), "MAG": ("47", "Magdalena"),
    "MET": ("50", "Meta"), "NAR": ("52", "Nariño"),
    "NSA": ("54", "Norte de Santander"), "QUI": ("63", "Quindío"),
    "RIS": ("66", "Risaralda"), "SAN": ("68", "Santander"),
    "SUC": ("70", "Sucre"), "TOL": ("73", "Tolima"),
    "VAC": ("76", "Valle del Cauca"), "ARA": ("81", "Arauca"),
    "CAS": ("85", "Casanare"), "PUT": ("86", "Putumayo"),
    "SAP": ("88", "San Andrés y Providencia"), "AMA": ("91", "Amazonas"),
    "GUA": ("94", "Guainía"), "GUV": ("95", "Guaviare"),
    "VAU": ("97", "Vaupés"), "VID": ("99", "Vichada"),
}
# In 1/10000 of a degree.
GRID = 50


def snapped(ring, step):
    out = []
    for x, y in ring:
        p = tuple(round(v * 10000 / step) * step for v in (x, y))
        if not out or out[-1] != p:
            out.append(p)
    if len(out) > 1 and out[0] == out[-1]:
        out.pop()
    return out if len(out) > 2 else []


def main():
    source, target = sys.argv[1:]
    with open(source, encoding="utf-8") as f:
        found = json.load(f)["features"]
    regions = {}
    for feature in found:
        p = feature["properties"]
        if p.get("adm0_a3") != "COL":
            continue
        iso = p["iso_3166_2"].removeprefix("CO-")
        if p["name"] == "Bogota":
            iso, (code, name) = "DC", ("11", "Bogotá D. C.")
        elif iso == "X01~":
            # Malpelo, of the municipality of Buenaventura.
            iso, (code, name) = "VAC", CODES["VAC"]
        else:
            code, name = CODES[iso]
        shape = feature["geometry"]
        shapes = shape["coordinates"]
        if shape["type"] == "Polygon":
            shapes = [shapes]
        region = regions.setdefault(code, [iso, name, None, []])
        if p["iso_3166_2"] != "CO-X01~":
            region[2] = [round(p[k] * 10000) for k in ("longitude", "latitude")]
        for polygon in shapes:
            for ring in polygon:
                region[3].append(snapped(ring, GRID if len(ring) > 40 else 1))
    assert len(regions) == 33, len(regions)
    lines = []
    for code, (iso, name, at, rings) in sorted(regions.items()):
        lines.append(f"{code}|{iso}|{name}|{at[0]} {at[1]}")
        for ring in filter(None, rings):
            x, y = 0, 0
            steps = []
            for px, py in ring:
                steps.append(f"{px - x} {py - y}")
                x, y = px, py
            lines.append(" ".join(steps))
    with open(target, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(sum(len(r) for v in regions.values() for r in v[3]), "points")


main()
