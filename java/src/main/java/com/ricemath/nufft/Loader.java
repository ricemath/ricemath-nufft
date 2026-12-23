package com.ricemath.nufft;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;
import java.util.Optional;

/** Finds the C library inside the jar and copies it to a private temporary folder. */
final class Loader {
    private static final String PROPERTY = "ricemath.nufft.lib";
    private static final String ENVIRONMENT = "RICEMATH_NUFFT_LIB";

    private Loader() {
    }

    /** Returns the platform name, such as {@code linux-x86_64}, from the operating system and architecture names. */
    static String platform(String osName, String archName) {
        String os = osName.toLowerCase(Locale.ROOT);
        String arch = archName.toLowerCase(Locale.ROOT);
        String o;
        if (os.contains("linux")) {
            o = "linux";
        } else if (os.contains("mac") || os.contains("darwin")) {
            o = "macos";
        } else if (os.contains("windows")) {
            o = "windows";
        } else {
            o = os.replaceAll("[^a-z0-9]", "");
        }
        String a;
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            a = "x86_64";
        } else if (arch.equals("aarch64") || arch.equals("arm64")) {
            a = "aarch64";
        } else {
            a = arch.replaceAll("[^a-z0-9_]", "");
        }
        return o + "-" + a;
    }

    /** Returns the platform of this process. */
    static String platform() {
        return platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
    }

    /** Returns the path of the library inside the jar for a platform. */
    static String resource(String platform, String file) {
        return "/native/" + platform + "/" + file;
    }

    /**
     * Copies the library of a platform from the jar to a new private folder.
     * The file and the folder are removed when the process ends.
     *
     * @return the copy, or empty when the jar holds no library for the platform
     */
    static Optional<Path> extract(String platform, String file) throws IOException {
        try (InputStream in = Loader.class.getResourceAsStream(resource(platform, file))) {
            if (in == null) {
                return Optional.empty();
            }
            Path dir = Files.createTempDirectory("ricemath-nufft-");
            Path copy = dir.resolve(file);
            // Registered first, so it is removed last: the file goes before its folder.
            dir.toFile().deleteOnExit();
            copy.toFile().deleteOnExit();
            Files.copy(in, copy, StandardCopyOption.REPLACE_EXISTING);
            return Optional.of(copy);
        }
    }

    /** Builds the error for a platform that the jar does not hold. */
    static NufftException missing(String platform, String file, Exception cause) {
        NufftException e = new NufftException(ErrorKind.INTERNAL, "library",
            "no library for platform " + platform + ": the jar holds no native/" + platform + "/" + file
                + " and the system library path has none; set the system property " + PROPERTY
                + " or the variable " + ENVIRONMENT + " to the path of " + file, 0, 0);
        if (cause != null) {
            e.initCause(cause);
        }
        return e;
    }
}
