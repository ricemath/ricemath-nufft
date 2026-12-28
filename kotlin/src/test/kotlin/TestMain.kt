package com.ricemath.nufft.kotlin

import java.io.File
import kotlin.math.abs

/** Runs one test by name: coverage, replay, errors or page. A fault is an exception. */
fun main(args: Array<String>) {
    when (val name = args.firstOrNull() ?: error("usage: TestMain coverage|replay|errors|page")) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> error("unknown test: $name")
    }
}

private val HEADER_PATH = "capi/include/ricemath_nufft.h"
private val WRAPPER_PATH = "kotlin/src/main/kotlin/com/ricemath/nufft/kotlin/Nufft.kt"
private val TSV_PATH = "kotlin/not-in-this-package.tsv"
private val PAGE_PATH = "kotlin/README.md"

/** The names of the functions of a C header. */
private fun headerNames(header: String): List<String> =
    Regex("""int32_t (rm_nufft_\w+)\(""").findAll(header).map { it.groupValues[1] }.toList()

/** `nufft1_2d_u_f32` becomes `nufft12dU`. */
private fun camel(cName: String): String {
    var core = cName.removePrefix("rm_nufft_").removeSuffix("_f32")
    val parts = core.split("_")
    core = parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
    return core
}

/** Fails when a function of [header] has no call in [wrapper] and no line in [tsv]. Returns the number of functions. */
private fun checkCoverage(header: String, wrapper: String, tsv: List<String>): Int {
    val listed = tsv.filter { !it.startsWith("#") && it.isNotBlank() }.map { it.substringBefore('\t') }.toSet()
    val names = headerNames(header)
    check(names.isNotEmpty()) { "the header parse found no function" }
    for (c in names) {
        val called = wrapper.contains("JavaNufft.${camel(c)}(")
        check(called || c in listed) { "$c has no call in the wrapper and no line in $TSV_PATH" }
    }
    return names.size
}

private fun coverage() {
    val header = File(HEADER_PATH).readText()
    val wrapper = File(WRAPPER_PATH).readText()
    val tsv = File(TSV_PATH).readLines()
    val n = checkCoverage(header, wrapper, tsv)
    // A function that has no call and no line must fail, and the message must name it.
    val fake = header + "\nint32_t rm_nufft_zz_fake_function(void);\n"
    val message = try {
        checkCoverage(fake, wrapper, tsv)
        null
    } catch (e: IllegalStateException) {
        e.message
    }
    check(message != null && message.contains("rm_nufft_zz_fake_function")) { "a missing function was not named: $message" }
    println("coverage ok: $n functions")
}

// ---- replay ----

private class Row(val function: String, val args: List<String>, val value: DoubleArray, val scale: Double)

private fun nums(text: String): DoubleArray =
    if (text.isEmpty()) DoubleArray(0) else text.split(",").map { it.toDouble() }.toDoubleArray()

private fun floats(v: DoubleArray) = FloatArray(v.size) { v[it].toFloat() }
private fun widen(v: FloatArray) = DoubleArray(v.size) { v[it].toDouble() }
private fun shape(text: String) = nums(text).map { it.toLong() }.toLongArray()
private fun sign(text: String) = if (text == "1") Sign.PLUS else Sign.MINUS

private fun rows(function: String): List<Row> {
    val path = System.getProperty("ricemath.nufft.fixtures", "tests/fixtures/values.tsv")
    val out = File(path).readLines().filter { !it.startsWith("#") && !it.startsWith("function\t") }.mapNotNull { line ->
        val f = line.split("\t")
        if (f[0] == function) Row(f[0], f[1].split(";"), nums(f[3]), if (f[4].isEmpty()) 1.0 else f[4].toDouble()) else null
    }
    check(out.isNotEmpty()) { "no fixture rows for $function" }
    return out
}

private fun close(got: DoubleArray, expected: DoubleArray, tolerance: Double, what: String) {
    check(got.size == expected.size) { "$what: length ${got.size} instead of ${expected.size}" }
    for (i in got.indices) {
        check(abs(got[i] - expected[i]) <= tolerance) {
            "$what: item $i is ${got[i]}, expected ${expected[i]} within $tolerance"
        }
    }
}

private fun replay() {
    val replayed = mutableSetOf<String>()
    var count = 0
    for (prec in intArrayOf(64, 32)) {
        val eps = if (prec == 64) 1e-12 else 1e-5
        val fe = eps.toFloat()
        val suffix = if (prec == 32) "_f32" else ""
        for (r in rows("type1_1d")) {
            val p = nums(r.args[2]); val c = nums(r.args[3]); val n = r.args[1].toLong(); val s = sign(r.args[0])
            val got = if (prec == 64) Nufft.nufft1(p, c, n, s, eps)
            else widen(Nufft.nufft1(floats(p), floats(c), n, s, fe))
            close(got, r.value, 10 * eps * r.scale, "type1_1d f$prec")
            replayed += "rm_nufft_nufft1$suffix"; count++
        }
        for (r in rows("type2_1d")) {
            val p = nums(r.args[2]); val c = nums(r.args[3]); val s = sign(r.args[0])
            val got = if (prec == 64) Nufft.nufft2(p, c, s, eps) else widen(Nufft.nufft2(floats(p), floats(c), s, fe))
            close(got, r.value, 10 * eps * r.scale, "type2_1d f$prec")
            replayed += "rm_nufft_nufft2$suffix"; count++
        }
        for (d in 2..3) {
            for (type in 1..2) {
                for (r in rows("type${type}_${d}d")) {
                    val sh = shape(r.args[1]); val p = nums(r.args[2]); val c = nums(r.args[3]); val s = sign(r.args[0])
                    val got = if (prec == 64) when {
                        type == 1 && d == 2 -> Nufft.nufft12d(p, c, sh, s, eps)
                        type == 1 -> Nufft.nufft13d(p, c, sh, s, eps)
                        d == 2 -> Nufft.nufft22d(p, c, sh, s, eps)
                        else -> Nufft.nufft23d(p, c, sh, s, eps)
                    } else {
                        val fp = floats(p); val fc = floats(c)
                        widen(when {
                            type == 1 && d == 2 -> Nufft.nufft12d(fp, fc, sh, s, fe)
                            type == 1 -> Nufft.nufft13d(fp, fc, sh, s, fe)
                            d == 2 -> Nufft.nufft22d(fp, fc, sh, s, fe)
                            else -> Nufft.nufft23d(fp, fc, sh, s, fe)
                        })
                    }
                    close(got, r.value, 10 * eps * r.scale, "type${type}_${d}d f$prec")
                    replayed += "rm_nufft_nufft$type" + "_${d}d$suffix"; count++
                }
            }
        }
        for (d in 1..3) {
            for (r in rows("type3_${d}d")) {
                val t = nums(r.args[1]); val p = nums(r.args[2]); val c = nums(r.args[3]); val s = sign(r.args[0])
                val got = if (prec == 64) when (d) {
                    1 -> Nufft.nufft31d(p, c, t, s, eps)
                    2 -> Nufft.nufft32d(p, c, t, s, eps)
                    else -> Nufft.nufft33d(p, c, t, s, eps)
                } else {
                    val fp = floats(p); val fc = floats(c); val ft = floats(t)
                    widen(when (d) {
                        1 -> Nufft.nufft31d(fp, fc, ft, s, fe)
                        2 -> Nufft.nufft32d(fp, fc, ft, s, fe)
                        else -> Nufft.nufft33d(fp, fc, ft, s, fe)
                    })
                }
                close(got, r.value, 10 * eps * r.scale, "type3_${d}d f$prec")
                replayed += "rm_nufft_nufft3_${d}d$suffix"; count++
            }
        }
    }
    for (r in rows("type1_1d")) {
        val got = Nufft.nudft1Direct(nums(r.args[2]), nums(r.args[3]), r.args[1].toLong(), sign(r.args[0]))
        close(got, r.value, 10 * 1e-9 * r.scale, "nudft1Direct")
        replayed += "rm_nufft_nudft1_direct"; count++
    }
    for (r in rows("type2_1d")) {
        val got = Nufft.nudft2Direct(nums(r.args[2]), nums(r.args[3]), sign(r.args[0]))
        close(got, r.value, 10 * 1e-9 * r.scale, "nudft2Direct")
        replayed += "rm_nufft_nudft2_direct"; count++
    }
    for (r in rows("polar")) {
        val a = r.args.take(5).map { it.toDouble() }
        val pv = Nufft.polar(a[0], a[1], a[2], a[3], a[4])
        val got = doubleArrayOf(pv.amplitude, pv.amplitudeStdDev, pv.phase, pv.phaseStdDev)
        for (i in 0 until 4) {
            check(abs(got[i] - r.value[i]) <= 1e-14 * (1 + abs(r.value[i]))) { "polar item $i: ${got[i]} vs ${r.value[i]}" }
        }
        replayed += "rm_nufft_polar"; count++
    }
    for (r in rows("type1_1d_u")) {
        val n = r.args[0].toInt()
        val res = Nufft.nufft1U(nums(r.args[1]), nums(r.args[2]), nums(r.args[3]), nums(r.args[4]), n.toLong(), Sign.PLUS, 1e-12)
        check(res.values.size == 2 * n) { "values length ${res.values.size}" }
        close(res.variances, r.value, 10 * 1e-12 * r.scale, "type1_1d_u")
        replayed += "rm_nufft_nufft1_u"; count++
    }
    // A batch of two equal vectors gives two copies of the single result.
    val r0 = rows("type1_1d")[0]
    val p = nums(r0.args[2]); val c = nums(r0.args[3]); val n = r0.args[1].toLong()
    val got = Nufft.nufft1Batch(p, c + c, n, 2, Sign.MINUS, 1e-12, ModeOrder.RISING)
    val single = Nufft.nufft1(p, c, n, Sign.MINUS, 1e-12)
    close(got.copyOfRange(0, single.size), single, 100 * 1e-12 * r0.scale, "batch vector 0")
    close(got.copyOfRange(single.size, got.size), single, 100 * 1e-12 * r0.scale, "batch vector 1")
    replayed += "rm_nufft_nufft1_batch"; count++

    val all = headerNames(File(HEADER_PATH).readText())
    for (c in all.filter { it !in replayed }) {
        println("no replay data: $c: tests/fixtures/values.tsv has no row for it")
    }
    println("replay ok: $count fixture rows, ${replayed.size} of ${all.size} functions replayed")
}

// ---- errors ----

private fun errors() {
    val points = doubleArrayOf(0.0, Math.PI / 2)
    val strengths = doubleArrayOf(1.0, 0.0, 0.0, 1.0)
    val e = runCatching { Nufft.nufft1(points, strengths, 3, Sign.PLUS, 5.0) }.exceptionOrNull()
    check(e is NufftException) { "expected NufftException, got $e" }
    check(e.kind() == ErrorKind.INVALID_INPUT && e.argument() == "eps") { "bad eps: ${e.kind()} ${e.argument()}" }
    check(e.reason().isNotEmpty())
    val f = runCatching { Nufft.nufft1(floatArrayOf(0f, 1f), floatArrayOf(1f, 0f, 0f, 1f), 3, Sign.PLUS, 0.5f) }
    check(f.isSuccess || f.exceptionOrNull() is NufftException)
    val l = runCatching { Nufft.nufft1(points, doubleArrayOf(1.0, 0.0, 0.0), 3, Sign.PLUS, 1e-9) }.exceptionOrNull()
    check(l is NufftException) { "expected NufftException for a bad length, got $l" }
    check(l.kind() == ErrorKind.LENGTH || l.kind() == ErrorKind.INVALID_INPUT) { "bad length kind ${l.kind()}" }
    println("errors ok: ${e.kind()} ${e.argument()}; ${l.kind()} ${l.argument()}")
}

// ---- page ----

private fun page() {
    val text = File(PAGE_PATH).readText()
    check(!text.contains("<!-- package: in preparation -->")) { "the page still says: in preparation" }
    for (word in listOf("Maven Central", "Packagist", "NuGet")) {
        check(!text.contains(word)) { "the page names $word" }
    }
    for (heading in listOf("## Install", "## Example", "## Errors", "## Functions", "## Release notes")) {
        check(text.contains("\n$heading")) { "the page has no $heading" }
    }
    val tsv = File(TSV_PATH).readLines().filter { !it.startsWith("#") && it.isNotBlank() }.map { it.substringBefore('\t') }
    for (c in headerNames(File(HEADER_PATH).readText())) {
        val name = camel(c)
        check(Regex("`" + name + "\\b").containsMatchIn(text) || c in tsv) { "the page has no line for $c ($name)" }
    }
    println("page ok")
}
