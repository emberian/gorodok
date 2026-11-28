# HORSESHIT.md — What Still Feels Fake Here, and How to Kill It

The substrate in `src/` has real bones: a content-addressed `CausalEvent` DAG with `ReadSnapshot` declared-read enforcement, conserved wax seals and key-bitting mechanics decoupled from institutional `Right`s, ID-free `InhabitantPercept` logs with viewer-local `PerceptSeq`s and hash-chained `ObservationSeal`s, seeded acoustic channel sampling (`transmit_sampled`) that closes the symmetric-confusion argmax side-channel, and a pure-prefix `EpistemicAuditor` enforcing Russian aspect (`НСВ` vs. `СВ`) and xenomarker (`мол`, `говорят`, `якобы`, `оказывается`) non-escalation.

Several parts of the current crate are nevertheless still prototypes, stand-ins, or self-confirming approximations. Naming them plainly is the fastest way to replace them instead of mistaking scaffolding for the building.

---

## 1. Self-Licking Prosody: Synthesizer-to-Parser Without Real Audio

**What is horseshit right now:**
- `synthesize_russian_lattice` fabricates 50 Hz `PhonemeLattice`s directly from stress-marked Cyrillic strings (`"Фёдор откры́л сунду́к"`) using hand-chosen constants (`-3.6 st` slope for **ИК-1**, `+5.6 st` rise for **ИК-3**, `7–8` frames for stressed vowels, `3` frames for reduced vowels), and `classify_intonation` / `scan_metre` then classify lattices emitted by those same constants (`max_rise >= 3.2 st` $\to$ `Ik3PolarQuestion`).
- `PhonemeLattice::from_ctc_posteriors` works on 50 Hz `(frames × vocab)` log-posterior tensors, but only unit-test tensors hit it today—no real 16 kHz Russian waveform has been pushed through an acoustic model in this repository yet.

**What replaces it:**
- Pull in [`ort`](https://crates.io/crates/ort) (ONNX Runtime), [`rubato`](https://crates.io/crates/rubato) (16 kHz / 24 kHz sinc resampling), [`realfft`](https://crates.io/crates/realfft) (80-bin Kaldi log-mel filterbank + 300–3000 Hz vowel-band energy), [`hound`](https://crates.io/crates/hound) / [`symphonia`](https://crates.io/crates/symphonia), and a real $f_0$ tracker (`pYIN` / `RMVPE` ONNX) to run **`ZIPA-CR-NS-Small`** (`arXiv:2505.23170`) on spoken Russian audio.
- Wire resident speech output through [`drussky`](https://github.com/emberian/drussky)'s `rufren-speech` (`SileroLocal` explicit-stress `+` synthesis + `QwenLocal` contextual synthesis with SHA-256 WAV provenance).
- Once resident speech is an actual waveform, **delete the hand-rolled phone confusion table as the primary channel**: convolve the emitted 24 kHz WAV with the portal's physical low-pass / room impulse response (`biquad` / FFT convolution), mix real rain/hearth ambient audio at the listener's station, and run `ZIPA` + $f_0$ extraction on the *received* waveform to produce the listener's `PhonemeLattice`.

---

## 2. An 80-Word Closed Lexicon and a Flat Slot-Filling "Grammar"

**What is horseshit right now:**
- `RussianLexicon::town_default()` contains roughly 80 stress-marked word forms for the 12-resident post-station scenario, and `interpret_tokens` in `src/russian.rs` fills a single flat `ClaimProposition` (`subject`, `predicate`, `aspect`, `object`, `instrument`, `place`, `polarity`) per utterance.
- Because `interpret_tokens` has no multi-clause syntax tree:
  - Subordinate and coordinated clauses (`«Марфа сказала, что Фёдор открыл сундук, а Никита стоял во дворе»`) cannot scope `мол` or `якобы` onto one conjunct while leaving the other vouched.
  - Constituent-scoped `якобы` (`«прислал якобы письмо»` vs. `«якобы прислал письмо»`), dative experiencers (`«мне послышалось»`), genitive of negation (`«печати не видать»`), and conditional `бы` (`«он открыл бы»`) are missing.
  - `parse_distribution` estimates `unresolved_mass` from `intelligible_mass()` and an ad-hoc `fit_factor = (z_lex / 6.0).exp()` rather than normalizing against a genuine Russian phonotactic background model. Out-of-vocabulary Russian words that happen to share segments with a town noun can therefore steal posterior mass they did not earn.

**What replaces it:**
- Pull in [`rustfst`](https://crates.io/crates/rustfst) (pure-Rust OpenFst-compatible weighted finite-state transducers over tropical and log semirings: composition, epsilon removal, determinization, weight pushing, shortest-distance forward-backward).
- Compile an OpenCorpora-derived stress-marked Russian morphological lexicon (`НСВ`/`СВ` aspect pairs, animacy-conditioned accusative syncretism, mobile stress paradigms like `вода́`/`во́ды` and `замо́к`/`за́мок`, proclitic/enclitic sandhi) into a WFST, alongside an ergodic Russian syllable-phonotactic filler WFST so `unresolved_mass` is an exact Bayes factor against free Russian speech rather than a heuristic curve.
- Replace flat slot-filling with a small chart / dependency grammar carrying constituent-scoped evidential trees (`NamedReport("Марфа", Conj(Open(Fyodor, Chest), At(Nikita, Yard)))`).

---

## 3. Span-Locked Channel Draws and Viterbi Shortcuts in Verse/Drift Checks

**What is horseshit right now:**
- `transmit_sampled` fixes the deterministic argmax leak (49% channel confusion now genuinely flips the listener's top phone ~49% of the time across deterministic seeds), **but** above `-8 dB` SNR it still preserves the speaker's segment boundaries 1-for-1 (`(src, dst)` spans). Real low-pass muffling blurs stop closures into adjacent vowels and drops weak post-tonic syllables (`[ə]`), changing apparent syllable count.
- `scan_metre` groups vowel arcs by `(src, dst)` span, which works when competing vowels share segment boundaries, but will double-count or misalign if one lattice branch elides an unstressed vowel across two spans while another retains it.
- `EpistemicAuditor::verify_recite` checks phonetic fidelity via `viterbi_best_path()` articulatory edit distance (`<= 0.36`) rather than comparing full path distributions in the log semiring.

**What replaces it:**
- Represent `SoundChangeTransducer`, syllabification, and syllabo-tonic / *дольник* / *былинный стих* scansion as `rustfst` log-semiring transducers composed directly with the frame/phone lattice—allowing weighted vowel deletion/coalescence arcs across unequal span lengths and scoring metrical alignment over *all* lattice paths rather than span averages or 1-best Viterbi skeletons.

---

## 4. `LieEdit::FabricateFromKnownRefs` vs. Strict Episode Anchoring

**What is horseshit right now:**
- Five of the six `LieEdit` operators in `src/epistemic.rs` (`FlipPolarity`, `PromoteAttemptToComplete`, `SwapParticipant`, `ClaimEyewitnessForHearsay`, `FalseAttribution`) are tightly anchored to a concrete perceived episode in `log_prefix`.
- The sixth variant, `LieEdit::FabricateFromKnownRefs`, lets a speaker combine any known town acquaintances and previously encountered object kinds (except measured `SealIntact` facets) into an invented social claim. While `verify_utterance` never consults hidden world truth (so acceptance/refusal is not an oracle), unrestricted `actor × verb × known_object × place` fabrication weakens the strict reading of *"cannot state what is outside what it witnessed, was told, or deduced"* because a resident can guess an unwitnessed real transfer by combinatorics.

**What replaces it:**
- Restrict even slanderous fabrications to **scene-anchored substitutions** (e.g., witnessing person $A$ at place $L$ at dusk allows falsely claiming $A$ took a known object at $L$, rather than inventing episodes at places/times the liar has zero perceptual anchor for), or require explicit world-law opt-in per `LieEdit` class.

---

## 5. Scripted `UtteranceProposal`s Instead of Resident Minds Living Behind the Gate

**What is horseshit right now:**
- `World` and `EpistemicAuditor` enforce the perception and speech boundary, but the residents in tests do not yet run autonomous policies that *choose* actions and *formulate* Russian speech solely from `(&[InhabitantPercept], &PrivateMemory)`.
- `PrivateMemory` computes per-mention `TrackHypothesis` posteriors (`seq, cue_index`) without spatio-temporal continuity constraints across turns (e.g., *"only one figure in a sheepskin coat walked into the контора and nobody walked out, so the bass voice behind the shutter 30 seconds later belongs to that entrant"*).
- Because inputs in `World::replay_without_event` are currently a recorded `Vec<ScheduledInput>`, erasing an event drops later speech acts whose epistemic backing vanished rather than letting residents re-plan new questions and answers around the absence.

**What replaces it:**
- Give each resident an autonomous controller loop `fn step(percepts: &[InhabitantPercept], mem: &mut PrivateMemory) -> WorldVerb` (backed either by an Objective Bend rule/goal program or a sandboxed local model whose candidate utterances must clear `EpistemicAuditor`—and when refused with e.g. `AspectualOverclaim`, automatically weakens СВ `откры́л` to НСВ `открыва́л` on the retry, matching [`minidregg`](https://github.com/emberian/minidregg)'s `can --any` constructive refusal pattern).
- Upgrade `PrivateMemory` from per-mention posteriors to a room-conservation multi-hypothesis tracker over `(voice_track, body_track, room_occupancy)`.

---

## 6. Tested Rust Instead of Machine-Checked Lean Refinements and Shielded Proofs

**What is horseshit right now:**
- Every invariant here (`ReadSnapshot` declared-reads completeness, wax/silver conservation, perceptual indistinguishability, and epistemic non-escalation) is enforced by Rust module types and unit tests, not yet by machine-checked theorems with mutation-tested non-vacuity witnesses (`#tooth`).
- Furthermore, `World` currently holds every resident's `ResidentPerceptLog` and `private_audit_grades` in cleartext inside one host process. In a multiplayer or federated setting (`dregg` / `minidregg`), a peer running a town node could inspect memory to see whether a resident's statement was `Sufficient` or `LoggedLie` before catching them in cross-examination.

**What replaces it:**
- Port the core state/epistemic transition to Lean 4 (`Obend` / `Minidregg` style) and prove two-run temporal epistemic non-interference (`visible_percepts r w₁ = visible_percepts r w₂ → verify_utterance r w₁ u = verify_utterance r w₂ u`), extending [`obend`](https://github.com/emberian/obend)'s static `FrustumMembrane.lean` to causal history + hearsay chains.
- Map `ResidentPerceptLog` and `LieRecord`s onto [`dregg`](https://github.com/emberian/dregg)'s `shield`/`unshield` evidence substance so a resident cell proves in zero knowledge that its public utterance either has valid perceptual/testimony backing in its shielded log root or has appended a `LieRecord` nullifier—keeping perjury secret even from the room host until exposed by evidence or court opening.
