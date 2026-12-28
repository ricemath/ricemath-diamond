import XCTest

final class CoverageTests: XCTestCase {
    /// Names of the functions of the C headers, read when the test runs.
    func headerFunctions() throws -> [String] {
        let header = try readText("capi/include/ricemath_diamond.h")
        let regex = try NSRegularExpression(pattern: #"(?m)^(?:int32_t|const char \*) ?(rm_diamond_\w+)\("#)
        let range = NSRange(header.startIndex..., in: header)
        return regex.matches(in: header, range: range).compactMap { m in
            Range(m.range(at: 1), in: header).map { String(header[$0]) }
        }
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathDiamond")
        var source = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: dir.path) where file.hasSuffix(".swift") {
            source += try String(contentsOf: dir.appendingPathComponent(file), encoding: .utf8)
        }
        let listed = try readText("swift/not-in-this-package.tsv").split(separator: "\n")
            .filter { !$0.hasPrefix("#") && !$0.isEmpty }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false) }
        for line in listed {
            XCTAssertEqual(line.count, 2, "a line of not-in-this-package.tsv needs a function and a reason")
            XCTAssertFalse(line.last?.isEmpty ?? true, "no reason for \(line[0])")
        }
        let reasons = Set(listed.map { String($0[0]) })
        for name in names {
            let called = source.contains(name + "(")
            XCTAssertTrue(called || reasons.contains(name), "function \(name) has no Swift call and no line in swift/not-in-this-package.tsv")
        }
        for name in reasons {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the headers")
        }
    }

    func testEveryHeaderFunctionIsOnThePage() throws {
        let page = try readText("swift/README.md")
        let listed = try readText("swift/not-in-this-package.tsv")
        for name in try headerFunctions() where !name.hasSuffix("_f32") {
            let base = name.dropFirst("rm_diamond_".count)
            let parts = base.split(separator: "_")
            let camel = parts[0] + parts.dropFirst().map { $0.capitalized }.joined()
            XCTAssertTrue(page.contains("`\(camel)`") || page.contains("`Diamond.\(camel)") || listed.contains(name) || ["error_kind", "error_kind_name", "version"].contains(String(base)),
                          "function \(name) is not on the page swift/README.md")
        }
    }
}
