import java.util.ArrayList;
import java.util.List;

/** A tiny test helper: it collects failures and ends the program with a status. */
final class Check {
    private static final List<String> FAILURES = new ArrayList<>();
    private static int count;

    private Check() {
    }

    static void ok(boolean condition, String message) {
        count++;
        if (!condition) {
            FAILURES.add(message);
        }
    }

    static void close(double got, double want, double tolerance, String message) {
        ok(Math.abs(got - want) <= tolerance, message + ": got " + got + ", want " + want);
    }

    /** Prints the result and exits with status 1 when a check failed. */
    static void finish(String name) {
        for (String f : FAILURES) {
            System.err.println("FAIL " + name + ": " + f);
        }
        System.out.println(name + ": " + count + " checks, " + FAILURES.size() + " failed");
        if (!FAILURES.isEmpty()) {
            System.exit(1);
        }
    }
}
