import com.ricemath.diamond.Diamond;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library at the same time and every result is right. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        AtomicInteger wrong = new AtomicInteger();
        AtomicInteger calls = new AtomicInteger();
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.length; t++) {
            final double value = t + 1;
            threads[t] = new Thread(() -> {
                for (int k = 0; k < 500; k++) {
                    double got = Diamond.traceNorm(2, new double[] {value, 0, 0, 0, 0, 0, value, 0});
                    double[] eig = Diamond.hermitianEigenvalues(2, new double[] {value, 0, 0, 0, 0, 0, value, 0});
                    calls.addAndGet(2);
                    if (Math.abs(got - 2 * value) > 1e-12 || Math.abs(eig[0] - value) > 1e-12) {
                        wrong.incrementAndGet();
                    }
                }
            });
            threads[t].start();
        }
        for (Thread t : threads) {
            t.join();
        }
        Check.ok(calls.get() == 4000, "calls: " + calls.get());
        Check.ok(wrong.get() == 0, "wrong results: " + wrong.get());
        Check.finish("ThreadTest");
    }
}
