"""Tests for scripts/gafpack.py device frames (spec 097, S97-15). Every test
builds into a temporary folder."""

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


if __name__ == "__main__":
    unittest.main()
