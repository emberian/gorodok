<!-- GPT-6.2 Astra (via Codex), wave 2 philology/framing lane, final report. Copied verbatim from the supervising session's scratch directory on 2026-11-28; only local paths and host names were rewritten. -->

**Two worn traditions recovered all 44 phones and the stress pattern of «Оратай» at generation 12.** Both inherited performances failed the charm. From the sheltered recordings, the best northern-only reconstruction needed 3 phone edits and the southern-only reconstruction needed 11. The joint reading needed **0**, and a fresh recitation restored the charm’s efficacy.

A fieldworker recording the same singers from farther away also recovered **44/44 phones** jointly. The single-witness readings needed 3 and 12 edits. Recovery had a limit: under sustained exposure, «Чаша» had no common ancestral reading by generation 4.

The corpus includes seven sourced performances and one composed couplet. Across the twelve-generation chains, southern «Жилочки» fell from **12 syllables to 8**. Its northern counterpart retained all 12 but lost efficacy at generation 2.

**Verification:** All 8 tests passed on `a remote build host`. The final command was `CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 SWARM_MEM_MAX=8G swarm-build cargo test --test philology_drift -- --nocapture`.

Committed in four milestones on `wave2/framing`, ending at `3b6c1bd`. The worktree is clean. Changed files are `Cargo.toml`, `src/lib.rs`, `src/philology.rs`, `tests/philology_drift.rs`, and `docs/PHILOLOGY_DRIFT.md`.

The full curves, dialect sources, and reconstruction results are in §3–4 of the philology document. The blind review remains with its sibling author. [Philology drift notes](../docs/PHILOLOGY_DRIFT.md)
