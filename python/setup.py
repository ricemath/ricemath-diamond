# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the wheel as `pyrmdiamond/_lib/`."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-diamond-capi"


def library_name() -> str:
    """Name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_diamond_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_diamond_capi.dylib"
    return "libricemath_diamond_capi.so"


class BuildPyWithLibrary(build_py):
    """Run the cargo release build, then copy the C library into the build copy."""

    def run(self) -> None:
        """Build the Python files and add the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; it builds the C library of the wheel"
            raise RuntimeError(message)
        # The manifest of the repository root makes cargo build in the root's `target/`.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE]
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo build gave no {source}"
            raise RuntimeError(message)
        target = Path(self.build_lib) / "pyrmdiamond" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: no Python ABI, one C library per platform."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag, drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native part, so that no `-any` wheel is made."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
