import com.ricemath.diamond.Diamond;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    /** Functions with no Java method of their own, and the reason. */
    private static final Map<String, String> NOT_CALLABLE = Map.of(
            "rm_diamond_error_kind", "the kind is read into ErrorKind; no status code reaches the caller",
            "rm_diamond_error_kind_name", "the name of the kind is the name of the ErrorKind value");

    private CoverageTest() {
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    private static boolean hasForm(String method, boolean f32) {
        for (Method m : Diamond.class.getMethods()) {
            if (!m.getName().equals(method)) {
                continue;
            }
            for (Class<?> p : m.getParameterTypes()) {
                if (f32 ? p == float.class || p == float[].class : p == double.class || p == double[].class) {
                    return true;
                }
            }
        }
        return false;
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when the header or the page cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_diamond.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("^(?:int32_t|const char \\*)\\s?(rm_diamond_\\w+)\\(", Pattern.MULTILINE).matcher(header);
        int found = 0;
        while (m.find()) {
            found++;
            String c = m.group(1);
            String base = c.substring("rm_diamond_".length());
            boolean f32 = base.endsWith("_f32");
            String method = camel(f32 ? base.substring(0, base.length() - 4) : base);
            if ((base.endsWith("_ratio") || base.endsWith("_i64"))
                    && header.contains(c.substring(0, c.lastIndexOf('_')) + "(")) {
                Check.ok(readme.contains(c)
                        && readme.contains("The forms of this language come with its own task"),
                        c + " has no number-form reason in java/README.md");
            } else if (NOT_CALLABLE.containsKey(c)) {
                Check.ok(readme.contains(c), c + " has no named reason in java/README.md");
            } else if (c.equals("rm_diamond_version")) {
                Check.ok(hasMethod("version"), "no Java method version");
            } else {
                Check.ok(hasForm(method, f32), c + " has no Java method " + method + (f32 ? " with float arguments" : ""));
            }
        }
        Check.ok(found >= 70, "the header scan found only " + found + " functions");
        Check.finish("CoverageTest");
    }

    private static boolean hasMethod(String name) {
        for (Method m : Diamond.class.getMethods()) {
            if (m.getName().equals(name)) {
                return true;
            }
        }
        return false;
    }
}
