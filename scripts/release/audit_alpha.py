"""Reconcile the two published alpha archives with the reviewed source SBOM."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import tarfile

VERSION = "0.1.0-alpha.1"
ARCHIVES = {
    "verilemma": "64bce11fd996a7d25a830fb6bd832d65d365d4dc71faba66025d1cb0749b4df4",
    "cargo-verilemma": "ec31942d8395a978e8f84cc5abae53607f61ab665ffa431656fefaae3eabbd1a",
}
SBOM = "b46cd119bf9c90c5a769e015c3593344165ddad6db07b34a7a1a4cd3488974d2"
LICENSES = {
    "MIT", "MIT OR Apache-2.0", "Apache-2.0 OR MIT", "MIT/Apache-2.0",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", "Unlicense OR MIT",
    "MIT OR Apache-2.0 OR LGPL-2.1-or-later", "(MIT OR Apache-2.0) AND Unicode-3.0",
}


def check_file(path, expected):
    if sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"unexpected digest for {path.name}")


def check_lock(lock, expected):
    for package in lock["package"]:
        if "source" in package:
            key = (package["name"], package["version"])
            if (package["source"] != "registry+https://github.com/rust-lang/crates.io-index"
                    or key not in expected or package["checksum"] != expected[key]):
                raise ValueError(f"unreviewed registry package {key}")


def audit(assets, packages, cache):
    import tomllib
    sbom = assets / f"verilemma-{VERSION}.cdx.json"
    check_file(sbom, SBOM)
    expected = {}
    for item in json.loads(sbom.read_bytes())["components"]:
        license_name = item["licenses"][0]["license"]["name"]
        if license_name not in LICENSES:
            raise ValueError(f"unreviewed license {license_name}")
        if item["bom-ref"].startswith("workspace:"):
            continue
        name, version = item["name"], item["version"]
        digest = item["hashes"][0]["content"]
        check_file(cache / f"{name}-{version}.crate", digest)
        expected[name, version] = digest
    print(f"Checked {len(expected)} dependency archives")
    expected["verilemma", VERSION] = ARCHIVES["verilemma"]
    license_text = (Path(__file__).resolve().parents[2] / "LICENSE").read_bytes()
    for name, digest in ARCHIVES.items():
        prefix = f"{name}-{VERSION}"
        path = packages / f"{prefix}.crate"
        check_file(path, digest)
        with tarfile.open(path) as archive:
            if archive.extractfile(prefix + "/LICENSE").read() != license_text:
                raise ValueError(f"unexpected license in {name}")
            check_lock(tomllib.loads(archive.extractfile(prefix + "/Cargo.lock").read().decode()),
                       expected)
        print(f"Checked {prefix}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("assets", "packages", "cache"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    audit(args.assets, args.packages, args.cache)
