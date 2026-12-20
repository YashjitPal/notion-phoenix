"""Reproduce the GPUI sources in vendor/gpui from the exact Cargo archive.
Local hooks are tracked in gpui.patch. Two new window modules live in the project.
"""
import argparse
import hashlib
import os
from pathlib import Path
import tarfile
import subprocess
import tempfile

EXPECTED = "92c8921628e3982138048a3f759d156040a440ca299c99977a8472e4c311035c"
DEST = Path(__file__).resolve().parents[1] / "vendor" / "gpui"


def sources(archive):
    if hashlib.sha256(archive.read_bytes()).hexdigest() != EXPECTED:
        raise ValueError(f"Unexpected GPUI archive {archive}")
    with tarfile.open(archive, "r:gz") as crate:
        for item in crate:
            path = Path(item.name).relative_to("gpui-0.3.0")
            if not item.isfile() or ".." in path.parts:
                continue
            if path.parts[0] not in {"src", "resources", "Cargo.toml", "README.md",
                                      "build.rs", "LICENSE-APACHE", ".cargo_vcs_info.json"}:
                continue
            data = crate.extractfile(item).read()
            if path.name == "Cargo.toml":
                data = data[:data.index(b"[[example]]")] + data[data.index(b"[dependencies.accesskit]"):]
            yield DEST / path, data


def patched_sources(archive):
    # Apply the checked-in diff only to a temporary copy of the verified crate.
    # Never patch the registry or modify an existing workspace file during a check.
    patch = Path(__file__).with_name("gpui.patch").read_bytes().replace(b"\r\n", b"\n")
    with tempfile.TemporaryDirectory() as tmp:
        for path, data in sources(archive):
            target = Path(tmp) / path.relative_to(DEST)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data.replace(b"\r\n", b"\n") if path.suffix == ".rs" else data)
        subprocess.run(["git", "apply", "--no-index", "--whitespace=error", "-"],
                       input=patch, cwd=tmp, check=True)
        for target in Path(tmp).rglob("*"):
            if target.is_file():
                yield DEST / target.relative_to(tmp), target.read_bytes()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--init", action="store_true", help="Create missing upstream files")
    args = parser.parse_args()
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry" / "cache"
    archive = args.archive or next(cache.glob("*/gpui-0.3.0.crate"), None)
    if not archive:
        parser.error("Pass --archive with the gpui 0.3.0 .crate from crates.io")
    for module in ["paint_group.rs", "content_zoom.rs"]:
        if not (DEST / "src" / "window" / module).is_file():
            raise ValueError(f"Missing GPUI extension {module}")
    for path, data in patched_sources(archive):
        if args.init and not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        if path.read_bytes().replace(b"\r\n", b"\n") != data.replace(b"\r\n", b"\n"):
            raise ValueError(f"Upstream mismatch in {path}")
    print("GPUI 0.3.0 verified against the original Cargo SHA-256 and gpui.patch")


if __name__ == "__main__":
    main()
