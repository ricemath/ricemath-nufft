package com.ricemath.nufft;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor an entry in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_nufft.h"));
        Set<String> methods = new HashSet<>();
        for (Method m : Nufft.class.getDeclaredMethods()) {
            methods.add(m.getName());
        }
        Set<String> exceptions = new HashSet<>();
        List<String> readme = Files.readAllLines(Path.of("java/README.md"));
        boolean in = false;
        for (String line : readme) {
            if (line.startsWith("## ")) {
                in = line.equals("## Functions without a Java method");
            } else if (in && line.startsWith("- `rm_nufft_")) {
                exceptions.add(line.substring(3, line.indexOf('`', 3)));
            }
        }
        Matcher m = Pattern.compile("int32_t (rm_nufft_\\w+)\\(").matcher(header);
        int n = 0;
        while (m.find()) {
            String c = m.group(1);
            String core = c.substring("rm_nufft_".length());
            if (core.endsWith("_f32")) {
                core = core.substring(0, core.length() - 4);
            }
            n++;
            if (!methods.contains(camel(core)) && !exceptions.contains(c)) {
                throw new AssertionError(c + " has no Java method " + camel(core) + " and no entry in java/README.md");
            }
        }
        if (n < 60) {
            throw new AssertionError("header parse found only " + n + " functions");
        }
        System.out.println("CoverageTest ok: " + n + " functions");
    }
}
