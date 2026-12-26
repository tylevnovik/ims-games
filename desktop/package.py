"""Build and verify a portable IMS Games client on Windows. Python 3.11+."""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TARGET = "x86_64-pc-windows-msvc"
NAME = "IMS-Games"
EXE = "ims-games.exe"
SNAPSHOT = "ims-data.zip"
BUILD = ROOT / "target" / "portable"


def output(*args: str) -> str:
    return subprocess.check_output(args, cwd=ROOT, encoding="utf-8").strip()


def build() -> Path:
    # Separate target to avoid changing the flags or cache used by cargo run.
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    rustup = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup"))
    paths = [(BUILD, "/build"), (ROOT, "/ims-games"), (cargo, "/cargo"), (rustup, "/rustup")]
    flags = [
        f"--remap-path-prefix={prefix}={dest}"
        for source, dest in paths
        for prefix in dict.fromkeys([str(source), source.as_posix()])
    ]
    env = dict(
        os.environ,
        CARGO_TARGET_DIR=str(BUILD),
        CARGO_INCREMENTAL="0",
        CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags),
    )
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "ims-games"],
        cwd=ROOT,
        env=env,
        check=True,
    )
    return BUILD / "release" / EXE


def dependencies() -> tuple[list[dict], Path]:
    meta = json.loads(
        output(
            "cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET
        )
    )
    tree = output(
        "cargo",
        "tree",
        "--locked",
        "--target",
        TARGET,
        "-e",
        "normal",
        "--prefix",
        "none",
        "--format",
        "{p}",
    )
    names = {tuple(line.split()[:2]) for line in tree.splitlines()}
    packages = [pkg for pkg in meta["packages"] if (pkg["name"], "v" + pkg["version"]) in names]
    if len(packages) != len(names):
        raise ValueError("Dependency inventory mismatch")
    kit = next(p for p in packages if p["name"] == "gpui-liquid-glass")
    renderer = next(p for p in packages if p["name"] == "gpui_renderer_d3d11")
    if not kit["source"].startswith("git+https://github.com/tylevnovik/gpui-liquid-glass?rev="):
        raise ValueError("Expected a pinned GPUI Liquid Glass revision")
    if kit["source"] != renderer["source"]:
        raise ValueError("Renderer and GPUI Liquid Glass revisions differ")
    deps = [p for p in packages if p["name"] != "ims-games"]
    return sorted(deps, key=lambda p: (p["name"], p["version"])), Path(kit["manifest_path"]).parent


def kit_tools(root: Path):
    # Reuse the notice and executable checks of the exact revision we ship.
    spec = importlib.util.spec_from_file_location("glass_package", root / "scripts/package.py")
    if spec is None or spec.loader is None:
        raise RuntimeError("GPUI Liquid Glass packaging helpers are unavailable")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def write_notices(folder: Path, entries: list[dict], kit, source: Path) -> None:
    licenses = folder / "licenses"
    licenses.mkdir()
    files = {
        "LICENSE-GLASS": "LICENSE",
        "NOTICE-GLASS": "NOTICE",
        "LICENSE-LUCIDE": "docs/LICENSE-LUCIDE",
        "LICENSE-GPUI": "vendor/gpui_renderer_d3d11/LICENSE-APACHE",
        "RENDERER.md": "vendor/gpui_renderer_d3d11/README.md",
    }
    for dest, src in files.items():
        shutil.copyfile(source / src, licenses / dest)
    sysroot = Path(output("rustc", "--print", "sysroot"))
    shutil.copyfile(
        sysroot / "share/doc/rust/COPYRIGHT-library.html", licenses / "COPYRIGHT-library.html"
    )
    text = kit.notices(entries).replace("GPUI Liquid Glass | Windows", "IMS Games | Windows", 1)
    for pkg in entries:
        if pkg["source"].startswith("git+"):
            repo, rev = pkg["source"][4:].split("#", 1)
            text = text.replace(
                f"https://crates.io/crates/{pkg['name']}/{pkg['version']}",
                f"{repo.split('?')[0]}/tree/{rev}",
            )
    (licenses / "THIRD-PARTY.txt").write_text(text, encoding="utf-8", newline="\n")
    name, data = kit.option_ext_source(entries)
    expected = next(
        p["checksum"]
        for p in tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
        if p["name"] == "option-ext"
    )
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError("option-ext source does not match this application lockfile")
    (folder / name).parent.mkdir(parents=True, exist_ok=True)
    (folder / name).write_bytes(data)


def run_client(exe: Path, *args: str | Path) -> None:
    # GUI-subsystem binaries must be waited for explicitly. Avoid a host setting
    # overriding the files being checked in this staging directory.
    env = os.environ.copy()
    env.pop("IMS_DATA", None)
    result = subprocess.run(
        [exe, *args],
        cwd=exe.parent,
        env=env,
        capture_output=True,
        creationflags=subprocess.CREATE_NO_WINDOW,
    )
    print(result.stdout.decode("utf-8", errors="replace"), end="")
    if result.returncode:
        raise RuntimeError(result.stderr.decode("utf-8", errors="replace"))


def make_bundle(dest: Path, data: Path | None) -> None:
    if sys.platform != "win32" or f"host: {TARGET}" not in output("rustc", "-vV"):
        raise SystemExit("Run with the Windows x64 MSVC toolchain.")
    if data is not None and not (data / "meta.json").is_file():
        raise SystemExit(
            "Expected the published JSON directory. Supply --data DIR or --online-only."
        )
    exe = build()
    entries, source = dependencies()
    kit = kit_tools(source)
    contents = kit.verify_executable(exe)
    if b"IMS_SUITE" in contents or b"WebView2Loader" in contents:
        raise ValueError("Unexpected test code or browser loader in portable build")
    dest.mkdir(parents=True, exist_ok=True)
    suffix = "" if data is not None else "-online"
    package = dest / f"{NAME}-windows-x64{suffix}.zip"
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        folder = Path(tmp) / NAME
        folder.mkdir()
        (folder / EXE).write_bytes(contents)
        shutil.copyfile(ROOT / "START-HERE.txt", folder / "START-HERE.txt")
        write_notices(folder, entries, kit, source)
        if data is not None:
            run_client(folder / EXE, "--data", data, "--pack", folder / SNAPSHOT)
            run_client(folder / EXE, "--check")
        else:
            run_client(folder / EXE, "--online", "--check")
        archive = Path(tmp) / package.name
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=8) as z:
            for file in sorted(folder.rglob("*")):
                if file.is_file():
                    # The indexed data is already compressed.
                    method = zipfile.ZIP_STORED if file.name == SNAPSHOT else zipfile.ZIP_DEFLATED
                    z.write(file, file.relative_to(tmp), compress_type=method)
        with zipfile.ZipFile(archive) as z:
            if z.testzip() is not None or z.read(f"{NAME}/{EXE}") != contents:
                raise ValueError("Archive verification failed")
        with archive.open("rb") as f:
            checksum = hashlib.file_digest(f, "sha256").hexdigest()
        archive.replace(package)
    package.with_suffix(".zip.sha256").write_text(
        f"{checksum}  {package.name}\n", encoding="ascii", newline="\n"
    )
    print(f"{package.name} | {len(entries)} dependencies | SHA-256 {checksum}")


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument(
        "--data",
        type=Path,
        default=ROOT.parent / "site/public/data",
        help="directory containing the public JSON export",
    )
    group.add_argument("--online-only", action="store_true", help="omit the offline snapshot")
    parser.add_argument("--output", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    make_bundle(args.output.resolve(), None if args.online_only else args.data.resolve())
