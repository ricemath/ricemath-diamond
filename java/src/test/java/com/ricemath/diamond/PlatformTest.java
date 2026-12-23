package com.ricemath.diamond;

import java.util.ArrayList;
import java.util.List;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class PlatformTest {
    private PlatformTest() {
    }

    private static void require(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        require("linux-x86_64".equals(Native.platform("Linux", "amd64")), "linux amd64");
        require("macos-aarch64".equals(Native.platform("Mac OS X", "aarch64")), "macos aarch64");
        require("macos-x86_64".equals(Native.platform("Darwin", "x86_64")), "Darwin x86_64");
        require("macos-aarch64".equals(Native.platform("Darwin", "arm64")), "Darwin arm64");
        require("windows-x86_64".equals(Native.platform("Windows 11", "amd64")), "windows amd64");
        List<String> notes = new ArrayList<>();
        require(Native.tryPacked(notes, "Plan9", "sparc") == null, "no library for plan9-sparc");
        String message = Native.failure("plan9-sparc", notes);
        require(message.contains("plan9-sparc"), "the error names the platform: " + message);
        require(message.contains(Native.PROPERTY), "the error names the property: " + message);
        require(notes.get(0).contains("plan9-sparc"), "the note names the platform: " + notes);
        System.out.println("PlatformTest ok");
    }
}
