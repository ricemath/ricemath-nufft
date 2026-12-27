Plan: add capi/build.rs SONAME/install_name, capi/tests SONAME test, workflow checks, docs+changelog line. Run gate.
min1: wrote capi/tests/soname_linux.rs (red test first)
min2: added capi/build.rs (soname via cargo:rustc-cdylib-link-arg)
min3: workflow steps added (name check + relocated run)
min4: docs + changelog done; running gate
min5: gate failed on cargo fmt; formatted; rerunning gate
min6: restructured test helpers for lint; rerunning gate
- 2026-12-27T18:14:49Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:15:51Z launcher: no commit for 61 s; 275 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:16:51Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:17:52Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:18:53Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:19:54Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:20:55Z launcher: no commit for 60 s; 579 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:21:56Z launcher: no commit for 60 s; 640 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:22:57Z launcher: no commit for 60 s; 701 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:23:57Z launcher: no commit for 60 s; 762 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:24:58Z launcher: no commit for 60 s; 823 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:25:59Z launcher: no commit for 60 s; 883 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:26:59Z launcher: no commit for 60 s; 944 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:28:01Z launcher: no commit for 60 s; 1005 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:29:01Z launcher: no commit for 60 s; 1066 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:30:02Z launcher: no commit for 60 s; 1127 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:31:04Z launcher: no commit for 60 s; 1188 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:32:04Z launcher: no commit for 60 s; 1249 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
- 2026-12-27T18:33:05Z launcher: no commit for 60 s; 1309 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname_linux.rs, docs/c-api.md, docs/worker-notes/demand-c0ff3fe66dfa43ba8b253e6e6d9891b6.md.
min8: gate running (Ada step); waiting
