#!/usr/bin/env python3
"""Acceptance checks for the canonical Knowledge Cairn Index seam lifecycle."""

from __future__ import annotations

import hashlib
import os
import shutil
import subprocess
import tempfile
import unittest
from dataclasses import dataclass
from pathlib import Path


REPOSITORY = Path(__file__).resolve().parents[3]
EXTENSION = REPOSITORY / "extensions" / "index"
PAYLOAD = EXTENSION / "payload"
ASSETS = EXTENSION / "assets"
TOOL_PAYLOAD = PAYLOAD / "tools" / "cairn-index"
WINDOWS = os.name == "nt"
BINARY_NAME = "cairn-index.exe" if WINDOWS else "cairn-index"


def package_version() -> str:
    for line in (TOOL_PAYLOAD / "Cargo.toml").read_text().splitlines():
        if line.startswith("version = "):
            return line.split('"', 2)[1]
    raise AssertionError("cairn-index package version is missing")


def append_user_gold(corpus: Path) -> None:
    corpus.write_text(
        corpus.read_text()
        + """

  - id: user-project-identity
    query: "project_identity"
    scope: code
    expected:
      - path: src/lib.rs
    k: 5
    tags: [exact-identifier, code]
"""
    )


@dataclass(frozen=True)
class Seam:
    path: str
    before: str
    after: str
    canonical: str


ROUTER_LINE = (
    "For repository inspection or task work, load "
    "`ai-context/methodology/index-extension.md` before a broad repository sweep."
)
INDEX_ROW = (
    "| `index-extension.md` | the installed Knowledge Cairn Index routing "
    "discipline and source-reading boundary |"
)
RELATED_LINE = (
    "After materializing or refreshing `../operational/task-digest.md`, run "
    "`.cairn/bin/cairn-index related --input "
    "ai-context/operational/task-digest.md` and treat its output only as candidate "
    "General or Situational sections; its no-write authority is defined in "
    "`index-extension.md`."
)
FINALIZATION_LINE = (
    "After durable promotion, Archive creation, and Operational reset, run "
    "`.cairn/bin/cairn-index update` and `.cairn/bin/cairn-index verify`; `update` "
    "rebuilds missing or incompatible derived state, and the Index authority "
    "boundary is defined in `index-extension.md`."
)


SEAMS = (
    Seam(
        "AGENTS.md",
        "- never bulk-load `ai-context/situational/` or `ai-context/archive/`.\n\n"
        "Then route by frame",
        "- never bulk-load `ai-context/situational/` or `ai-context/archive/`.\n\n"
        f"{ROUTER_LINE}\n\nThen route by frame",
        ROUTER_LINE,
    ),
    Seam(
        "ai-context/methodology/index.md",
        "| `task-lifecycle.md` | the four-phase task lifecycle and its chat gates |",
        "| `task-lifecycle.md` | the four-phase task lifecycle and its chat gates |\n"
        f"{INDEX_ROW}",
        INDEX_ROW,
    ),
    Seam(
        "ai-context/methodology/task-lifecycle.md",
        "`finalize` **applies** the digest to General and Situational in a single "
        "step, on the user's go; the gates at `finalize` are defined in "
        "`finalization.md`.",
        "`finalize` **applies** the digest to General and Situational in a single "
        "step, on the user's go; the gates at `finalize` are defined in "
        f"`finalization.md`.\n\n{RELATED_LINE}",
        RELATED_LINE,
    ),
    Seam(
        "ai-context/methodology/finalization.md",
        "8. **Recheck docs, stage, commit, and report.**",
        f"   {FINALIZATION_LINE}\n\n"
        "8. **Recheck docs, stage, commit, and report.**",
        FINALIZATION_LINE,
    ),
)


class AmbiguousSeam(RuntimeError):
    pass


def run(command: list[str], *, cwd: Path) -> str:
    completed = subprocess.run(
        command,
        cwd=cwd,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode != 0:
        rendered = " ".join(command)
        raise AssertionError(f"command failed ({rendered}):\n{completed.stdout}")
    return completed.stdout


def tree_fingerprint(root: Path) -> str:
    digest = hashlib.sha256()
    for path in sorted(item for item in root.rglob("*") if item.is_file()):
        digest.update(path.relative_to(root).as_posix().encode())
        digest.update(path.read_bytes())
    return digest.hexdigest()


def assert_contract_matches_readme() -> None:
    readme = (EXTENSION / "README.md").read_text().replace("\\`", "`")
    for seam in SEAMS:
        if seam.canonical not in readme:
            raise AssertionError(
                f"canonical seam text for {seam.path} drifted from extensions/index/README.md"
            )


def classify_install(target: Path) -> list[Seam]:
    pending = []
    for seam in SEAMS:
        text = (target / seam.path).read_text()
        if seam.after in text:
            continue
        if seam.before in text and seam.canonical not in text:
            pending.append(seam)
            continue
        raise AmbiguousSeam(f"cannot apply seam at {seam.path}")
    return pending


def classify_uninstall(target: Path) -> list[Seam]:
    pending = []
    for seam in reversed(SEAMS):
        text = (target / seam.path).read_text()
        if seam.after in text:
            pending.append(seam)
            continue
        if seam.canonical not in text:
            continue
        raise AmbiguousSeam(f"cannot heal seam at {seam.path}")
    return pending


def apply_install_seams(target: Path, seams: list[Seam]) -> None:
    for seam in seams:
        path = target / seam.path
        text = path.read_text()
        path.write_text(text.replace(seam.before, seam.after, 1))


def apply_uninstall_seams(target: Path, seams: list[Seam]) -> None:
    for seam in seams:
        path = target / seam.path
        text = path.read_text()
        path.write_text(text.replace(seam.after, seam.before, 1))


def assert_seams_once(target: Path) -> None:
    for seam in SEAMS:
        count = (target / seam.path).read_text().count(seam.canonical)
        if count != 1:
            raise AssertionError(
                f"expected one detect signature in {seam.path}, found {count}"
            )


def assert_footprint(target: Path) -> None:
    guide = target / "ai-context" / "methodology" / "index-extension.md"
    config = target / ".cairn" / "index.toml"
    corpus = target / ".cairn" / "eval" / "queries.yaml"
    ignore = target / ".cairn" / ".gitignore"
    binary = target / ".cairn" / "bin" / BINARY_NAME
    if not guide.is_file() or "# Knowledge Cairn Index" not in guide.read_text():
        raise AssertionError("installed guide signature is missing")
    if not config.is_file() or 'storage = ".cairn/index"' not in config.read_text():
        raise AssertionError("installed configuration signature is missing")
    if not corpus.is_file() or "schema_version: 1" not in corpus.read_text():
        raise AssertionError("installed evaluation corpus signature is missing")
    ignore_lines = ignore.read_text().splitlines()
    for entry in ("index/", "bin/"):
        if ignore_lines.count(entry) != 1:
            raise AssertionError(f"expected one {entry} ignore entry")
    if not binary.is_file():
        raise AssertionError("installed executable is missing")


def install(target: Path) -> None:
    assert_contract_matches_readme()
    pending = classify_install(target)

    guide = target / "ai-context" / "methodology" / "index-extension.md"
    if not guide.exists():
        shutil.copy2(
            PAYLOAD / "ai-context" / "methodology" / "index-extension.md", guide
        )

    cairn = target / ".cairn"
    (cairn / "eval").mkdir(parents=True, exist_ok=True)
    for relative in ("index.toml", "eval/queries.yaml"):
        destination = cairn / relative
        if not destination.exists():
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ASSETS / ".cairn" / relative, destination)

    ignore = cairn / ".gitignore"
    ignore_lines = ignore.read_text().splitlines() if ignore.exists() else []
    for entry in ("index/", "bin/"):
        if entry not in ignore_lines:
            ignore_lines.append(entry)
    ignore.write_text("\n".join(ignore_lines) + "\n")

    installed_binary = cairn / "bin" / BINARY_NAME
    installed_binary.parent.mkdir(parents=True, exist_ok=True)
    manifest = TOOL_PAYLOAD / "Cargo.toml"
    with tempfile.TemporaryDirectory(prefix="cairn-index-build-") as temporary:
        build_directory = Path(temporary)
        run(
            [
                "cargo",
                "build",
                "--manifest-path",
                str(manifest),
                "--locked",
                "--release",
                "--target-dir",
                str(build_directory),
            ],
            cwd=EXTENSION,
        )
        built_binary = build_directory / "release" / BINARY_NAME
        shutil.copy2(built_binary, installed_binary)

    apply_install_seams(target, pending)
    assert_seams_once(target)
    assert_footprint(target)


def installed_guide_matches(target: Path) -> bool:
    guide = target / "ai-context" / "methodology" / "index-extension.md"
    return guide.read_bytes() == (
        PAYLOAD / "ai-context" / "methodology" / "index-extension.md"
    ).read_bytes()


def uninstall(target: Path, *, retain_user_gold: bool) -> None:
    lock = target / ".cairn" / "index" / "write.lock"
    if lock.exists():
        raise AmbiguousSeam("an Index writer lock is present")
    pending = classify_uninstall(target)
    if not installed_guide_matches(target):
        raise AmbiguousSeam("extension-owned guidance has user changes")

    apply_uninstall_seams(target, pending)
    (target / "ai-context" / "methodology" / "index-extension.md").unlink()

    cairn = target / ".cairn"
    shutil.rmtree(cairn / "bin", ignore_errors=True)
    shutil.rmtree(cairn / "index", ignore_errors=True)
    if not retain_user_gold:
        (cairn / "eval" / "queries.yaml").unlink(missing_ok=True)
        (cairn / "eval").rmdir()
    (cairn / "index.toml").unlink(missing_ok=True)

    ignore = cairn / ".gitignore"
    remaining = [
        line for line in ignore.read_text().splitlines() if line not in {"index/", "bin/"}
    ]
    if remaining:
        ignore.write_text("\n".join(remaining) + "\n")
    else:
        ignore.unlink()
    try:
        cairn.rmdir()
    except OSError:
        pass


class ExtensionLifecycleAcceptance(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="cairn-index-lifecycle-")
        self.target = Path(self.temporary.name)
        shutil.copytree(REPOSITORY / "system", self.target, dirs_exist_ok=True)
        (self.target / "src").mkdir()
        (self.target / "src" / "lib.rs").write_text(
            "pub fn project_identity() -> &'static str { \"fixture\" }\n"
        )

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def assert_core_matches_pristine(self) -> None:
        for source in (REPOSITORY / "system").rglob("*"):
            if not source.is_file():
                continue
            relative = source.relative_to(REPOSITORY / "system")
            target = self.target / relative
            self.assertTrue(target.exists(), relative.as_posix())
            self.assertEqual(source.read_bytes(), target.read_bytes(), relative.as_posix())

    def test_install_repair_and_clean_uninstall(self) -> None:
        install(self.target)
        install(self.target)
        assert_seams_once(self.target)
        self.assertFalse((self.target / "tools" / "cairn-index").exists())

        installed_binary = self.target / ".cairn" / "bin" / BINARY_NAME
        version = run([str(installed_binary), "version"], cwd=self.target)
        self.assertIn(f"cairn-index {package_version()}", version)
        self.assertFalse((self.target / ".cairn" / "index").exists())
        related = run(
            [
                str(installed_binary),
                "related",
                "--input",
                "ai-context/operational/task-digest.md",
            ],
            cwd=self.target,
        )
        self.assertIn("refresh=built", related)
        shutil.rmtree(self.target / ".cairn" / "index")
        update = run([str(installed_binary), "--json", "update"], cwd=self.target)
        self.assertIn('"refresh":"rebuilt"', update)
        run([str(installed_binary), "verify"], cwd=self.target)
        run([str(installed_binary), "eval", "run"], cwd=self.target)

        config = self.target / ".cairn" / "index.toml"
        config.write_text(config.read_text() + "\n# user configuration survives repair\n")
        corpus = self.target / ".cairn" / "eval" / "queries.yaml"
        append_user_gold(corpus)
        ignore = self.target / ".cairn" / ".gitignore"
        ignore.write_text("user-tool/\nindex/\n")
        (self.target / ".cairn" / "bin" / BINARY_NAME).unlink()
        (self.target / "ai-context" / "methodology" / "index-extension.md").unlink()
        core_seam = SEAMS[3]
        lifecycle = self.target / core_seam.path
        lifecycle.write_text(lifecycle.read_text().replace(core_seam.after, core_seam.before, 1))

        install(self.target)
        self.assertIn("user configuration survives repair", config.read_text())
        self.assertIn("user-project-identity", corpus.read_text())
        self.assertIn("user-tool/", ignore.read_text())
        assert_seams_once(self.target)
        self.assertFalse((self.target / "tools" / "cairn-index").exists())

        lock = self.target / ".cairn" / "index" / "write.lock"
        lock.write_text("acceptance fixture\n")
        before_stop = tree_fingerprint(self.target)
        with self.assertRaises(AmbiguousSeam):
            uninstall(self.target, retain_user_gold=False)
        self.assertEqual(before_stop, tree_fingerprint(self.target))
        lock.unlink()

        uninstall(self.target, retain_user_gold=False)
        self.assert_core_matches_pristine()
        self.assertTrue((self.target / "src" / "lib.rs").exists())
        self.assertFalse((self.target / "tools" / "cairn-index").exists())
        self.assertEqual(
            (self.target / ".cairn" / ".gitignore").read_text(), "user-tool/\n"
        )
        self.assertEqual(
            sorted(path.name for path in (self.target / ".cairn").iterdir()),
            [".gitignore"],
        )

    def test_uninstall_can_retain_user_authored_gold(self) -> None:
        install(self.target)
        corpus = self.target / ".cairn" / "eval" / "queries.yaml"
        append_user_gold(corpus)
        binary = self.target / ".cairn" / "bin" / BINARY_NAME
        run([str(binary), "build"], cwd=self.target)
        evaluation = run([str(binary), "--json", "eval", "run"], cwd=self.target)
        self.assertIn('"queries":7', evaluation)

        uninstall(self.target, retain_user_gold=True)

        self.assertIn("user-project-identity", corpus.read_text())
        self.assert_core_matches_pristine()
        self.assertFalse((self.target / "tools" / "cairn-index").exists())
        self.assertFalse(
            (self.target / "ai-context" / "methodology" / "index-extension.md").exists()
        )

    def test_ambiguous_anchor_stops_before_writes(self) -> None:
        router = self.target / "AGENTS.md"
        router.write_text(router.read_text().replace("Then route by frame", "Route by frame"))
        before_stop = tree_fingerprint(self.target)

        with self.assertRaises(AmbiguousSeam):
            install(self.target)

        self.assertEqual(before_stop, tree_fingerprint(self.target))
        self.assertFalse((self.target / "tools").exists())
        self.assertFalse((self.target / ".cairn").exists())

if __name__ == "__main__":
    unittest.main(verbosity=2)
