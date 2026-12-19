"""Generate a deterministic workspace-wide CycloneDX inventory from Cargo."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def inventory(metadata, lock):
    checksums = {(p["name"], p["version"], p["source"]): p["checksum"]
                 for p in lock["package"] if "source" in p}
    components, refs = [], {}
    for package in metadata["packages"]:
        name, version, source = (package[key] for key in ("name", "version", "source"))
        ref = f"pkg:cargo/{name}@{version}" if source else f"workspace:{name}@{version}"
        if ref in refs.values():
            raise ValueError("duplicate component")
        refs[package["id"]] = ref
        item = {"type": "library", "name": name, "version": version, "bom-ref": ref}
        if source:
            if source != "registry+https://github.com/rust-lang/crates.io-index":
                raise ValueError("unreviewed source")
            digest = checksums.pop((name, version, source))
            item.update(purl=ref, hashes=[{"alg": "SHA-256", "content": digest}])
        if package["license"]:
            item["licenses"] = [{"license": {"name": package["license"]}}]
        components.append(item)
    graph = [{"ref": refs[node["id"]],
              "dependsOn": sorted({refs[key] for key in node["dependencies"]})}
             for node in metadata["resolve"]["nodes"]]
    if checksums or {edge["ref"] for edge in graph} != set(refs.values()):
        raise ValueError("incomplete dependency graph")
    return {"bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
            "components": sorted(components, key=lambda c: c["bom-ref"]),
            "dependencies": sorted(graph, key=lambda e: e["ref"])}


if __name__ == "__main__":
    import tomllib
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--all-features"], cwd=ROOT)
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
    print(json.dumps(inventory(json.loads(metadata), lock), sort_keys=True, indent=2))
