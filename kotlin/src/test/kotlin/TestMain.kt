import com.ricemath.diamond.kotlin.Bounds
import com.ricemath.diamond.kotlin.Diamond
import com.ricemath.diamond.kotlin.DiamondException
import com.ricemath.diamond.kotlin.ErrorKind
import java.nio.file.Files
import java.nio.file.Path
import java.util.Locale

/** Raised when a check of a test fails. */
class TestFailure(message: String) : RuntimeException(message)

private var checks = 0

private fun check(condition: Boolean, message: () -> String) {
    checks++
    if (!condition) {
        throw TestFailure(message())
    }
}

private val headerNames: List<String> by lazy {
    val text = Files.readString(Path.of("capi/include/ricemath_diamond.h"))
    Regex("^(?:int32_t|const char \\*)\\s?(rm_diamond_\\w+)\\(", RegexOption.MULTILINE)
        .findAll(text).map { it.groupValues[1] }.toList()
}

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercaseChar() } }
}

private fun notInPackage(): Map<String, String> =
    Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank()) { "not-in-this-package.tsv: bad line: $it" }
        cells[0] to cells[1]
    }

private fun hasForm(method: String, f32: Boolean): Boolean =
    Diamond::class.java.methods.any { m ->
        m.name == method && m.parameterTypes.any {
            if (f32) it == Float::class.javaPrimitiveType || it == FloatArray::class.java
            else it == Double::class.javaPrimitiveType || it == DoubleArray::class.java
        }
    }

private fun coverage() {
    val skip = notInPackage()
    check(headerNames.isNotEmpty()) { "the header scan found no function" }
    for (c in headerNames) {
        if (c in skip) continue
        val base = c.removePrefix("rm_diamond_")
        if (base == "version") {
            check(Diamond::class.java.methods.any { it.name == "version" }) { "$c has no Kotlin call version" }
            continue
        }
        val f32 = base.endsWith("_f32")
        val method = camel(if (f32) base.removeSuffix("_f32") else base)
        check(hasForm(method, f32)) { "$c has no Kotlin call $method and no line in kotlin/not-in-this-package.tsv" }
    }
    for (c in skip.keys) {
        check(c in headerNames) { "not-in-this-package.tsv names $c, which is not in the header" }
    }
    println("coverage: ${headerNames.size} header functions checked")
}

private fun errors() {
    try {
        Diamond.traceNorm(17, DoubleArray(2))
        check(false) { "dimension 17 was accepted" }
    } catch (e: DiamondException) {
        check(e.kind == ErrorKind.INVALID_INPUT) { "kind of dimension 17: ${e.kind}" }
        check(e.field == "d") { "field of dimension 17: ${e.field}" }
        check(e.reason.isNotEmpty()) { "the reason is empty" }
    }
    try {
        Diamond.traceNorm(-1, DoubleArray(2))
        check(false) { "a negative dimension was accepted" }
    } catch (e: DiamondException) {
        check(e.kind == ErrorKind.INVALID_INPUT && e.field == "d") { "negative dimension: $e" }
    }
    try {
        Diamond.traceNorm(1, FloatArray(3))
        check(false) { "an odd complex array was accepted" }
    } catch (e: DiamondException) {
        check(e.kind == ErrorKind.INVALID_INPUT && e.field == "a") { "odd array: $e" }
    }
    val v = Diamond.traceNorm(d = 1, a = doubleArrayOf(2.0, 0.0))
    check(Math.abs(v - 2.0) <= 1e-12) { "the call after the errors: $v" }
    check(Diamond.version().isNotEmpty()) { "the version is empty" }
    val b = Diamond.diamondBounds(dIn = 1, dOut = 1, j = doubleArrayOf(0.0, 0.0))
    check(b.lower <= b.upper) { "bounds order: $b" }
    println("errors: $checks checks")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->")) { "the page still says: in preparation" }
    for (word in listOf("## Install", "## Quick start", "## How to read an error", "## Release notes")) {
        check(text.contains(word)) { "the page has no $word" }
    }
    val skip = notInPackage()
    check(headerNames.isNotEmpty()) { "the header scan found no function" }
    val called = LinkedHashSet<String>()
    for (c in headerNames) {
        val base = c.removePrefix("rm_diamond_")
        if (c in skip) {
            check(text.contains(c)) { "the page does not name $c" }
        } else if (base != "version") {
            called.add(camel(base.removeSuffix("_f32")))
        }
    }
    for (name in called) {
        check(text.contains("| `$name` |")) { "the table of the page has no line for $name" }
    }
    println("page: ${called.size} functions in the table")
}

private fun one(v: Double) = doubleArrayOf(v)

private fun cut(a: DoubleArray, from: Int, to: Int) = a.copyOfRange(minOf(from, a.size), minOf(to, a.size))

private fun cut(a: FloatArray, from: Int, to: Int) = a.copyOfRange(minOf(from, a.size), minOf(to, a.size))

private fun widen(a: FloatArray) = DoubleArray(a.size) { a[it].toDouble() }

private fun w(v: Float) = doubleArrayOf(v.toDouble())

private fun bounds(b: Bounds<Double>) = doubleArrayOf(b.lower, b.upper)

private fun bounds32(b: Bounds<Float>) = doubleArrayOf(b.lower.toDouble(), b.upper.toDouble())

private val replayed = LinkedHashSet<String>()

private fun run64(fn: String, i: IntArray, a: DoubleArray): DoubleArray {
    val h = a.size / 2
    return when (fn) {
        "hermitian_eigenvalues" -> Diamond.hermitianEigenvalues(i[0], a)
        "hermitian_eigen" -> Diamond.hermitianEigen(i[0], a).values
        "psd_sqrt" -> Diamond.psdSqrt(i[0], a)
        "trace_norm" -> one(Diamond.traceNorm(i[0], a))
        "operator_norm" -> one(Diamond.operatorNorm(i[0], a))
        "helstrom_success" -> {
            val n = 1 + 2 * i[0] * i[0]
            one(Diamond.helstromSuccess(i[0], a[0], cut(a, 1, n), cut(a, n, a.size)))
        }
        "choi_from_kraus" -> Diamond.choiFromKraus(i[0], i[1], a)
        "choi_of_unitary" -> Diamond.choiOfUnitary(i[0], a)
        "choi_output_trace" -> Diamond.choiOutputTrace(i[0], i[1], a)
        "diamond_bounds" -> bounds(Diamond.diamondBounds(i[0], i[1], a))
        "diamond_distance_bounds" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            bounds(Diamond.diamondDistanceBounds(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "diamond_lower_at" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            one(Diamond.diamondLowerAt(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "diamond_lower_product" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            one(Diamond.diamondLowerProduct(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "unitary_discrimination_from_phases" -> one(Diamond.unitaryDiscriminationFromPhases(a[0], cut(a, 1, a.size)))
        "unitary_discrimination_qubit" -> one(Diamond.unitaryDiscriminationQubit(a[0], cut(a, 1, 9), cut(a, 9, a.size)))
        "unitary_diamond_from_phases" -> one(Diamond.unitaryDiamondFromPhases(a))
        "unitary_diamond_qubit" -> one(Diamond.unitaryDiamondQubit(cut(a, 0, 8), cut(a, 8, a.size)))
        "pauli_twirl" -> Diamond.pauliTwirl(i[0], a)
        "average_gate_fidelity" -> one(Diamond.averageGateFidelity(i[0], a))
        "pauli_diagonal_diamond" -> one(Diamond.pauliDiagonalDiamond(i[0], a))
        "pauli_channel_diamond" ->
            one(Diamond.pauliChannelDiamond(i[0], cut(a, 0, 1 shl (2 * i[0])), cut(a, 1 shl (2 * i[0]), a.size)))
        "qubit_ptm_diamond" -> one(Diamond.qubitPtmDiamond(cut(a, 0, h), cut(a, h, a.size)))
        "depolarizing_diamond" -> one(Diamond.depolarizingDiamond(i[0], a[0], a[1]))
        else -> throw TestFailure("no Kotlin call for fixture function $fn")
    }
}

private fun run32(fn: String, i: IntArray, a: FloatArray): DoubleArray {
    val h = a.size / 2
    return when (fn) {
        "hermitian_eigenvalues" -> widen(Diamond.hermitianEigenvalues(i[0], a))
        "hermitian_eigen" -> widen(Diamond.hermitianEigen(i[0], a).values)
        "psd_sqrt" -> widen(Diamond.psdSqrt(i[0], a))
        "trace_norm" -> w(Diamond.traceNorm(i[0], a))
        "operator_norm" -> w(Diamond.operatorNorm(i[0], a))
        "helstrom_success" -> {
            val n = 1 + 2 * i[0] * i[0]
            w(Diamond.helstromSuccess(i[0], a[0], cut(a, 1, n), cut(a, n, a.size)))
        }
        "choi_from_kraus" -> widen(Diamond.choiFromKraus(i[0], i[1], a))
        "choi_of_unitary" -> widen(Diamond.choiOfUnitary(i[0], a))
        "choi_output_trace" -> widen(Diamond.choiOutputTrace(i[0], i[1], a))
        "diamond_bounds" -> bounds32(Diamond.diamondBounds(i[0], i[1], a))
        "diamond_distance_bounds" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            bounds32(Diamond.diamondDistanceBounds(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "diamond_lower_at" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            w(Diamond.diamondLowerAt(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "diamond_lower_product" -> {
            val n = 2 * i[0] * i[1] * i[0] * i[1]
            w(Diamond.diamondLowerProduct(i[0], i[1], cut(a, 0, n), cut(a, n, a.size)))
        }
        "unitary_discrimination_from_phases" -> w(Diamond.unitaryDiscriminationFromPhases(a[0], cut(a, 1, a.size)))
        "unitary_discrimination_qubit" -> w(Diamond.unitaryDiscriminationQubit(a[0], cut(a, 1, 9), cut(a, 9, a.size)))
        "unitary_diamond_from_phases" -> w(Diamond.unitaryDiamondFromPhases(a))
        "unitary_diamond_qubit" -> w(Diamond.unitaryDiamondQubit(cut(a, 0, 8), cut(a, 8, a.size)))
        "pauli_twirl" -> widen(Diamond.pauliTwirl(i[0], a))
        "average_gate_fidelity" -> w(Diamond.averageGateFidelity(i[0], a))
        "pauli_diagonal_diamond" -> w(Diamond.pauliDiagonalDiamond(i[0], a))
        "pauli_channel_diamond" ->
            w(Diamond.pauliChannelDiamond(i[0], cut(a, 0, 1 shl (2 * i[0])), cut(a, 1 shl (2 * i[0]), a.size)))
        "qubit_ptm_diamond" -> w(Diamond.qubitPtmDiamond(cut(a, 0, h), cut(a, h, a.size)))
        "depolarizing_diamond" -> w(Diamond.depolarizingDiamond(i[0], a[0], a[1]))
        else -> throw TestFailure("no Kotlin call for fixture function $fn")
    }
}

private fun number(text: String): Double = when (text.lowercase(Locale.ROOT)) {
    "nan" -> Double.NaN
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun numbers(field: String): DoubleArray =
    if (field == "-") DoubleArray(0) else field.split(";").map { number(it) }.toDoubleArray()

private fun ints(field: String): IntArray = numbers(field).map { it.toInt() }.toIntArray()

private fun maxDiff(a: DoubleArray, b: DoubleArray): Double {
    if (a.size != b.size) return Double.POSITIVE_INFINITY
    var m = 0.0
    for (k in a.indices) {
        val d = Math.abs(a[k] - b[k])
        if (d > m) m = d
    }
    return m
}

private fun replay(file: String, f32: Boolean) {
    val dir = System.getProperty("ricemath.fixtures", "tests/fixtures")
    val lines = Files.readAllLines(Path.of(dir, file)).filter { !it.startsWith("#") && it.isNotEmpty() }
    val header = lines[0].split("\t")
    val eps = if (f32) Math.pow(2.0, -23.0) else Math.pow(2.0, -52.0)
    var rows = 0
    var errorRows = 0
    for (line in lines.drop(1)) {
        val r = line.split("\t")
        val fn = r[header.indexOf("function")]
        val at = "$file $fn ${r[header.indexOf("case")]} ${r[header.indexOf("args")]}"
        val want = r[header.indexOf("error")]
        val args = numbers(r[header.indexOf("args")])
        val iv = ints(r[header.indexOf("ints")])
        rows++
        replayed.add(fn)
        try {
            val y = if (f32) run32(fn, iv, FloatArray(args.size) { args[it].toFloat() }) else run64(fn, iv, args)
            check(want == "-") { "$at: expected error $want, got a value" }
            val unit = eps * r[header.indexOf("scale")].toDouble()
            val bound = r[header.indexOf("k")].toDouble() * unit
            val o = numbers(r[header.indexOf("o")])
            check(maxDiff(y, o) <= bound) { "$at: route O error ${maxDiff(y, o)} bound $bound" }
            val x = r[header.indexOf("x")]
            if (x != "-") {
                val xs = numbers(x)
                check(maxDiff(y, xs) <= bound + maxDiff(xs, o)) { "$at: route X error ${maxDiff(y, xs)}" }
            }
        } catch (e: DiamondException) {
            errorRows++
            val fine = if (want == "NoValue") e.kind == ErrorKind.NO_VALUE
            else want.startsWith("InvalidInput:") && e.kind == ErrorKind.INVALID_INPUT &&
                want == "InvalidInput:${e.field}"
            check(fine) { "$at: expected $want, got ${e.message}" }
        }
    }
    check(rows > 300) { "$file: too few rows: $rows" }
    println("$file: $rows rows, $errorRows error rows")
}

private fun replayAll() {
    replay("values.tsv", false)
    replay("values_f32.tsv", true)
    val skip = notInPackage()
    val names = headerNames.filter { it !in skip && it != "rm_diamond_version" }
        .map { it.removePrefix("rm_diamond_").removeSuffix("_f32") }.toSortedSet()
    for (n in names) {
        if (n !in replayed) println("no replay data: $n (the fixture files have no row for this function)")
    }
}

/**
 * Runs one test.
 *
 * @param args the test name: coverage, replay, errors or page
 */
fun main(args: Array<String>) {
    when (args.singleOrNull()) {
        "coverage" -> coverage()
        "replay" -> replayAll()
        "errors" -> errors()
        "page" -> page()
        else -> throw TestFailure("usage: TestMain coverage|replay|errors|page")
    }
    println("TestMain ${args[0]}: $checks checks, 0 failed")
}
