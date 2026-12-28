import Foundation
import RiceMathDiamond

let a: [Double] = [3, 0, 0, 0, 0, 0, -4, 0]
print(String(format: "%.6f", try Diamond.traceNorm(d: 2, a: a)))
do {
    _ = try Diamond.traceNorm(d: 17, a: [0, 0])
} catch let e as DiamondError {
    print("\(e.kind) \(e.field)")
}
