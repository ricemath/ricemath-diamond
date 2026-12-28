import Foundation
import RiceMathDiamond

let a: [Double] = [3, 0, 0, 0, 0, 0, -4, 0]
print(String(format: "%.6f", try Diamond.traceNorm(d: 2, a: a)))
do {
    let bad: [Double] = [0, 0]
    let value: Double = try Diamond.traceNorm(d: 17, a: bad)
    print(value)
} catch let e as DiamondError {
    print("\(e.kind) \(e.field)")
}
