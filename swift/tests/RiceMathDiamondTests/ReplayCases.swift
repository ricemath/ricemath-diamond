// Generated from one template for Double and Float; the same calls as java/src/test/java/ReplayTest.java.
import RiceMathDiamond

func run64(_ fn: String, _ i: [Int], _ a: [Double]) throws -> [Double]? {
    let h = a.count / 2
    func cut(_ from: Int, _ to: Int) -> [Double] { Array(a[min(from, a.count)..<min(to, a.count)]) }
    func w(_ x: [Double]) -> [Double] { x.map { Double($0) } }
    switch fn {
    case "hermitian_eigenvalues": return w(try Diamond.hermitianEigenvalues(d: i[0], a: a))
    case "hermitian_eigen": return w(try Diamond.hermitianEigen(d: i[0], a: a).values)
    case "psd_sqrt": return w(try Diamond.psdSqrt(d: i[0], a: a))
    case "trace_norm": return [Double(try Diamond.traceNorm(d: i[0], a: a))]
    case "operator_norm": return [Double(try Diamond.operatorNorm(d: i[0], a: a))]
    case "helstrom_success":
        let n = 1 + 2 * i[0] * i[0]
        return [Double(try Diamond.helstromSuccess(d: i[0], prior: a[0], rho: cut(1, n), sigma: cut(n, a.count)))]
    case "choi_from_kraus": return w(try Diamond.choiFromKraus(dIn: i[0], dOut: i[1], kraus: a))
    case "choi_of_unitary": return w(try Diamond.choiOfUnitary(d: i[0], u: a))
    case "choi_output_trace": return w(try Diamond.choiOutputTrace(dIn: i[0], dOut: i[1], j: a))
    case "diamond_bounds":
        let b = try Diamond.diamondBounds(dIn: i[0], dOut: i[1], j: a)
        return [Double(b.lower), Double(b.upper)]
    case "diamond_distance_bounds":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        let b = try Diamond.diamondDistanceBounds(dIn: i[0], dOut: i[1], j1: cut(0, n), j2: cut(n, a.count))
        return [Double(b.lower), Double(b.upper)]
    case "diamond_lower_at":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        return [Double(try Diamond.diamondLowerAt(dIn: i[0], dOut: i[1], j: cut(0, n), sigma: cut(n, a.count)))]
    case "diamond_lower_product":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        return [Double(try Diamond.diamondLowerProduct(dIn: i[0], dOut: i[1], j: cut(0, n), ket: cut(n, a.count)))]
    case "unitary_discrimination_from_phases":
        return [Double(try Diamond.unitaryDiscriminationFromPhases(prior: a[0], phases: cut(1, a.count)))]
    case "unitary_discrimination_qubit":
        return [Double(try Diamond.unitaryDiscriminationQubit(prior: a[0], u: cut(1, 9), v: cut(9, a.count)))]
    case "unitary_diamond_from_phases": return [Double(try Diamond.unitaryDiamondFromPhases(phases: a))]
    case "unitary_diamond_qubit": return [Double(try Diamond.unitaryDiamondQubit(u: cut(0, 8), v: cut(8, a.count)))]
    case "pauli_twirl": return w(try Diamond.pauliTwirl(n: i[0], j: a))
    case "average_gate_fidelity": return [Double(try Diamond.averageGateFidelity(d: i[0], j: a))]
    case "pauli_diagonal_diamond": return [Double(try Diamond.pauliDiagonalDiamond(n: i[0], c: a))]
    case "pauli_channel_diamond":
        let n = 1 << (2 * i[0])
        return [Double(try Diamond.pauliChannelDiamond(n: i[0], p: cut(0, n), q: cut(n, a.count)))]
    case "qubit_ptm_diamond": return [Double(try Diamond.qubitPtmDiamond(a: cut(0, h), b: cut(h, a.count)))]
    case "depolarizing_diamond": return [Double(try Diamond.depolarizingDiamond(d: i[0], p: a[0], q: a[1]))]
    default: return nil
    }
}

func run32(_ fn: String, _ i: [Int], _ a: [Float]) throws -> [Double]? {
    let h = a.count / 2
    func cut(_ from: Int, _ to: Int) -> [Float] { Array(a[min(from, a.count)..<min(to, a.count)]) }
    func w(_ x: [Float]) -> [Double] { x.map { Double($0) } }
    switch fn {
    case "hermitian_eigenvalues": return w(try Diamond.hermitianEigenvalues(d: i[0], a: a))
    case "hermitian_eigen": return w(try Diamond.hermitianEigen(d: i[0], a: a).values)
    case "psd_sqrt": return w(try Diamond.psdSqrt(d: i[0], a: a))
    case "trace_norm": return [Double(try Diamond.traceNorm(d: i[0], a: a))]
    case "operator_norm": return [Double(try Diamond.operatorNorm(d: i[0], a: a))]
    case "helstrom_success":
        let n = 1 + 2 * i[0] * i[0]
        return [Double(try Diamond.helstromSuccess(d: i[0], prior: a[0], rho: cut(1, n), sigma: cut(n, a.count)))]
    case "choi_from_kraus": return w(try Diamond.choiFromKraus(dIn: i[0], dOut: i[1], kraus: a))
    case "choi_of_unitary": return w(try Diamond.choiOfUnitary(d: i[0], u: a))
    case "choi_output_trace": return w(try Diamond.choiOutputTrace(dIn: i[0], dOut: i[1], j: a))
    case "diamond_bounds":
        let b = try Diamond.diamondBounds(dIn: i[0], dOut: i[1], j: a)
        return [Double(b.lower), Double(b.upper)]
    case "diamond_distance_bounds":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        let b = try Diamond.diamondDistanceBounds(dIn: i[0], dOut: i[1], j1: cut(0, n), j2: cut(n, a.count))
        return [Double(b.lower), Double(b.upper)]
    case "diamond_lower_at":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        return [Double(try Diamond.diamondLowerAt(dIn: i[0], dOut: i[1], j: cut(0, n), sigma: cut(n, a.count)))]
    case "diamond_lower_product":
        let n = 2 * i[0] * i[1] * i[0] * i[1]
        return [Double(try Diamond.diamondLowerProduct(dIn: i[0], dOut: i[1], j: cut(0, n), ket: cut(n, a.count)))]
    case "unitary_discrimination_from_phases":
        return [Double(try Diamond.unitaryDiscriminationFromPhases(prior: a[0], phases: cut(1, a.count)))]
    case "unitary_discrimination_qubit":
        return [Double(try Diamond.unitaryDiscriminationQubit(prior: a[0], u: cut(1, 9), v: cut(9, a.count)))]
    case "unitary_diamond_from_phases": return [Double(try Diamond.unitaryDiamondFromPhases(phases: a))]
    case "unitary_diamond_qubit": return [Double(try Diamond.unitaryDiamondQubit(u: cut(0, 8), v: cut(8, a.count)))]
    case "pauli_twirl": return w(try Diamond.pauliTwirl(n: i[0], j: a))
    case "average_gate_fidelity": return [Double(try Diamond.averageGateFidelity(d: i[0], j: a))]
    case "pauli_diagonal_diamond": return [Double(try Diamond.pauliDiagonalDiamond(n: i[0], c: a))]
    case "pauli_channel_diamond":
        let n = 1 << (2 * i[0])
        return [Double(try Diamond.pauliChannelDiamond(n: i[0], p: cut(0, n), q: cut(n, a.count)))]
    case "qubit_ptm_diamond": return [Double(try Diamond.qubitPtmDiamond(a: cut(0, h), b: cut(h, a.count)))]
    case "depolarizing_diamond": return [Double(try Diamond.depolarizingDiamond(d: i[0], p: a[0], q: a[1]))]
    default: return nil
    }
}
