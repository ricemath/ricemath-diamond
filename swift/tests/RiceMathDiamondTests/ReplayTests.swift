import XCTest
import RiceMathDiamond

/// Replays the rows of tests/fixtures through the Swift calls, in Double and in Float form,
/// with the tolerances of the Java replay test.
final class ReplayTests: XCTestCase {
    func numbers(_ field: String) -> [Double] {
        if field == "-" { return [] }
        return field.split(separator: ";", omittingEmptySubsequences: false).map { s in
            switch s.lowercased() {
            case "nan": return Double.nan
            case "inf", "+inf", "infinity": return Double.infinity
            case "-inf", "-infinity": return -Double.infinity
            default: return Double(s) ?? Double.nan
            }
        }
    }

    func maxDiff(_ a: [Double], _ b: [Double]) -> Double {
        if a.count != b.count { return .infinity }
        var m = 0.0
        for (x, y) in zip(a, b) {
            let d = abs(x - y)
            if d > m || d.isNaN { m = d }
        }
        return m
    }

    /// Returns the names of the functions that the file has rows for.
    func replay(_ file: String, f32: Bool) throws -> Set<String> {
        let lines = try readText("tests/fixtures/" + file).split(separator: "\n", omittingEmptySubsequences: true)
            .filter { !$0.hasPrefix("#") }
        let header = lines[0].split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        func col(_ r: [String], _ name: String) -> String { r[header.firstIndex(of: name)!] }
        let eps = f32 ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var rows = 0
        var errorRows = 0
        var seen = Set<String>()
        for line in lines.dropFirst() {
            let r = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let fn = col(r, "function")
            let at = "\(file) \(fn) \(col(r, "case")) \(col(r, "args"))"
            let want = col(r, "error")
            let args = numbers(col(r, "args"))
            let ints = numbers(col(r, "ints")).map { Int($0) }
            rows += 1
            seen.insert(fn)
            do {
                let y: [Double]?
                if f32 { y = try run32(fn, ints, args.map { Float($0) }) } else { y = try run64(fn, ints, args) }
                guard let y else { XCTFail("\(at): no Swift call for fixture function \(fn)"); continue }
                XCTAssertEqual(want, "-", "\(at): expected error \(want), got a value")
                if want == "-" {
                    let bound = Double(col(r, "k"))! * eps * Double(col(r, "scale"))!
                    let o = numbers(col(r, "o"))
                    XCTAssertTrue(maxDiff(y, o) <= bound, "\(at): route O error \(maxDiff(y, o)) bound \(bound)")
                    let x = col(r, "x")
                    if x != "-" {
                        let xs = numbers(x)
                        XCTAssertTrue(maxDiff(y, xs) <= bound + maxDiff(xs, o), "\(at): route X error \(maxDiff(y, xs))")
                    }
                }
            } catch let e as DiamondError {
                errorRows += 1
                let fine: Bool
                if want == "NoValue" { fine = e.kind == .noValue }
                else { fine = want.hasPrefix("InvalidInput:") && e.kind == .invalidInput && want == "InvalidInput:" + e.field }
                XCTAssertTrue(fine, "\(at): expected \(want), got \(e)")
            }
        }
        XCTAssertGreaterThan(rows, 300, "\(file): too few rows")
        print("\(file): \(rows) rows, \(errorRows) error rows")
        return seen
    }

    func testReplayDouble() throws { _ = try replay("values.tsv", f32: false) }
    func testReplayFloat() throws { _ = try replay("values_f32.tsv", f32: true) }

    /// A function with no replay data is named here with the reason. It is not a failure.
    func testFunctionsWithNoReplayData() throws {
        let seen = try replay("values.tsv", f32: false)
        let header = try readText("capi/include/ricemath_diamond.h")
        let regex = try NSRegularExpression(pattern: #"(?m)^int32_t rm_diamond_(\w+)\("#)
        let all = regex.matches(in: header, range: NSRange(header.startIndex..., in: header)).compactMap { m in
            Range(m.range(at: 1), in: header).map { String(header[$0]) }
        }.filter { !$0.hasSuffix("_f32") && $0 != "error_kind" }
        for name in all where !seen.contains(name) {
            print("no replay data for \(name): the fixture files have no row for this function")
        }
    }
}
