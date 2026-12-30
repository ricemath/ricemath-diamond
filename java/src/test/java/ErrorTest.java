import com.ricemath.diamond.Diamond;
import com.ricemath.diamond.DiamondException;
import com.ricemath.diamond.ErrorKind;

/** Input that the C library rejects gives a Java exception with the kind and the fields; the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        try {
            Diamond.traceNorm(17, new double[2]);
            Check.ok(false, "dimension 17 was accepted");
        } catch (DiamondException e) {
            Check.ok(e.getKind() == ErrorKind.INVALID_INPUT, "kind of dimension 17: " + e.getKind());
            Check.ok(e.getField().equals("d"), "field of dimension 17: " + e.getField());
            Check.ok(!e.getReason().isEmpty(), "the reason is empty");
        }
        try {
            Diamond.traceNorm(-1, new double[2]);
            Check.ok(false, "a negative dimension was accepted");
        } catch (DiamondException e) {
            Check.ok(e.getKind() == ErrorKind.INVALID_INPUT && e.getField().equals("d"), "negative dimension: " + e);
        }
        try {
            Diamond.traceNorm(1, new float[3]);
            Check.ok(false, "an odd complex array was accepted");
        } catch (DiamondException e) {
            Check.ok(e.getKind() == ErrorKind.INVALID_INPUT && e.getField().equals("a"), "odd array: " + e);
        }
        try {
            Diamond.hermitianEigenvalues(2, new double[2]);
            Check.ok(false, "a short matrix was accepted");
        } catch (DiamondException e) {
            Check.ok(e.getKind() == ErrorKind.INVALID_INPUT, "short matrix: " + e);
        }
        Check.close(Diamond.traceNorm(1, new double[] {2, 0}), 2.0, 1e-12, "the call after the errors");
        Check.ok(!Diamond.version().isEmpty(), "the version is empty");
        Check.finish("ErrorTest");
    }
}
