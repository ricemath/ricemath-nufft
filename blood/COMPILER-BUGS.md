# Blood compiler faults found by the ricemath_nufft port

This file lists faults in the Blood compiler or tools that the port of ricemath-nufft found, for the Blood developers.
A limitation that is not a fault has a small reproducer and no section here.

Each fault has one section with these parts:

1. Minimized complete source code block.
2. The `package.blood` file.
3. The exact commands.
4. The output of `blood --version`.
5. OS version and architecture, without identifying information.
6. The expected output.
7. The actual full messages.
8. The workaround.
9. Useful notes, including the sizes tried.

No fault was found yet in the Blood library, tests, or benchmarks.
