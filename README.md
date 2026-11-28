# gorodok

A small Russian town you talk to: residents who can only say what they saw, were told, or worked out.

A persistent place with a dozen inhabitants and a content-addressed causal event record underneath. Each resident perceives only its own append-only stream of sensory cues and spoken **50 Hz IPA phoneme lattices** (never orthographic transcripts or global event IDs), and can colour, evade, report hearsay with Russian xenomarkers (`мол`, `дескать`, `говорят`, `якобы`, `оказывается`), or commit an episode-anchored `LoggedLie`—while the kernel blocks any utterance that escalates confidence beyond what its perceptual and testimony channel actually carries.

---

## Where things live

| Path | Role |
|---|---|
| [`START.md`](START.md), [`TERMINAL.md`](TERMINAL.md) | Problem statement, constraints, and session rules. |
| [`sources/`](sources/) | Research notes from [`nextember`](https://github.com/emberian/nextember) that seeded the project. |
| [`docs/SOURCES.md`](docs/SOURCES.md) | Primary-source verification of outside claims in `START.md` and `sources/` (Crawford's Storytron post-mortems, Mixon's *Shattertown Sky*, recovered SWAT v1.3 Java source, Park et al. 2023, Lang 1999, MUD-Dev, ZIPA ACL 2025, Dobrovol'skij et al. 2026). |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Data structures, channel algebra, and failure modes. |
| [`HORSESHIT.md`](HORSESHIT.md) | Candid register of what was synthetic or simplified in Wave 1 and what replaces each piece. |
| [`reviews/`](reviews/) | Cross-family design, Russian-phonetics, verb-basis, and Wave 2 architectural critiques (GPT-6.2 Astra, Kimi, Grok, Claude). |
| [`src/`](src/) | Rust implementation of the phoneme lattice, Russian G2P/prosody/evidentials, conserved ledger, ID-free percept log, epistemic gate, causal world, and `gorodok` CLI. |

---

## Sister repositories (the real seams, no collage)

- **[`drussky`](https://github.com/emberian/drussky):** Supplies the concrete Russian audio endpoints: `ZIPA-CR-NS-Small` 50 Hz CTC phone recognition + Kaldi Fbank/prosody extraction on incoming waveforms, and `rufren-speech` (`Silero` explicit-stress `+` Russian TTS with SHA-256 WAV provenance) on outgoing resident speech.
- **[`minidregg`](https://github.com/emberian/minidregg):** In `world/station/SharedConsequences.obend`, `Narrative { request, resident, source, observed: Reads, text: String, suggestion: Result }` leaves resident `text` as unchecked prose over a present-state read list. `gorodok` provides the historical percept-log and non-escalation law behind `Narrative`, using Mini's `can --any` constructive refusal pattern to return the strongest honest weakening (`открыва́л` НСВ or `говоря́т ...`) when a stronger claim (`откры́л` СВ or unmarked assertion) is refused.

## Speak to a resident

Give the town a mono WAV with `gorodok speak --to Марфа --wav question.wav --out-wav reply.wav`.
To make an input recording, run `gorodok synth-question --text "Кто́ открывал сунду́к?" --out question.wav`.
Both commands accept `--models-dir` or read `GORODOK_MODELS_DIR`. The model layout, CPU worker
setup, and measurements from the recorded utterances are in [Audio contact](docs/AUDIO_CONTACT.md).

## After the second wave (2026-11-28)

What exists now, beyond the first wave. All of it was written by GPT-6.2 Astra workers under a Gemini 4 Carbon (High) supervising session. Claims are as reported by the session unless marked otherwise.

- **Non-escalation proof** ([`lean/`](lean/), [`docs/NON_ESCALATION_PROOF.md`](docs/NON_ESCALATION_PROOF.md)): Lean 4.36.0, no Mathlib. `honest_chain_non_escalation` (in `lean/Gorodok/ChannelDPI.lean`) states that for an admitted evidence chain with an empty lie log, licensed confidence never exceeds what the physical channel supports; `history_noninterference` and `factor_observation` (in `Observation.lean`) cover the sensory side. `Mutations.lean` holds three counterexamples: top-1-only auditing, a world-injected seal mark, and per-hypothesis (unpooled) auditing each admit unbacked testimony. The files contain no `sorry` and 30 `#print axioms` guards (seen); the build on the remote build host is reported.
- **Deduction calculus** ([`src/calculus.rs`](src/calculus.rs), [`tests/calculus_tests.rs`](tests/calculus_tests.rs)): checked proof terms replace the old three-rule deduction enum, including room exclusion that requires every portal to be watched for the whole interval. 9 tests reported passing.
- **Speech through real audio** ([`src/audio.rs`](src/audio.rs), [`src/audio/ctc.rs`](src/audio/ctc.rs), [`docs/AUDIO_CONTACT.md`](docs/AUDIO_CONTACT.md), recorded fixtures in [`fixtures/audio/`](fixtures/audio/)): residents propose typed speech acts; Silero synthesis, a waveform room channel, and ZIPA CTC recognition produce the listener's lattice; the speaker gate audits every citable reading. `gorodok speak` answers a WAV. Hashing is now `blake3`.
- **Autonomous residents and the erasure diff** ([`src/mind.rs`](src/mind.rs), [`src/repair.rs`](src/repair.rs), [`docs/ERASURE_DIFF.md`](docs/ERASURE_DIFF.md), [`tests/world_props.rs`](tests/world_props.rs)): twelve controllers run 48 hours in two towns differing by one witnessed encounter; the scripted incident moved to [`tests/berezovka_fixture.rs`](tests/berezovka_fixture.rs).
- **Philology** ([`src/philology.rs`](src/philology.rs), [`docs/PHILOLOGY_DRIFT.md`](docs/PHILOLOGY_DRIFT.md)): `rustfst` dialect transducers, twelve generations of charm recitation in two valleys, and reconstruction from two worn traditions (reported: 44/44 phones recovered jointly at generation 12, against 3 and 11 edits from either alone).
- **Reviews**: [`reviews/05`](reviews/05-astra-blind-framing-and-ontology.md) (blind framing critique) and the lane reports [`reviews/07`–`10`](reviews/).

A final integration pass (soundness fixes, zero warnings, documentation) and a Grok adversarial audit were still running when the supervising session stopped; they are not yet on `dev`.
