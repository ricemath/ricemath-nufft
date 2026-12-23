package com.ricemath.nufft;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static void need(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) throws Exception {
        need(Loader.platform("Linux", "amd64").equals("linux-x86_64"), "linux x86_64");
        need(Loader.platform("Linux", "aarch64").equals("linux-aarch64"), "linux aarch64");
        need(Loader.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos aarch64");
        need(Loader.platform("Mac OS X", "x86_64").equals("macos-x86_64"), "macos x86_64");
        need(Loader.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows x86_64");
        need(Loader.extract("plan9-sparc", "libricemath_nufft_capi.so").isEmpty(), "unknown platform has no file");
        NufftException e = Loader.missing("plan9-sparc", "libricemath_nufft_capi.so", null);
        String text = e.getMessage();
        need(text.contains("plan9-sparc"), "message names the platform: " + text);
        need(text.contains("ricemath.nufft.lib"), "message names the property: " + text);
        System.out.println("LoaderTest ok");
    }
}
