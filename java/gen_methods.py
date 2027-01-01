"""Write java/src/main/java/com/ricemath/diamond/Diamond.java from capi/include/ricemath_diamond.h.

Use: python3 -I java/gen_methods.py (from the repository root). Standard library only.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_diamond.h"
OUT = ROOT / "java/src/main/java/com/ricemath/diamond/Diamond.java"

# Output sizes (in entries) of the arrays that the C library fills, by function and output name.
SIZES = {
    ("hermitian_eigenvalues", "values"): "d",
    ("hermitian_eigen", "values"): "d",
    ("hermitian_eigen", "vectors"): "Native.mul(d, d)",
    ("psd_sqrt", "out"): "Native.mul(d, d)",
    (
        "choi_from_kraus",
        "out",
    ): "Native.mul(Native.mul(dIn, dOut), Native.mul(dIn, dOut))",
    ("choi_of_unitary", "out"): "Native.mul(Native.mul(d, d), Native.mul(d, d))",
    ("choi_output_trace", "out"): "Native.mul(dIn, dIn)",
    ("pauli_twirl", "out"): "Native.pow(4, n)",
    ("pauli_transfer_matrix", "out"): "Native.pow(16, n)",
    ("weyl_channel_choi", "out"): "Native.mul(Native.mul(d, d), Native.mul(d, d))",
}
EXCEPTIONS = {"rm_diamond_error_kind", "rm_diamond_error_kind_name"}


def camel(name: str) -> str:
    """Return lowerCamelCase of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def parse() -> dict[str, list[tuple[str, str]]]:
    """Return function name -> list of (C type, C name), without detail."""
    out = {}
    pattern = r"^(?:int32_t|const char \*) ?(rm_diamond_\w+)\((.*)\);$"
    for m in re.finditer(pattern, HEADER.read_text(), re.MULTILINE):
        if (
            m.group(1).endswith(("_ratio", "_i64"))
            and m.group(1).rsplit("_", 1)[0] + "(" in HEADER.read_text()
        ):
            continue  # The forms of this language come with its own task.
        params = []
        for p in m.group(2).split(", "):
            if p == "void":
                continue
            t, n = p.rsplit(" ", 1)
            if n in {"*detail", "*detail;"}:
                continue
            while n.startswith("*"):
                t, n = t + " *", n[1:]
            params.append((t.replace(" *", "*"), n))
        out[m.group(1)] = params
    return out


def _inputs(params: list[tuple[str, str]], base: str, tj: str) -> tuple:
    """Return the signature, docs, arguments and outputs of the input parameters."""
    sig, docs, args, outs = [], [], [], []
    i = 0
    while i < len(params):
        t, n = params[i]
        j = camel(n)
        has_len = i + 1 < len(params) and params[i + 1][1] == n + "_len"
        if t == "size_t" and not n.endswith("_len"):
            sig.append(f"int {j}")
            docs.append(
                f"@param {j} the size argument {n} of the C function; not negative"
            )
            args.append(f'Native.size("{n}", {j})')
        elif t == "uint32_t":
            sig.append(f"long {j}")
            docs.append(f"@param {j} the count {n}; from 0 to 4294967295")
            args.append(f'Native.u32("{n}", {j})')
        elif t in ("double", "float"):
            sig.append(f"{tj} {j}")
            docs.append(f"@param {j} the number {n}")
            args.append(j)
        elif t.startswith("const ") and has_len:
            sig.append(f"{tj}[] {j}")
            if "complex" in t:
                docs.append(
                    f"@param {j} complex numbers as pairs re, im in row-major order; "
                    "the length is even"
                )
                args.append(f"Native.in(arena, {j})")
                args.append(f'Native.pairs("{n}", {j}.length)')
            else:
                docs.append(f"@param {j} the real numbers {n}")
                args.append(f"Native.in(arena, {j})")
                args.append(f"(long) {j}.length")
            i += 1
        elif not t.startswith("const "):
            outs.append((t, n, j, SIZES.get((base, n)), has_len))
            if has_len:
                i += 1
        else:
            msg = f"unhandled parameter {t} {n}"
            raise SystemExit(msg)
        i += 1
    return sig, docs, args, outs


def _outputs(outs: list[tuple], tj: str, *, f32: bool) -> tuple:
    """Return the preparation lines, extra arguments, return type, doc and return line."""
    rd = "F" if f32 else "D"
    width = 4 if f32 else 8
    pre, args = [], []
    ret, ret_doc, body_ret = "", "", ""
    segs = []
    for t, _n, j, size, has_len in outs:
        seg = "seg" + j.capitalize()
        if t in ("rm_diamond_bounds*", "rm_diamond_bounds_f32*"):
            pre.append(f"MemorySegment {seg} = Native.alloc(arena, {2 * width});")
            args.append(seg)
            ret = "BoundsF32" if f32 else "Bounds"
            body_ret = (
                f"return new {ret}(Native.read{rd}({seg}, 2)[0], "
                f"Native.read{rd}({seg}, 2)[1]);"
            )
            ret_doc = "the lower and the upper bound"
        elif t == "uint32_t*":
            pre.append(f"MemorySegment {seg} = Native.alloc(arena, 4);")
            args.append(seg)
            ret, body_ret, ret_doc = (
                "long",
                f"return Native.readU32({seg});",
                "the count",
            )
        elif has_len:
            comp = "complex" in t
            pre.append(f"long {j}Len = {size};")
            pre.append(
                f"MemorySegment {seg} = Native.alloc(arena, {j}Len * {(2 if comp else 1) * width});"
            )
            args.append(seg)
            args.append(f"{j}Len")
            segs.append((j, seg, comp))
        else:
            pre.append(f"MemorySegment {seg} = Native.alloc(arena, {width});")
            args.append(seg)
            ret, body_ret, ret_doc = (
                tj,
                f"return Native.read{rd}({seg}, 1)[0];",
                "the result",
            )
    if segs:
        if len(segs) == 1:
            j, seg, comp = segs[0]
            ret = f"{tj}[]"
            n = f"{j}Len * 2" if comp else f"{j}Len"
            body_ret = f"return Native.read{rd}({seg}, {n});"
            ret_doc = "the result array" + (
                "; complex numbers as pairs re, im" if comp else ""
            )
        else:
            ret = "EigenF32" if f32 else "Eigen"
            body_ret = (
                f"return new {ret}(Native.read{rd}(segValues, valuesLen), "
                f"Native.read{rd}(segVectors, vectorsLen * 2));"
            )
            ret_doc = "the eigenvalues and the eigenvectors"
    return pre, args, ret, ret_doc, body_ret


def gen(name: str, params: list[tuple[str, str]], *, f32: bool) -> str:
    """Return the Java source of one method."""
    base = name[len("rm_diamond_") :]
    if f32:
        base = base[: -len("_f32")]
    jn = camel(base)
    tj = "float" if f32 else "double"
    sig, docs, args, outs = _inputs(params, base, tj)
    pre, out_args, ret, ret_doc, body_ret = _outputs(outs, tj, f32=f32)
    args += out_args
    # sizes must be checked before use
    checks = [
        f'Native.check("{p}", {camel(p)});'
        for p in [n for (t, n) in params if t == "size_t" and not n.endswith("_len")]
    ]
    words = base.replace("_", " ")
    bits = "32" if f32 else "64"
    lines = [
        "    /**",
        f"     * Calls the C function {name} ({bits}-bit floats): {words}.",
        "     *",
    ]
    lines += [f"     * {d}" for d in docs]
    lines += [
        f"     * @return {ret_doc}",
        "     * @throws DiamondException when the C library rejects the input",
        "     */",
    ]
    lines.append(f"    public static {ret} {jn}({', '.join(sig)}) {{")
    lines += [f"        {c}" for c in checks]
    lines.append("        try (Arena arena = Arena.ofConfined()) {")
    lines += [f"            {p}" for p in pre]
    call_args = ", ".join(args)
    lines.append(f'            Native.call(arena, "{name}", {call_args});')
    lines.append(f"            {body_ret}")
    lines.append("        }")
    lines.append("    }")
    return "\n".join(lines)


def main() -> None:
    """Write Diamond.java."""
    funcs = parse()
    methods = []
    for name, params in funcs.items():
        if name in EXCEPTIONS or name == "rm_diamond_version":
            continue
        methods.append(gen(name, params, f32=name.endswith("_f32")))
    head = """package com.ricemath.diamond;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;

/**
 * Quantum channel distances. Every method calls the C library once and keeps no memory \
after the call.
 * Each function has a form for {@code double} and a form for {@code float}. A complex array is a
 * {@code double[]} or {@code float[]} of pairs re, im; a matrix is row-major. The generated methods
 * are written by {@code java/gen_methods.py} from the C header.
 */
public final class Diamond {
    private Diamond() {
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

"""
    OUT.write_text(head + "\n\n".join(methods) + "\n}\n")
    print(f"{len(methods)} methods")


if __name__ == "__main__":
    main()
