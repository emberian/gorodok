# gorodok

A small Russian town you talk to: residents who can only say what they saw, were told, or worked out.

In one town, Марфа sees Фёдор at the chest. In another she leaves the chapel half an hour later. Listen the next morning: does Никита have grounds to say «Ма́рфа мол Фёдор открыва́л сунду́к»? `cargo run -- erasure-diff` runs twelve resident controllers for 48 hours in each town and prints the [witness-erasure transcript](docs/ERASURE_DIFF.md), including the local evidence for each line.

Residents propose speech acts, not sentences. Each gets a personal endowment and an append-only stream of sensory cues, including **50 Hz IPA lattices** for speech, not a transcript or an event ID. The auditor checks the proposed claim and citable readings of its realization. An honest answer, an attributed report, a logged lie and an evasion are distinct outcomes.

---

## Where things live

| Path | Role |
|---|---|
| [`START.md`](START.md), [`TERMINAL.md`](TERMINAL.md) | Problem statement, constraints, and session rules. |
| [`sources/`](sources/) | Research notes that seeded the project. |
| [`docs/SOURCES.md`](docs/SOURCES.md) | Primary-source verification of outside claims in `START.md` and `sources/` (Crawford's Storytron post-mortems, Mixon's *Shattertown Sky*, recovered SWAT v1.3 Java source, Park et al. 2023, Lang 1999, MUD-Dev, ZIPA ACL 2025, Dobrovol'skij et al. 2026). |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Data structures, channel algebra, and failure modes. |
| [`HORSESHIT.md`](HORSESHIT.md) | Where the running model ends: ontology, grammar, acoustic calibration, and proof assumptions. |
| [`docs/NON_ESCALATION_PROOF.md`](docs/NON_ESCALATION_PROOF.md) | Lean 4.36.0 parametric data processing and pooled entailment, 30 axiom guards, three counterexamples, and the Rust deduction checker. |
| [`docs/PHILOLOGY_DRIFT.md`](docs/PHILOLOGY_DRIFT.md) | Avanesov/DARJa dialect bimachines in `rustfst`: twelve generations of charm wear and reconstruction from two descendants. |
| [`reviews/`](reviews/) | Cross-family design, Russian-phonetics, verb-basis, and Wave 2 architectural critiques (GPT-6.2 Astra, Kimi, Grok, Claude). |
| [`src/`](src/) | Rust implementation of the phoneme lattice, Russian G2P/prosody/evidentials, conserved ledger, ID-free percept log, epistemic gate, causal world, and `gorodok` CLI. |

---

## Related work

- **drussky:** The acoustic seam is explicit-stress Silero synthesis and ZIPA phone recognition. This repo implements the waveform room channel, Kaldi Povey Fbank/YIN frontend, ИК-3 PSOLA pitch rise, and pooled CTC speaker gate. Torch and ONNX Runtime run in a Python CPU worker. The 48-hour replay uses the symbolic channel, not thousands of neural inference calls.
- **minidregg:** `world/station/SharedConsequences.obend` gives `Narrative` a present-state read list and text. Here the historical log and `repair.rs` implement the `can --any` idea: search for an admissible weaker claim and its witness instead of merely rejecting an unsupported one. These are design seams, not runtime dependencies.

## Speak to a resident

Run `gorodok inspect-berezovka` to see the starting roster, places and conserved stock without loading speech models.
Give the town a mono WAV with `gorodok speak --to Марфа --wav question.wav --out-wav reply.wav`.
To make an input recording, run `gorodok synth-question --text "Кто́ открывал сунду́к?" --out question.wav`.
Both commands accept `--models-dir` or read `GORODOK_MODELS_DIR`. The model layout, CPU worker
setup, and measurements from the recorded utterances are in [Audio contact](docs/AUDIO_CONTACT.md).
