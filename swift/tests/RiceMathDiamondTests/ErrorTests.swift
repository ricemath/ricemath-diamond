import XCTest
@testable import RiceMathDiamond

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        let a: [Double] = [0, 0]
        XCTAssertThrowsError(try Diamond.traceNorm(d: 17, a: a) as Double) { error in
            guard let e = error as? DiamondError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "d")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testOddLengthIsInvalidInput() {
        let a: [Float] = [0, 0, 0]
        XCTAssertThrowsError(try Diamond.traceNorm(d: 1, a: a) as Float) { error in
            XCTAssertEqual((error as? DiamondError)?.kind, .invalidInput)
            XCTAssertEqual((error as? DiamondError)?.field, "a")
        }
    }

    func testNegativeAndHugeSizesAreErrorsNotCrashes() {
        let a: [Double] = []
        XCTAssertThrowsError(try Diamond.hermitianEigenvalues(d: -1, a: a))
        XCTAssertThrowsError(try Diamond.choiOfUnitary(d: Int.max, u: a))
        XCTAssertThrowsError(try Diamond.paulitwirlProbe())
    }

    func testProcessGoesOnAfterAnError() throws {
        _ = try? Diamond.traceNorm(d: 17, a: [Double](repeating: 0, count: 2))
        let v: Double = try Diamond.traceNorm(d: 1, a: [2, 0])
        XCTAssertEqual(v, 2)
    }

    func testKindNamesAndVersion() {
        for kind in ErrorKind.allCases { XCTAssertFalse(Diamond.kindName(kind).isEmpty) }
        XCTAssertFalse(Diamond.version().isEmpty)
    }
}

extension Diamond {
    static func paulitwirlProbe() throws -> [Double] { try pauliTwirl(n: 99, j: []) }
}
