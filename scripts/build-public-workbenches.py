"""Build the public workbench site from isolated committed source snapshots."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import html
import io
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OWNER = "https://github.com/giodl73-repo"
REPOSITORY = f"{OWNER}/CANON"
WORKBENCHES = {
    "canon": ("identity", "Identity and continuity"),
    "fauna": ("animal", "Animal records"),
    "flora": ("plant", "Plant records"),
    "genes": ("kinship", "Kinship and succession"),
    "rite": ("ritual", "Ritual and obligations"),
    "storm": ("hazard", "Weather and hazard records"),
}


def output(cwd, *command):
    return subprocess.check_output(command, cwd=cwd)


def command(cwd, *args):
    subprocess.run(args, cwd=cwd, check=True)


def snapshot(revision, name):
    spec = revision if name == "canon" else f"{revision}:projects/{name}"
    entries = []
    for line in output(ROOT, "git", "ls-tree", "-rz", spec).split(b"\0"):
        if not line:
            continue
        meta, path = line.split(b"\t", 1)
        mode, kind, oid = meta.decode().split()
        path = path.decode()
        if name == "canon" and path.startswith("projects/"):
            continue
        if kind != "blob" or mode not in ("100644", "100755"):
            raise ValueError(f"Unexpected source entry: {path}")
        entries.append((mode, oid, path))

    data = subprocess.run(
        ["git", "cat-file", "--batch"],
        cwd=ROOT,
        input=("\n".join(oid for _, oid, _ in entries) + "\n").encode(),
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    archive_bytes = io.BytesIO()
    offset = 0
    with zipfile.ZipFile(archive_bytes, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for mode, oid, path in entries:
            end = data.index(b"\n", offset)
            header_oid, kind, size = data[offset:end].decode().split()
            if header_oid != oid or kind != "blob":
                raise ValueError(f"Unexpected Git object for {path}")
            stop = end + 1 + int(size)
            member = zipfile.ZipInfo(path)
            member.compress_type = zipfile.ZIP_DEFLATED
            member.external_attr = int(mode, 8) << 16
            archive.writestr(member, data[end + 1:stop])
            offset = stop + 1
    if offset != len(data):
        raise ValueError("Git source records did not match the archive")
    return archive_bytes.getvalue()

def public_copy(source, dest, name, revision, source_zip, source_tree):
    dest.mkdir()
    for name_on_disk in ("pkg", "examples", "licenses", "rust"):
        shutil.copytree(source / name_on_disk, dest / name_on_disk)
    for name_on_disk in ("app.js", "worker.js", "style.css", "LICENSE", "dependencies.json"):
        shutil.copyfile(source / name_on_disk, dest / name_on_disk)
    (dest / "source.zip").write_bytes(source_zip)
    repo_path = "" if name == "canon" else f"/projects/{name}"
    repo_link = f"{REPOSITORY}/tree/{revision}{repo_path}"
    title = WORKBENCHES[name][1]
    page = (source / "index.html").read_text(encoding="utf-8")
    old_repo = f"{OWNER}/{name.upper()}"
    page = page.replace(old_repo + "/blob/main/", f"{REPOSITORY}/blob/{revision}{repo_path}/")
    page = page.replace(old_repo, repo_link)
    page = page.replace("PRIVATE WORKBENCH", "CANON WORKBENCH")
    page = page.replace("Private repository", "Source repository")
    page = page.replace("Build and private delivery guide", "Build guide")
    page = re.sub(
        r'(<section class="delivery">).*?(<nav )',
        r'\1<h2>Source and reproducibility</h2><p>Examples are synthetic. Validation runs locally in your browser.</p>\2',
        page,
        count=1,
        flags=re.S,
    )
    page = page.replace("<body><header>", '<body><p><a href="../">CANON workbenches</a></p><header>', 1)
    (dest / "index.html").write_text(page, encoding="utf-8")
    notices = (source / "licenses.html").read_text(encoding="utf-8")
    notices = notices.replace("This artifact and complete source remain private; ", "")
    # Public provenance uses the actual CANON revision and project tree.
    notices = re.sub(r'<a href="source-files\.json">[^<]+</a>', '<a href="build.json">Source provenance</a>', notices)
    (dest / "licenses.html").write_text(notices, encoding="utf-8")
    (dest / "BUILD.md").write_text(
        f"# {title}\n\nBuild instructions and the public Pages workflow are in the [canonical source]({repo_link}). "
        "The source ZIP preserves the standalone project files. Use Rust 1.95.0 and wasm-bindgen 0.2.127.\n",
        encoding="utf-8",
    )
    (dest / "SOURCE-SCOPE.md").write_text(
        f"# Public source scope\n\nThis workbench contains only files built from the [pinned public source]({repo_link}), "
        "synthetic examples, and dependency notices. Validation runs on the device. "
        "Existing private Actions artifacts are outside this release.\n",
        encoding="utf-8",
    )
    record = json.loads((source / "build.json").read_text(encoding="utf-8"))
    for key in ("full_git_archive", "repository", "source_zip_sha256", "source_files", "access", "commit"):
        record.pop(key, None)
    runtime_hashes = {
        path: hashlib.sha256((dest / path).read_bytes()).hexdigest()
        for path in record["runtime_files"]
    }
    wasm_hashes = [value for path, value in runtime_hashes.items() if path.endswith(".wasm")]
    if wasm_hashes != [record["wasm_sha256"]]:
        raise ValueError(f"Public {name} WASM differs from the qualified build")
    record.update(
        commit=revision,
        source_tree=source_tree,
        source_scope="Root files excluding projects/" if name == "canon" else f"projects/{name}",
        source=repo_link,
        access="Public Pages; local browser processing",
        source_zip_sha256=hashlib.sha256(source_zip).hexdigest(),
        runtime_sha256=runtime_hashes,
    )
    (dest / "build.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")


def build(revision, name, bindgen, site):
    family, _ = WORKBENCHES[name]
    source_zip = snapshot(revision, name)
    tree = revision + ("^{tree}" if name == "canon" else f":projects/{name}")
    source_tree = output(ROOT, "git", "rev-parse", tree).decode().strip()
    with tempfile.TemporaryDirectory(prefix=f"canon-{name}-") as directory:
        root = Path(directory)
        with zipfile.ZipFile(io.BytesIO(source_zip)) as archive:
            archive.extractall(root)
        command(root, "git", "init", "-q")
        command(root, "git", "-c", "core.autocrlf=false", "add", "-f", ".")
        command(root, "git", "-c", "user.name=CANON build", "-c", "user.email=build@example.invalid", "commit", "-qm", "Build committed source snapshot")
        scripts = root / "browser" / f"{family}-workbench"
        command(root, "python", str(scripts / "build-preview.py"), "--bindgen", str(bindgen))
        command(root, "python", str(scripts / "package-private.py"))
        packaged = root / "target" / f"{family}-release" / name.upper()
        public_copy(packaged, site / name, name, revision, source_zip, source_tree)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bindgen", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    site = args.output.resolve()
    site.mkdir(parents=True, exist_ok=False)
    revision = output(ROOT, "git", "rev-parse", "HEAD").decode().strip()
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        list(pool.map(lambda name: build(revision, name, args.bindgen.resolve(), site), WORKBENCHES))
    links = "".join(f'<li><a href="{name}/">{html.escape(title)}</a></li>' for name, (_, title) in WORKBENCHES.items())
    links += f'<li><a href="{REPOSITORY}/tree/{revision}/projects/porto">PORTO source</a></li>'
    (site / "index.html").write_text(
        '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
        '<title>CANON workbenches</title><style>body{font:1.1rem system-ui;max-width:46rem;margin:3rem auto;padding:0 1rem}li{margin:.65rem 0}</style>'
        f'<main><h1>CANON workbenches</h1><p>Inspect synthetic identity and domain records using local Rust validation.</p><ul>{links}</ul></main></html>',
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
