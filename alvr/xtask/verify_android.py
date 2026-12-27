"""Check a finished AirFrameXR APK, including the actual Rust UI atlas and signature."""
import argparse
import os
from pathlib import Path
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(os.environ["ANDROID_HOME"]) / "build-tools" / "34.0.0"
TARGETS = {
    "quest": ("client_openxr", "airframexr.client", "com.oculus"),
    "pico": ("client_pico", "airframexr.client.pico", "com.picovr"),
}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def verify(target, apk):
    crate, package, vendor = TARGETS[target]
    versions = {
        tomllib.loads((ROOT / "alvr" / name / "Cargo.toml").read_text())["package"]["version"]
        for name, _, _ in TARGETS.values()
    }
    require(len(versions) == 1, "Quest and PICO package versions differ")
    version = versions.pop()
    cert = subprocess.check_output([TOOLS / "apksigner", "verify", "--print-certs", apk], text=True)
    expected = os.environ.get("EXPECTED_CERT_SHA256")
    if expected:
        require(f"Signer #1 certificate SHA-256 digest: {expected}" in cert.splitlines(),
                "Wrong Android signing certificate")
    metadata = subprocess.check_output([TOOLS / "aapt", "dump", "badging", apk], text=True)
    require(f"package: name='{package}'" in metadata, "Wrong application ID")
    require(f"versionName='{version}'" in metadata, "Wrong app version")
    require("launchable-activity: name='android.app.NativeActivity'" in metadata,
            "Missing NativeActivity")
    xml = subprocess.check_output(
        [TOOLS / "aapt", "dump", "xmltree", apk, "AndroidManifest.xml"], text=True)
    for entry in ("org.khronos.openxr.intent.category.IMMERSIVE_HMD",
                  "org.khronos.openxr.OpenXRRuntimeService", f"{vendor}.intent.category.VR",
                  "android.app.lib_name", f"alvr_{crate}"):
        require(f'"{entry}"' in xml, f"Missing manifest value {entry}")
    if target == "pico":
        require('"pvr.app.type"' in xml and '"vr"' in xml, "Missing PICO VR metadata")
    with zipfile.ZipFile(apk) as archive:
        require("lib/arm64-v8a/libopenxr_loader.so" in archive.namelist(), "Missing OpenXR loader")
        binary = archive.read(f"lib/arm64-v8a/libalvr_{crate}.so")
        for name, (_, _, other_vendor) in TARGETS.items():
            atlas = (ROOT / "alvr/graphics/resources" / f"{name}_lobby.rgba").read_bytes()
            require(len(atlas) == 420 * 414 * 4, f"Invalid {name} atlas")
            require((atlas in binary) == (name == target), f"Wrong {name} artwork in {apk}")
            if name != target:
                require(other_vendor not in xml, f"Unexpected {other_vendor} metadata")
    return version


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("headset", choices=TARGETS)
    parser.add_argument("apk", type=Path)
    args = parser.parse_args()
    print(verify(args.headset, args.apk))
