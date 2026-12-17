#!/usr/bin/env python3
"""Work around slvs 0.6.0's bindgen 0.64 failure on newer clang.

The crates.io slvs 0.6.0 build script runs bindgen 0.64, which silently drops
anonymous typedef structs (Slvs_Param, Slvs_hEntity, ...) with clang 18+,
breaking the downstream Rust wrapper. We commit the known-good pre-generated
bindings and make the build script copy them from the crate's include dir.

Run before cargo build/test/clippy in CI (idempotent; a no-op once patched).
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINDINGS = Path(__file__).resolve().parent / "patches" / "slvs_bindings.rs"
MARKER = "    // Generate bindings to library header\n"
REPLACEMENT = """    // OmniM build fix: bindgen 0.64 misses anonymous typedef structs with
    // clang 18+, so use the pre-generated bindings committed in this repo.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs");
    let src_bindings = libdir_path.join(PathBuf::from("include/slvs_bindings.rs"));
    std::fs::copy(&src_bindings, &out_path)
        .expect("Couldn't copy pre-generated bindings.");
}
"""


def find_slvs_sources() -> list[Path]:
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    return sorted(cargo_home.glob("registry/src/*/slvs-0.6.0"))


def main() -> int:
    dirs = find_slvs_sources()
    if not dirs:
        # Populate the registry without building; CI has the network.
        subprocess.run(["cargo", "fetch", "--locked", "--quiet"], cwd=ROOT, check=False)
        dirs = find_slvs_sources()
    if not dirs:
        print("slvs-0.6.0 source not found in cargo registry", file=sys.stderr)
        return 1
    if not BINDINGS.exists():
        print(f"missing pre-generated bindings at {BINDINGS}", file=sys.stderr)
        return 1
    for crate in dirs:
        build_rs = crate / "build.rs"
        text = build_rs.read_text(encoding="utf-8")
        if "include/slvs_bindings.rs" not in text:
            if MARKER not in text:
                print(f"cannot locate bindgen block in {build_rs}", file=sys.stderr)
                return 1
            idx = text.index(MARKER)
            build_rs.write_text(text[:idx] + REPLACEMENT, encoding="utf-8")
        include_dir = crate / "solvespace" / "include"
        include_dir.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(BINDINGS, include_dir / "slvs_bindings.rs")
        print(f"patched slvs 0.6.0 in {crate}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
