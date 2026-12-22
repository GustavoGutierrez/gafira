"""Tests for scripts/gafpack.py: device frames (spec 097, S97-15) and
diagrams (spec 154). Every test builds into a temporary folder."""

import json
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "gafpack.py"
sys.path.insert(0, str(SCRIPT.parent))

import gafpack  # noqa: E402

DRAWING = (
    '<svg xmlns="http://www.w3.org/2000/svg" width="100" height="200" viewBox="0 0 100 200">'
    '<path fill-rule="evenodd" d="M0 0H100V200H0Z M10 20H90V180H10Z"/></svg>'
)


def device(drawing="phone.svg", **screen):
    box = {"x": 10, "y": 20, "width": 80, "height": 160, "radius": 8}
    box.update(screen)
    return {"schema": "gafira.device", "version": 1, "drawing": drawing, "screen": box}


class DeviceFrameTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.source = self.root / "src"
        (self.source / "frames").mkdir(parents=True)

    def stage(self, descriptor, name="phone"):
        (self.source / "frames" / f"{name}.svg").write_text(DRAWING, encoding="utf-8")
        (self.source / "frames" / f"{name}.json").write_text(json.dumps(descriptor), encoding="utf-8")

    def build(self, *extra, package_type="mixed"):
        out = self.root / "out.gafpack"
        if out.exists():
            out.unlink()
        args = [
            sys.executable, str(SCRIPT), "build", str(self.source), str(out),
            "--type", package_type, "--id", "com.test.devices",
            "--name-es", "Dispositivos", "--name-en", "Devices",
            "--description-es", "Un dispositivo de prueba.", "--description-en", "A test device.",
            "--author", "Test", "--license", "CC0-1.0", *extra,
        ]
        result = subprocess.run(args, capture_output=True, text=True)
        return result, out

    # S97-15: a device descriptor and its drawing become ONE frame item: the
    # descriptor as its definition, the drawing beside it as its preview,
    # and the package asks for the Gafira that reads devices.
    def test_s97_15_a_device_is_one_frame_item(self):
        self.stage(device())
        result, out = self.build()
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        with zipfile.ZipFile(out) as archive:
            manifest = json.loads(archive.read("manifest.json"))
            assets = manifest["assets"]
            self.assertEqual(len(assets), 1, assets)
            asset = assets[0]
            self.assertEqual((asset["type"], asset["placement"]), ("frame", "frames"))
            self.assertNotIn("file", asset)
            packed = json.loads(archive.read(asset["definition"]))
            self.assertEqual(packed["schema"], "gafira.device")
            drawing = asset["definition"].rsplit("/", 1)[0] + "/" + packed["drawing"]
            self.assertEqual(archive.read(drawing).decode(), DRAWING)
            self.assertEqual(asset["preview"], drawing)
            self.assertEqual(packed["screen"]["width"], 80)
            self.assertEqual(manifest["minGafiraVersion"], gafpack.DEVICE_MIN_GAFIRA)
        self.assertEqual(gafpack.check(out), [])

    # S97-15: a frames package takes devices too.
    def test_s97_15_a_frames_package_takes_devices(self):
        self.stage(device())
        result, out = self.build(package_type="frames")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        with zipfile.ZipFile(out) as archive:
            self.assertEqual(len(json.loads(archive.read("manifest.json"))["assets"]), 1)

    # S97-15: a device that Gafira would refuse is refused before writing.
    def test_s97_15_bad_devices_are_refused(self):
        for bad, why in (
            (device(drawing="none.svg"), "drawing"),
            (device(drawing="../phone.svg"), "unsafe"),
            (device(width=0), "screen"),
            (device(radius=50), "screen"),
            (device(x=30), "viewBox"),
            ({**device(), "version": 2}, "version"),
            ({**device(), "contentFit": "stretch"}, "contentFit"),
        ):
            with self.subTest(why=why):
                self.stage(bad)
                result, out = self.build()
                self.assertNotEqual(result.returncode, 0, why)
                self.assertFalse(out.exists(), why)
                self.assertIn(why, result.stderr)

    # S97-15: a package with devices cannot claim an older Gafira.
    def test_s97_15_devices_need_a_recent_gafira(self):
        self.stage(device())
        result, _ = self.build("--min-gafira", "1.7.0")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(gafpack.DEVICE_MIN_GAFIRA, result.stderr)
        result, out = self.build("--min-gafira", "2.0.0")
        self.assertEqual(result.returncode, 0, result.stderr)

    # S97-15: `check` reads the device descriptors of a package too.
    def test_s97_15_check_reads_devices(self):
        self.stage(device())
        result, out = self.build()
        self.assertEqual(result.returncode, 0, result.stderr)
        broken = self.root / "broken.gafpack"
        with zipfile.ZipFile(out) as source, zipfile.ZipFile(broken, "w") as target:
            manifest = json.loads(source.read("manifest.json"))
            definition = manifest["assets"][0]["definition"]
            for info in source.infolist():
                data = source.read(info)
                if info.filename == definition:
                    data = json.dumps(device(drawing=json.loads(data)["drawing"], x=50)).encode()
                if info.filename == "manifest.json":
                    manifest["minGafiraVersion"] = "1.0.0"
                    data = json.dumps(manifest).encode()
                target.writestr(info.filename, data)
        problems = gafpack.check(broken)
        self.assertTrue(any("viewBox" in p for p in problems), problems)
        self.assertTrue(any(gafpack.DEVICE_MIN_GAFIRA in p for p in problems), problems)

    def test_versions_compare_as_semver(self):
        older = gafpack.version_key
        self.assertLess(older("1.7.0"), older("1.8.0"))
        self.assertLess(older("1.8.0-beta.1"), older("1.8.0"))
        self.assertLess(older("0.1.0-beta.4"), older("1.8.0"))
        self.assertLess(older("1.8.0"), older("1.10.0"))


def diagram(**change):
    def node(ident, kind):
        placement = {"x": 0.0, "y": 0.0, "w": 100.0, "h": 50.0}
        return {"base": {"id": ident, "placement": placement}, "kind": kind, "children": []}

    end = {"at": [0.0, 0.0], "cap": "none", "attached": {"node": 1, "at": [1.0, 0.5]}}
    made = {
        "schema": "gafira.diagram", "version": 1, "group": "process", "name": {"es": "Uno", "en": "One"},
        "roots": [1, 2], "nodes": [node(1, {"type": "shape"}), node(2, {"type": "line", "start": end, "end": end})],
    }
    made.update(change)
    return made


class DiagramTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.source = self.root / "src"
        (self.source / "two").mkdir(parents=True)
        gafpack.Image.new("RGB", (80, 60), "white").save(self.source / "one.png")
        (self.source / "one.json").write_text(json.dumps(diagram()), encoding="utf-8")
        (self.source / "two" / "diagram.json").write_text(json.dumps(diagram()), encoding="utf-8")

    def build(self, *extra):
        out = self.root / "out.gafpack"
        args = [
            sys.executable, str(SCRIPT), "build", str(self.source), str(out),
            "--type", "diagrams", "--id", "com.test.diagrams",
            "--name-es", "Diagramas", "--name-en", "Diagrams",
            "--description-es", "Unos diagramas de prueba.", "--description-en", "Some test diagrams.",
            "--author", "Test", "--license", "CC0-1.0", *extra,
        ]
        return subprocess.run(args, capture_output=True, text=True), out

    # S154-07: a folder of saved diagrams becomes a 1.3 package.
    def test_s154_07_a_folder_of_diagrams(self):
        result, out = self.build()
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        with zipfile.ZipFile(out) as archive:
            manifest = json.loads(archive.read("manifest.json"))
            names = set(archive.namelist())
        self.assertEqual(manifest["formatVersion"], "1.3")
        self.assertEqual(manifest["minGafiraVersion"], gafpack.DIAGRAM_MIN_GAFIRA)
        self.assertEqual(manifest["categories"], ["diagrams"])
        one, two = manifest["assets"]
        self.assertEqual((one["id"], one["type"], one["name"]), ("one", "diagram", "Uno"))
        self.assertEqual(one["preview"], "assets/one/preview.png")
        self.assertEqual(two["definition"], "assets/two/diagram.json")
        self.assertTrue({one["definition"], one["preview"], two["definition"]} <= names)
        self.assertEqual(gafpack.check(out), [])
        result, _ = self.build("--min-gafira", "2.1.0")
        self.assertIn(gafpack.DIAGRAM_MIN_GAFIRA, result.stderr)

    # S154-06: what Gafira refuses is not packed.
    def test_s154_06_bad_diagrams_are_refused(self):
        self.assertIsNone(gafpack.diagram_problem(json.dumps(diagram()).encode()))
        image = {"base": {"id": 9}, "kind": {"type": "image"}}
        for bad in (
            diagram(schema="other"), diagram(version=2), diagram(group="other"), diagram(share=2),
            diagram(nodes=[]), diagram(roots=[7]), diagram(nodes=[*diagram()["nodes"], image]),
            diagram(roots=[2], nodes=diagram()["nodes"][1:]), diagram(nodes=diagram()["nodes"] * 2),
        ):
            self.assertIsNotNone(gafpack.diagram_problem(json.dumps(bad).encode()), bad)
        (self.source / "one.json").write_text(json.dumps(diagram(version=2)), encoding="utf-8")
        result, _ = self.build()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("one.json", result.stderr)

    # S154-07: an older manifest cannot hold diagrams.
    def test_s154_07_check_wants_format_1_3(self):
        _, out = self.build()
        old = self.root / "old.gafpack"
        with zipfile.ZipFile(out) as source, zipfile.ZipFile(old, "w") as target:
            for info in source.infolist():
                data = source.read(info)
                if info.filename == "manifest.json":
                    data = data.replace(b'"formatVersion": "1.3"', b'"formatVersion": "1.2"')
                target.writestr(info.filename, data)
        self.assertTrue(any("1.3" in p for p in gafpack.check(old)))


if __name__ == "__main__":
    unittest.main()
