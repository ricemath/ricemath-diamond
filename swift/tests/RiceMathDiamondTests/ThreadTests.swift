import XCTest
@testable import RiceMathDiamond

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let a: [Double] = [3, 0, 0, 0, 0, 0, -4, 0]
        let results = ResultBox()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                let v = try? Diamond.traceNorm(d: 2, a: a) as Double
                results.add(v == 7)
            }
        }
        XCTAssertEqual(results.count, 800)
        XCTAssertEqual(results.good, 800)
    }
}

final class ResultBox: @unchecked Sendable {
    private let lock = NSLock()
    private var total = 0
    private var ok = 0
    func add(_ value: Bool) { lock.lock(); total += 1; if value { ok += 1 }; lock.unlock() }
    var count: Int { lock.lock(); defer { lock.unlock() }; return total }
    var good: Int { lock.lock(); defer { lock.unlock() }; return ok }
}
