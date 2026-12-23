Plan: add perl/t/lib/Replay.pm (reader, bit helpers, call table) and perl/t/10-replay.t; add both to perl/MANIFEST.
Type3 2d/3d have no Perl sub: they are listed as missing in a test (owner rule f). The results file comes from the Rust example into target/perl.
Perl arg layouts learned from the fixture_results.rs call() function; next: write the files, then run perltidy/perlcritic/prove if installed.
