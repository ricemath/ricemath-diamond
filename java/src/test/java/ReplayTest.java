import com.ricemath.diamond.Bounds;
import com.ricemath.diamond.BoundsF32;
import com.ricemath.diamond.Diamond;
import com.ricemath.diamond.DiamondException;
import com.ricemath.diamond.ErrorKind;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Replays every row of the repository fixtures through the Java methods, in double and in float form. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double[] one(double v) {
        return new double[] {v};
    }

    private static double[] cut(double[] a, int from, int to) {
        return Arrays.copyOfRange(a, Math.min(from, a.length), Math.min(to, a.length));
    }

    private static float[] cut(float[] a, int from, int to) {
        return Arrays.copyOfRange(a, Math.min(from, a.length), Math.min(to, a.length));
    }

    private static double[] widen(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    private static double[] run64(String fn, int[] i, double[] a) {
        int h = a.length / 2;
        switch (fn) {
            case "hermitian_eigenvalues": return Diamond.hermitianEigenvalues(i[0], a);
            case "hermitian_eigen": return Diamond.hermitianEigen(i[0], a).values();
            case "psd_sqrt": return Diamond.psdSqrt(i[0], a);
            case "trace_norm": return one(Diamond.traceNorm(i[0], a));
            case "operator_norm": return one(Diamond.operatorNorm(i[0], a));
            case "helstrom_success": {
                int n = 1 + 2 * i[0] * i[0];
                return one(Diamond.helstromSuccess(i[0], a[0], cut(a, 1, n), cut(a, n, a.length)));
            }
            case "choi_from_kraus": return Diamond.choiFromKraus(i[0], i[1], a);
            case "choi_of_unitary": return Diamond.choiOfUnitary(i[0], a);
            case "choi_output_trace": return Diamond.choiOutputTrace(i[0], i[1], a);
            case "diamond_bounds": {
                Bounds b = Diamond.diamondBounds(i[0], i[1], a);
                return new double[] {b.lower(), b.upper()};
            }
            case "diamond_distance_bounds": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                Bounds b = Diamond.diamondDistanceBounds(i[0], i[1], cut(a, 0, n), cut(a, n, a.length));
                return new double[] {b.lower(), b.upper()};
            }
            case "diamond_lower_at": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                return one(Diamond.diamondLowerAt(i[0], i[1], cut(a, 0, n), cut(a, n, a.length)));
            }
            case "diamond_lower_product": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                return one(Diamond.diamondLowerProduct(i[0], i[1], cut(a, 0, n), cut(a, n, a.length)));
            }
            case "unitary_discrimination_from_phases":
                return one(Diamond.unitaryDiscriminationFromPhases(a[0], cut(a, 1, a.length)));
            case "unitary_discrimination_qubit":
                return one(Diamond.unitaryDiscriminationQubit(a[0], cut(a, 1, 9), cut(a, 9, a.length)));
            case "unitary_diamond_from_phases": return one(Diamond.unitaryDiamondFromPhases(a));
            case "unitary_diamond_qubit": return one(Diamond.unitaryDiamondQubit(cut(a, 0, 8), cut(a, 8, a.length)));
            case "pauli_twirl": return Diamond.pauliTwirl(i[0], a);
            case "average_gate_fidelity": return one(Diamond.averageGateFidelity(i[0], a));
            case "pauli_diagonal_diamond": return one(Diamond.pauliDiagonalDiamond(i[0], a));
            case "pauli_channel_diamond": return one(Diamond.pauliChannelDiamond(i[0], cut(a, 0, 1 << (2 * i[0])), cut(a, 1 << (2 * i[0]), a.length)));
            case "qubit_ptm_diamond": return one(Diamond.qubitPtmDiamond(cut(a, 0, h), cut(a, h, a.length)));
            case "depolarizing_diamond": return one(Diamond.depolarizingDiamond(i[0], a[0], a[1]));
            default: throw new IllegalStateException("no Java call for fixture function " + fn);
        }
    }

    private static double[] run32(String fn, int[] i, float[] a) {
        int h = a.length / 2;
        switch (fn) {
            case "hermitian_eigenvalues": return widen(Diamond.hermitianEigenvalues(i[0], a));
            case "hermitian_eigen": return widen(Diamond.hermitianEigen(i[0], a).values());
            case "psd_sqrt": return widen(Diamond.psdSqrt(i[0], a));
            case "trace_norm": return one(Diamond.traceNorm(i[0], a));
            case "operator_norm": return one(Diamond.operatorNorm(i[0], a));
            case "helstrom_success": {
                int n = 1 + 2 * i[0] * i[0];
                return one(Diamond.helstromSuccess(i[0], a[0], cut(a, 1, n), cut(a, n, a.length)));
            }
            case "choi_from_kraus": return widen(Diamond.choiFromKraus(i[0], i[1], a));
            case "choi_of_unitary": return widen(Diamond.choiOfUnitary(i[0], a));
            case "choi_output_trace": return widen(Diamond.choiOutputTrace(i[0], i[1], a));
            case "diamond_bounds": {
                BoundsF32 b = Diamond.diamondBounds(i[0], i[1], a);
                return new double[] {b.lower(), b.upper()};
            }
            case "diamond_distance_bounds": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                BoundsF32 b = Diamond.diamondDistanceBounds(i[0], i[1], cut(a, 0, n), cut(a, n, a.length));
                return new double[] {b.lower(), b.upper()};
            }
            case "diamond_lower_at": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                return one(Diamond.diamondLowerAt(i[0], i[1], cut(a, 0, n), cut(a, n, a.length)));
            }
            case "diamond_lower_product": {
                int n = 2 * i[0] * i[1] * i[0] * i[1];
                return one(Diamond.diamondLowerProduct(i[0], i[1], cut(a, 0, n), cut(a, n, a.length)));
            }
            case "unitary_discrimination_from_phases":
                return one(Diamond.unitaryDiscriminationFromPhases(a[0], cut(a, 1, a.length)));
            case "unitary_discrimination_qubit":
                return one(Diamond.unitaryDiscriminationQubit(a[0], cut(a, 1, 9), cut(a, 9, a.length)));
            case "unitary_diamond_from_phases": return one(Diamond.unitaryDiamondFromPhases(a));
            case "unitary_diamond_qubit": return one(Diamond.unitaryDiamondQubit(cut(a, 0, 8), cut(a, 8, a.length)));
            case "pauli_twirl": return widen(Diamond.pauliTwirl(i[0], a));
            case "average_gate_fidelity": return one(Diamond.averageGateFidelity(i[0], a));
            case "pauli_diagonal_diamond": return one(Diamond.pauliDiagonalDiamond(i[0], a));
            case "pauli_channel_diamond": return one(Diamond.pauliChannelDiamond(i[0], cut(a, 0, 1 << (2 * i[0])), cut(a, 1 << (2 * i[0]), a.length)));
            case "qubit_ptm_diamond": return one(Diamond.qubitPtmDiamond(cut(a, 0, h), cut(a, h, a.length)));
            case "depolarizing_diamond": return one(Diamond.depolarizingDiamond(i[0], a[0], a[1]));
            default: throw new IllegalStateException("no Java call for fixture function " + fn);
        }
    }

    private static double[] numbers(String field) {
        if (field.equals("-")) {
            return new double[0];
        }
        return Arrays.stream(field.split(";")).mapToDouble(ReplayTest::number).toArray();
    }

    private static double number(String text) {
        switch (text.toLowerCase(java.util.Locale.ROOT)) {
            case "nan": return Double.NaN;
            case "inf": case "+inf": case "infinity": return Double.POSITIVE_INFINITY;
            case "-inf": case "-infinity": return Double.NEGATIVE_INFINITY;
            default: return Double.parseDouble(text);
        }
    }

    private static int[] ints(String field) {
        return Arrays.stream(numbers(field)).mapToInt(d -> (int) d).toArray();
    }

    private static double maxDiff(double[] a, double[] b) {
        if (a.length != b.length) {
            return Double.POSITIVE_INFINITY;
        }
        double m = 0;
        for (int k = 0; k < a.length; k++) {
            double d = Math.abs(a[k] - b[k]);
            if (d > m) {
                m = d;
            }
        }
        return m;
    }

    private static void replay(String file, boolean f32) throws Exception {
        List<String> lines = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of(System.getProperty("ricemath.fixtures", "tests/fixtures"), file))) {
            if (!line.startsWith("#") && !line.isEmpty()) {
                lines.add(line);
            }
        }
        List<String> header = Arrays.asList(lines.get(0).split("\t", -1));
        double eps = f32 ? Math.pow(2, -23) : Math.pow(2, -52);
        int rows = 0;
        int errorRows = 0;
        for (String line : lines.subList(1, lines.size())) {
            String[] r = line.split("\t", -1);
            String fn = r[header.indexOf("function")];
            String at = file + " " + fn + " " + r[header.indexOf("case")] + " " + r[header.indexOf("args")];
            String want = r[header.indexOf("error")];
            double[] args = numbers(r[header.indexOf("args")]);
            int[] ints = ints(r[header.indexOf("ints")]);
            rows++;
            try {
                double[] y;
                if (f32) {
                    float[] a = new float[args.length];
                    for (int k = 0; k < a.length; k++) {
                        a[k] = (float) args[k];
                    }
                    y = run32(fn, ints, a);
                } else {
                    y = run64(fn, ints, args);
                }
                Check.ok(want.equals("-"), at + ": expected error " + want + ", got a value");
                if (want.equals("-")) {
                    double unit = eps * Double.parseDouble(r[header.indexOf("scale")]);
                    double bound = Double.parseDouble(r[header.indexOf("k")]) * unit;
                    double[] o = numbers(r[header.indexOf("o")]);
                    Check.ok(maxDiff(y, o) <= bound, at + ": route O error " + maxDiff(y, o) + " bound " + bound);
                    String x = r[header.indexOf("x")];
                    if (!x.equals("-")) {
                        double[] xs = numbers(x);
                        Check.ok(maxDiff(y, xs) <= bound + maxDiff(xs, o), at + ": route X error " + maxDiff(y, xs));
                    }
                }
            } catch (DiamondException e) {
                errorRows++;
                boolean fine = want.equals("NoValue") ? e.getKind() == ErrorKind.NO_VALUE
                        : want.startsWith("InvalidInput:") && e.getKind() == ErrorKind.INVALID_INPUT
                                && want.equals("InvalidInput:" + e.getField());
                Check.ok(fine, at + ": expected " + want + ", got " + e.getMessage());
            }
        }
        Check.ok(rows > 300, file + ": too few rows: " + rows);
        System.out.println(file + ": " + rows + " rows, " + errorRows + " error rows");
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a fixture file cannot be read
     */
    public static void main(String[] args) throws Exception {
        replay("values.tsv", false);
        replay("values_f32.tsv", true);
        Check.finish("ReplayTest");
    }
}
