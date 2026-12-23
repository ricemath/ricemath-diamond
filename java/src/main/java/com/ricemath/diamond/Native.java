package com.ricemath.diamond;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** The calls into the C library. Nothing here keeps memory after a call. */
@SuppressWarnings("restricted")
final class Native {
    /** The property that names the library file. */
    static final String PROPERTY = "ricemath.diamond.lib";
    /** The environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_DIAMOND_LIB";
    private static final String LIBRARY = "ricemath_diamond_capi";
    private static final long LIMIT = 1L << 20;
    private static final long DETAIL_BYTES = 208;
    private static final long FIELD_OFFSET = 48;
    private static final long REASON_OFFSET = 80;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {
    }

    /** Holds the library lookup, made once and on first use. */
    private static final class Lookup {
        static final SymbolLookup VALUE = open();
    }

    private static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static SymbolLookup open() {
        List<String> notes = new ArrayList<>();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            SymbolLookup found = tryPath(Path.of(property), notes);
            if (found != null) {
                return found;
            }
        }
        String variable = System.getenv(ENVIRONMENT);
        if (variable != null && !variable.isEmpty()) {
            SymbolLookup found = tryPath(Path.of(variable), notes);
            if (found != null) {
                return found;
            }
        }
        SymbolLookup packed = tryPacked(notes);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            notes.add("system library path: " + e.getMessage());
        }
        throw new UnsatisfiedLinkError(failure(
                platform(System.getProperty("os.name", ""), System.getProperty("os.arch", "")), notes));
    }

    /**
     * Builds the text of the error for a library that cannot be loaded.
     *
     * @param platform the platform folder name
     * @param notes the reasons of the failed tries
     * @return the message, which names the platform and the property
     */
    static String failure(String platform, List<String> notes) {
        return "cannot load the library " + fileName() + " for the platform " + platform
                + ". Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
                + " to the file " + fileName() + ". Tried: " + String.join("; ", notes);
    }

    private static SymbolLookup tryPath(Path path, List<String> notes) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException e) {
            notes.add(path + ": " + e.getMessage());
            return null;
        }
    }

    private static SymbolLookup tryPacked(List<String> notes) {
        return tryPacked(notes, System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
    }

    /**
     * Names the platform folder of the jar, for example linux-x86_64.
     *
     * @param osName the value of os.name
     * @param osArch the value of os.arch
     * @return the folder name, built from the raw values when they are not known
     */
    static String platform(String osName, String osArch) {
        String name = osName.toLowerCase(Locale.ROOT);
        String os = name.contains("win") ? "windows" : name.contains("mac") || name.contains("darwin") ? "macos"
                : name.contains("linux") ? "linux" : name.replace(' ', '-');
        String raw = osArch.toLowerCase(Locale.ROOT);
        String arch = raw.equals("amd64") || raw.equals("x86_64") ? "x86_64"
                : raw.equals("aarch64") || raw.equals("arm64") ? "aarch64" : raw;
        return os + "-" + arch;
    }

    /**
     * Loads the library that the jar holds for a platform.
     *
     * @param notes the list that receives the reason of a failure
     * @param osName the value of os.name
     * @param osArch the value of os.arch
     * @return the lookup, or null when the jar holds no library for the platform
     */
    static SymbolLookup tryPacked(List<String> notes, String osName, String osArch) {
        String platform = platform(osName, osArch);
        String resource = "/native/" + platform + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                notes.add("platform " + platform + ": the jar holds no " + resource.substring(1));
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-diamond");
            Path file = dir.resolve(fileName());
            dir.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
            Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
            return tryPath(file, notes);
        } catch (IOException e) {
            notes.add("jar: " + e.getMessage());
            return null;
        }
    }

    private static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemorySegment symbol = Lookup.VALUE.find(key).orElseThrow(
                    () -> new UnsatisfiedLinkError("the library " + fileName() + " has no function " + key));
            return LINKER.downcallHandle(symbol, descriptor);
        });
    }

    private static MemoryLayout layoutOf(Object argument) {
        if (argument instanceof Long) {
            return ValueLayout.JAVA_LONG;
        } else if (argument instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (argument instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (argument instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        }
        return ValueLayout.ADDRESS;
    }

    /**
     * Calls a C function and throws when its status is not zero.
     *
     * @param arena the arena of the call
     * @param name the C function
     * @param arguments the arguments without the error detail
     */
    static void call(Arena arena, String name, Object... arguments) {
        MemorySegment detail = arena.allocate(DETAIL_BYTES, 8);
        Object[] all = Arrays.copyOf(arguments, arguments.length + 1);
        all[arguments.length] = detail;
        MemoryLayout[] layouts = new MemoryLayout[all.length];
        for (int i = 0; i < all.length; i++) {
            layouts[i] = layoutOf(all[i]);
        }
        MethodHandle h = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        int status;
        try {
            status = (int) h.invokeWithArguments(all);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        if (status != 0) {
            throw error(status, detail);
        }
    }

    private static DiamondException error(int status, MemorySegment detail) {
        int kindNumber;
        try {
            MethodHandle h = handle("rm_diamond_error_kind",
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
            kindNumber = (int) h.invokeExact(status);
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        long[] counts = new long[3];
        for (int i = 0; i < 3; i++) {
            counts[i] = (set & (1 << i)) != 0 ? detail.get(ValueLayout.JAVA_LONG, 8 + 8L * i) : -1;
        }
        double[] values = {
            (set & 8) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 32) : Double.NaN,
            (set & 16) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 40) : Double.NaN,
        };
        String field = detail.asSlice(FIELD_OFFSET, 32).getString(0);
        String reason = detail.asSlice(REASON_OFFSET, 128).getString(0);
        int parameter = status >= 256 ? (status >> 8) - 1 : -1;
        return new DiamondException(ErrorKind.ofNumber(kindNumber), field, reason, parameter, counts, values);
    }

    /**
     * Returns the version text of the library.
     *
     * @return the version
     */
    static String version() {
        try {
            MethodHandle h = handle("rm_diamond_version", FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment text = (MemorySegment) h.invokeExact();
            return text.reinterpret(256).getString(0);
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static void check(String name, long value) {
        if (value < 0) {
            throw DiamondException.invalid(name, "must not be negative");
        }
    }

    static Long size(String name, long value) {
        check(name, value);
        return value;
    }

    static Long u32(String name, long value) {
        if (value < 0 || value > 0xFFFFFFFFL) {
            throw DiamondException.invalid(name, "must be from 0 to 4294967295");
        }
        return value;
    }

    static Long pairs(String name, int length) {
        if (length % 2 != 0) {
            throw DiamondException.invalid(name, "must hold pairs re, im: the length is odd");
        }
        return (long) (length / 2);
    }

    static long mul(long a, long b) {
        return Math.min(LIMIT, a * b);
    }

    static long pow(long base, long exponent) {
        long r = 1;
        for (long i = 0; i < exponent && r < LIMIT; i++) {
            r *= base;
        }
        return Math.min(LIMIT, r);
    }

    static MemorySegment alloc(Arena arena, long bytes) {
        return arena.allocate(Math.max(8, bytes), 8);
    }

    static MemorySegment in(Arena arena, double[] a) {
        MemorySegment s = alloc(arena, 8L * a.length);
        MemorySegment.copy(a, 0, s, ValueLayout.JAVA_DOUBLE, 0, a.length);
        return s;
    }

    static MemorySegment in(Arena arena, float[] a) {
        MemorySegment s = alloc(arena, 4L * a.length);
        MemorySegment.copy(a, 0, s, ValueLayout.JAVA_FLOAT, 0, a.length);
        return s;
    }

    static double[] readD(MemorySegment s, long count) {
        return s.asSlice(0, 8 * count).toArray(ValueLayout.JAVA_DOUBLE);
    }

    static float[] readF(MemorySegment s, long count) {
        return s.asSlice(0, 4 * count).toArray(ValueLayout.JAVA_FLOAT);
    }

    static long readU32(MemorySegment s) {
        return s.get(ValueLayout.JAVA_INT, 0) & 0xFFFFFFFFL;
    }
}
