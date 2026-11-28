# Non-escalation of resident testimony

A receiver can cite a reading the speaker never intended. On the two-reading Russian witness, checking only за́мок (castle) lets the listener cite замо́к (lock) with confidence `9/20`, even though the witness never saw a lock. Checking every citable reading blocks that utterance. An explicit lie instead leaves the speaker and receipt number in its causal history, and any confidence it inflates anywhere downstream is at a consequence of the reading taken from it.

The pooling witness has three resolved readings. An unrelated assertion has mass `17/25` and the speaker can back it. Two readings about Fyodor opening a chest have mass `4/25` each. One adds a key, the other a shop. Both entail the imperfective claim about Fyodor and the chest. That claim has zero exact parse mass and `8/25` entailed mass, which clears the silence threshold of `7/25`. Auditing the individual hypotheses admits a lie-free utterance and gives the listener `8/25` named testimony against zero physical support. The pooled audit rejects it.

The Lean model proves three things. A licensed claim at a specified evidential depth obeys a semantic bound on what its ancestors observed and transmitted; this depends on the admission policy. At the weakening relation the town actually runs, and against a world of event records, that bound becomes a statement about truth: if what was seen is true, everything an admitted lie-free chain licenses is true. Separately, a listener decision obeys the likelihood-ratio bound of the physical observation channel; that one is ordinary stochastic postprocessing and holds even when the top-only policy manufactures semantic warrant.

## Physical model and channel

A finite row is a tree of point masses and binary rational splits. Each split carries proofs of nonnegativity and normalization. Duplicate leaves contribute to the same outcome's mass. Binding rows composes kernels, and expectation computes an exact weighted sum. The proof of `Dist.lr_of_atoms` expands an arbitrary nonnegative test in the finite basis of point indicators on the union of both rows' leaves. An entrywise bound on input likelihoods therefore survives every subsequent kernel, including a resident policy that chooses its next claim from its own book.

The theorem parameters are the population `R`, proposition symbols `P`, waveform values `W`, lattice values `L`, world states, physical stimuli, and percepts. Each kernel row has finite support. The types themselves may be infinite. Acoustic encoders can use PCM16 sample buffers and receivers can use 50 Hz lattice representations. The proofs use decidable equality on propositions for the executable audit and on percepts for the pointwise likelihood-ratio hypothesis. Resident, waveform and lattice equality need no decision procedure.

`SensoryProjection R World Stimulus Percept` supplies a resident-local cone, a stochastic sensor acting only on its resident and stimulus, and an out-of-cone percept for a single observation. Out-of-cone events generate no history element. `history_noninterference` compares the joint distribution of whole stimulus histories, including correlations between times. The proof factors the event-by-event observer through the sampled stimulus stream. Memory starts from an explicit acquaintance list and reads observations through a function of the percept alone. The two-resident seal example in `Mutations.lean` instantiates this interface. Its injected memory reads an uninspected official mark and distinguishes two worlds with the same physical observation row.

`Weakening P` enumerates the consequences of each individual proposition. Membership defines entailment, and the interface requires proofs of reflexivity and transitivity. The executable gate requires finitely many weakenings per parsed fact. The same semantics applies at every hop. The general theorems hold for any such relation, including a useless one whose consequences are everything; what makes them say something is the instance below.

## The relation the town runs

`lean/Gorodok/Lexicon.lean` fixes the proposition type to the frame the Russian parser fills, `Frame Pred E`: subject, predicate, aspect, object, instrument, place, polarity, with the four name slots optional. It is parametric in the predicate and name types. A world is a list of `Event` records (actor, predicate, optional object, instrument and place, and whether the act was completed). A positive frame holds when some record fits it, where a silent slot fits anything and the perfective requires completion. A negative frame holds when no record fits.

`Entails p q` is syntactic: same polarity, and for positive claims `q` drops slots or the claim of completion, while for negative claims `q` adds them. «Фёдор откры́л сунду́к ключо́м» entails «Фёдор открыва́л сунду́к»; «Фёдор не открыва́л» entails «Фёдор не откры́л сунду́к ключо́м», not the reverse. `Entails.sound` proves that entailed frames hold in every world where the premise holds. Completeness against the records is not proved, and fails when the name type has a single element.

`consequences lex p` enumerates the entailed frames. For a negative claim there is one for every name that could fill a silent slot, so the enumeration takes the lexicon `lex` as a list; `entails_mem_consequences` proves it lists every entailed frame whose new names are in `lex`, and `consequences_entails` that it lists nothing else. `weakening lex` packages it with reflexivity and transitivity as the `Weakening` the channel theorems consume. `Marker.depth` maps the parser's markers to depths: unmarked and «оказывается» to direct, «мол» with a named source to a named report, bare «мол» and «говорят» to an anonymous report, «якобы» to dubitative.

The Rust gate calls one function for this relation, `gorodok::weakening::entails`, generic over the predicate and name types and used by the listener's backing rule through `ClaimProposition::entails`. Proof and code are tied by an exhaustive differential check, not by extraction. `lake exe weakening-table` writes the whole relation over two predicates and two names (648 frames) to `fixtures/weakening/table.txt`; `Gorodok/WeakeningFixture.lean` fails any clean build in which that file is not what Lean computes; `tests/weakening_table.rs` compares the Rust function with it on all 419,904 ordered pairs. Two names and silence exercise every branch of a relation that only tests slots for equality, and the Lean proofs are parametric in the name type. A Rust relation that treats negation like assertion fails the table (planted and observed). Before this check the listener's rule dropped slots and weakened aspect under either polarity, so a heard «Фёдор не откры́л сунду́к» backed «Фёдор не открыва́л»; that is fixed.

`entailedMass sem row q` integrates an indicator over the complete parse row. A resolved parse contributes its probability once when it entails `q.fact` and its depth can weaken to `q.depth`. An unresolved parse contributes zero and retains its probability in the row. Direct and anonymous readings can count together toward anonymous testimony. Only the direct one counts toward a direct claim. The event grows monotonically under further weakening. The gate considers each reachable receiver lattice separately. Its numerical citation test requires positive mass strictly above the threshold, so a reading that only ties the room's noise is not heard. `mem_targets_of_positive` proves that every positive-mass target is in the finite enumeration, including weakenings absent from raw parse support.

`tauHear` takes the maximum **pooled** event probability on the channel's silence control, using the same entailment and depth rules, and never goes below the channel's shared `cut`. The homograph control gives `7/25` to one false assertion and `18/25` to unresolved noise. A separate control pools two `4/25` false readings and raises the threshold to `8/25`. Those numbers belong to the toy channels in `Mutations.lean`.

For the two channels the town has, the silence row was measured (`tests/hearing_floor.rs`, results in `fixtures/hearing/noise_floor.tsv`). Non-speech was pushed through the same decode, parse and pooling the gate uses. Lattice channel: a phoneless stretch at three source levels through five barriers, seeds 0 to 255, 3,840 draws. Waveform channel: 1 s and 2.5 s of the room's pink noise at -58, -46, -34 and -22 dBFS, seeds 0 to 63, 512 takes through the recogniser. No draw in either sample received any reading: the largest pooled mass, the mean and the spread are all zero. The former Rust constant `TAU_HEAR = 0.28` was therefore not a noise calibration; it equalled the toy channel's `7/25`.

With a zero floor the noise condition only excludes zero mass, and the cut that does the work is the second one. A Rust resident either may repeat a claim or may not; there is no strength in the words. Readings of one hearing exclude each other, and `Dist.majority_is_unique` proves that strictly more than half the mass belongs to at most one outcome, with one half the smallest cut that guarantees it. Rust's `hearing::citable` is therefore: pooled mass strictly above the measured floor of that lattice's channel and strictly above one half. The speaker's gate requires a licence for every reading that can contribute to a citable claim, the listener's rule cites only citable claims, and a hearing widens what a listener may refer to only through readings the speaker was audited for. In Lean the same cut is the `cut` field of `Channel`; the theorems hold for any value of it.

What Lean does not cover in the Rust: the book is graded (a listener is credited strength times mass) while a Rust grade is all or nothing, so the numerical inequality constrains Rust only in its support, as "no unwarranted claim becomes citable". The parser's masses come from heuristic lexical weights, not from a calibrated model. Rust audits the lattice each listener actually received, where the Lean gate quantifies over every lattice the channel can produce. Name-specific voice recognition is outside the model.

## What confidence means

A book maps a fact and requested evidential depth to a rational ceiling. Direct perception credits observed facts and their licensed weakenings. A speaker advertises a strength between zero and one. The gate checks that strength for each admitted reading at its advertised depth. A listener receives that strength times the pooled entailed mass **on the received lattice**. Unidentified testimony can only license anonymous or dubitative claims. A ticket also supports its logical weakenings at the same strength. A direct assertion heard from an identified speaker can license a named report. A report that was already a report when it arrived is repeated as an anonymous one, whoever relayed it (`Depth.relay`; the Rust rule now requires the named person's own voice for «мол» with a name). Nothing heard can license direct observation. A send the gate refuses reaches the listener as a `refused` node, distinct from a sensor miss.

`Evidence.physical` recomputes the ceiling using physical evidence at the leaves and the same parse weights along the cited path. It ignores every speaker's advertised strength. Pooling receipts of one resident takes a maximum, so correlated copies cannot accumulate as independent samples. A shared DAG can be unfolded into this tree without changing either ceiling. Its log enumerates ancestor receipts and may repeat a shared ancestor. It contains no unrelated town events.

`honest_chain_non_escalation` compares both ceilings at **every particular admitted ticket**, including pooled tickets. `honest_replay_warrant_bound` integrates that result under a world observation followed by arbitrarily many adaptive sends; `send` never writes a lie receipt, so it says nothing about a chain with a lie in it. `escalation_traces_to_a_logged_lie` covers those: wherever licensed confidence exceeds physical, at any fact and depth and after any number of gated relays, the fact is a consequence of a reading some listener took from a logged lie, and the log entry names the resident who spoke it ungated. `listener_decision_dpi` separately bounds the two probabilities of any Boolean listener decision under two world hypotheses. Its hypothesis is a finite likelihood ratio on the percept, which no pair of worlds satisfies under a sensor that either shows the stimulus or nothing; `blurred_eye_bounds_every_decision` discharges it for an eye that confuses two stimuli a quarter of the time, with ratio 3.

`Mutations.lean` checks the all-parse/top-only switch with executable guards. It also constructs a logged violation blaming receipt 17, and a lawful two-hop example retaining `3/4 × 3/4 = 9/16` as anonymous testimony after source identification is lost.

## What each theorem is with the names removed

| Theorem | Plainly |
| --- | --- |
| `Dist.lr_of_atoms`, `Dist.postprocess_lr`, `physical_channel_lr`, `listener_decision_dpi` | Textbook: a pointwise likelihood-ratio bound survives any further kernel. The last two are that fact applied to `experiment`. |
| `Dist.majority_is_unique` | Textbook: two different outcomes cannot each have more than half the mass. |
| `factor_observation`, `history_noninterference` | A function of the in-cone stimuli has the same law whenever the in-cone stimuli do. True because of how `observeHistory` is defined; the content is in the definition, and `worldInjectedSealMark_leaks` shows the definition can be violated. |
| `entailedMass_mono`, `mem_targets_of_positive`, `auditAllCitable_iff` | Bookkeeping that the executable audit enumerates every claim with positive pooled mass. |
| `honest_chain_non_escalation` | Induction on the evidence tree. The hop case is one inequality: the gate gave `strength ≤ sender.licensed`, the induction gives `sender.licensed ≤ sender.physical`, and both sides are multiplied by the same mass. It is not in its own hypotheses, and the two mutations show the gate is needed, but it is short, and it is about two books that the definitions built to be comparable. |
| `escalation_traces_to_a_logged_lie` | The same induction read backwards, with transitivity of consequences carrying the excess up to the lie. It replaces `lie_isolated_to_commitment`, which was "a nonempty list has a head". |
| `honest_replay_warrant_bound` | The pointwise inequality integrated; formerly `composed_warrant_bound`. |
| `Lexicon.Entails.sound` | A real, small semantic fact about seven slots under negation, proved by cases. |
| `Lexicon.consequences_entails`, `Lexicon.entails_mem_consequences` | The enumeration is the relation, up to names outside the lexicon. |
| `Lexicon.honest_chain_non_escalation` | The general theorem instantiated; no new content. |
| `Lexicon.honest_grounded_chain_is_true` | The statement worth having: true percepts, the audit, and no logged lie give only true licensed claims, whatever was misheard on the way. It uses the inequality, soundness of entailment, and `physical_positive_true`. |

## Rust proof checker

The public entry point is `check_proof(log, endowment, term) -> Result<Judgement, ProofError>`. The judgement contains a formula, its explicit trust assumptions, and its latest source sequence. Hypotheses live in a lexical proof context and must be discharged. `check_deduced_claim` checks polarity, subject, predicate, aspect, object and every ancillary claim slot against the conclusion. It returns the assumptions with that conclusion.

| Rule | Evidence and conclusion |
| --- | --- |
| `PerceptLeaf` | Indexes a single local percept and checks its sequence tag. Action extraction uses the transition's actor cue, completion status and target. Naming requires a clear face and acquaintance. Object facets require a unique visible match and the projected optical evidence. A missing loupe-resolved mark stays missing. |
| `EndpointStateChange` | Ordered closed/open or sealed/unsealed observations of a surveyed fixed object yield an existential event. A fixed landmark identifies the image's source room. The observer's own place can differ. |
| `CounterDelta` | Two readings of one surveyed non-resetting, continuously running portal register yield the checked differences in entries and exits. A resident sees its physical display as an ordinary legible inscription containing two unsigned totals separated by a slash. Both readings must be taken from the same room. Decreasing totals at the endpoints or in any reading the resident took in between, a difference larger than a 16-bit count, and unreadable displays fail. A reset the resident never saw is still invisible. The calibrated-register assumption remains in the judgement. |
| `SoundRoomExclusion` | Requires a complete, bright, named starting census in the fixed object's surveyed room. Sorted unions of zero-crossing intervals must cover the window on every portal, including touching boundaries. The suspect must be present. Every other candidate needs a matching elimination. If a localized event shows a recognised actor, that actor must be the suspect, and the conclusion is dated at the event. |
| `FigureAmong` | An unrecognised figure seen acting is one of the people counted in that room earlier, of the same build, not recognised elsewhere in the same view, provided every portal shows zero entries since the count. There are no cast lists: being left off one used to count as an alibi. |
| `WhoIgnoranceResolve` | A witness with a clear view who then asks who did it would have recognised some of the candidates. All of those are removed at once and exactly one must remain; if none remains the checker reports inconsistent assumptions instead of letting the proof term choose a name. |
| `CoPresentWitnessing` | Checks the identified second witness, event, time, illumination, shared view and recognition capability. Under an actor hypothesis it can prove what the witness would have known. For a physically derived disjunction it recomputes the visible cast before issuing possibility claims. |
| `ImpliesIntro`, `Hypothesis`, `AndIntro`, projections, `ExcludeAlternative` | Introduce scoped counterfactuals, compose proofs, and eliminate a disjunct with its exact negation. An implication whose body does not use its hypothesis is rejected. Proof composition unions assumptions. |
| `IgnoranceAnnouncementElim` | From "if X did it, the witness would know X did it" and the witness's yes/no question naming X, derives that X did not. The hypothesis, the thing known and the thing asked must be the same formula, with a named actor. It records `Trust(speaker)`. |
| `BindIgnoranceReply` | Binds «не знаю» or «я ещё не знаю, кто» to the immediately preceding focused question. Both speakers come from the perceived speaking faces. A conservative lower bound on matching path mass distinguishes an audible ignorance reply from another evasion such as «поглядим». |

The room model assumes an exhaustive panoramic survey when its fixed landmark and all faces are visible. Its genesis configuration specifies stationary landmarks, fixed locally operated objects, the complete portal roster and calibrated continuous registers. These are part of the puzzle's physics and appear as judgement dependencies. Installing or simulating a physical crossing register is a world-producer responsibility. Ordinary visual snapshots alone never manufacture a continuous watch.

An endpoint change locates an opening somewhere in a window. An alibi covering that window can exclude an actor. A midpoint alibi is admissible when an additional checked completed action localizes the operation at that instant. All candidates’ alibis must cover that same event. Without that timing evidence a single sighting elsewhere is insufficient. The two-witness example needs no interval alibi. Three people were counted in the room and nobody came in. One guard then saw a figure of a build two of them share. The other guard would have recognized Anna. Her later question eliminates Anna, leaving Boris. Removing the second guard's view, changing the question, or replacing her answer with an evasion breaks the derivation.

### Runtime integration boundary

`EpistemicAuditor` dispatches `EvidenceTerm::Deduced(ProofTerm)` to `gorodok::calculus::check_deduced_claim` for honest assertions and deduced lie anchors. It uses the speaker's local prefix and personal endowment; the old `DeductionRule` enum is gone. Miratives require new evidence after the prior expectation. A resolved nick or broken wax remnant can establish an impersonal historical seal break, not a time window for naming its perpetrator. A changed resolved impression on a surveyed fixed container can establish an endpoint change. Merely seeing wax unlike an official die does not establish who broke a seal.

The auditor test `naming_an_unseen_opener_requires_every_portal_over_the_entire_window` exercises the public utterance API: the same claim fails with a glimpse, a missing portal or a shortened watch, and succeeds with both complete zero-crossing registers. The Lean results are tied to the Rust in exactly two places: the weakening relation (the exhaustive table) and the hearing cut (one half, with the measured zero floor). They do not certify the parser, the speech models, the deduction calculus, or the physical completeness of a supplied room survey.

These thresholds in the Rust are still chosen, not derived: `TAU_CLEAR_ID = 0.70` and `TAU_THIN_ID = 0.34` (grades of a visual or voice identification), `TAU_MOL_VOICE_ID = 0.52` (a voice counts as the named person's), `FACE_RECOGNITION_CLARITY_MIN = 0.72`, `LOUPE_SEAL_LIGHT_MIN = 0.55`, `INSCRIPTION_READ_LIGHT_MIN = 0.45`, the recitation drift bound `0.36`, and the lexical edit costs and per-phone background cost in `src/russian/acoustic.rs`. The identification grades could be measured as the confusion rate between two acquaintances' cue distributions; that has not been done.

## Lean signatures and axiom census

The default Lake target imports the executable mutations and the table guard, and checks the exact `#print axioms` output for 40 public theorems with `#guard_msgs`. `Lexicon.Entails.sound` reports `[propext]`, the two enumeration theorems `[propext, Quot.sound]`, and the rest `[propext, Classical.choice, Quot.sound]`. The development uses Lean 4.36.0 and Std.

The signatures below share the implicit type parameters `{R P W L World Stimulus Percept : Type}`. They stand for residents, propositions, waveforms, lattices, world states, stimuli, and percepts. The observation theorem spells out `Resident` and `PropSym` for the same roles. Each signature lists the instances it uses.

### Finite

```lean
theorem Dist.lr_of_atoms [DecidableEq α] (a b : Dist α) (c : Rat)
    (h : ∀ x, a.mass x ≤ c * b.mass x) : Dist.LRBound a b c

theorem Dist.postprocess_lr {a b : Dist α} {c : Rat} (h : Dist.LRBound a b c) (k : RowStochastic α β) :
    Dist.LRBound (a.bind k) (b.bind k) c
```

### Observation

```lean
theorem history_noninterference (s : SensoryProjection Resident World Stimulus Percept)
    (facts : Percept → List PropSym) (r : Resident)
    (e : ResidentEndowment Resident) (a b : Dist (List World))
    (h : Dist.SameLaw (a.map (stimulusHistory s r)) (b.map (stimulusHistory s r))) :
    Dist.SameLaw (a.bind (observeHistory s r)) (b.bind (observeHistory s r)) ∧
    Dist.SameLaw ((a.bind (observeHistory s r)).map (memoryFold facts e))
                 ((b.bind (observeHistory s r)).map (memoryFold facts e))
```

### Pooled speech and data processing

```lean
theorem entailedMass_mono [DecidableEq P] (sem : Weakening P) (row : Dist (ParsedClaim P))
    {a b : Reading P} (hab : a.Entails sem b) : entailedMass sem row a ≤ entailedMass sem row b

theorem mem_targets_of_positive [DecidableEq P] (sem : Weakening P)
    (row : Dist (ParsedClaim P)) (q : Reading P) (pos : 0 < entailedMass sem row q) :
    q ∈ targets sem row

theorem auditAllCitable_iff [DecidableEq P] (sem : Weakening P) (c : Channel P W L)
    (s : Book P) (u : Claim P) :
    auditAllCitable sem c s u = true ↔
    ∀ l ∈ (c.receive u).support, ∀ q, citable sem c l q = true → Warrant s q u.strength

theorem honest_chain_non_escalation [DecidableEq P] (sem : Weakening P)
    (e : Evidence R P W L)
    (ok : Admitted sem (auditAllCitable sem) e) (honest : e.auditLog = []) (p : P) (d : Depth) :
    e.licensed sem p d ≤ e.physical sem p d

theorem escalation_traces_to_a_logged_lie [DecidableEq P] (sem : Weakening P)
    (e : Evidence R P W L) (ok : Admitted sem (auditAllCitable sem) e) (p : P) (d : Depth)
    (excess : e.physical sem p d < e.licensed sem p d) :
    ∃ entry ∈ e.lieCites, p ∈ sem.consequences entry.2.fact

theorem physical_positive_true [DecidableEq P] (sem : Weakening P) (T : P → Prop)
    (closed : ∀ {p q : P}, q ∈ sem.consequences p → T p → T q)
    (e : Evidence R P W L) (grounded : e.Grounded T) (p : P) (d : Depth)
    (pos : 0 < e.physical sem p d) : T p

theorem honest_replay_warrant_bound [DecidableEq P] (sem : Weakening P)
    (s : SensoryProjection R World Stimulus Percept) (facts : Percept → List P)
    (r : R) (w : World) (steps : List (Send R P W L)) (p : P) (d : Depth) :
    (experiment sem s facts r steps w).expect (fun t => t.licensed sem p d) ≤
    (experiment sem s facts r steps w).expect (fun t => t.physical sem p d)

theorem physical_channel_lr [DecidableEq P] (sem : Weakening P)
    (s : SensoryProjection R World Stimulus Percept) (facts : Percept → List P)
    (r : R) (a b : World) (ratio : Rat)
    (h : Dist.LRBound (observeKernel s r a) (observeKernel s r b) ratio) (steps : List (Send R P W L)) :
    Dist.LRBound (experiment sem s facts r steps a) (experiment sem s facts r steps b) ratio

theorem listener_decision_dpi [DecidableEq P] (sem : Weakening P)
    (s : SensoryProjection R World Stimulus Percept) (facts : Percept → List P)
    [DecidableEq Percept] (r : R) (a b : Dist World) (steps : List (Send R P W L))
    (ratio : Rat)
    (input : ∀ x, (a.bind (observeKernel s r)).mass x ≤ ratio * (b.bind (observeKernel s r)).mass x)
    (decision : Evidence R P W L → Bool) :
    (a.bind (experiment sem s facts r steps)).expect (fun e => if decision e then 1 else 0) ≤
    ratio * (b.bind (experiment sem s facts r steps)).expect (fun e => if decision e then 1 else 0)
```

### The town's relation

```lean
theorem Lexicon.Entails.sound {p q : Frame Pred E} (h : Entails p q) (w : List (Event Pred E))
    (hp : Holds w p) : Holds w q

theorem Lexicon.consequences_entails {lex : List E} {p q : Frame Pred E}
    (h : q ∈ consequences lex p) : Entails p q

theorem Lexicon.entails_mem_consequences {lex : List E} {p q : Frame Pred E} (h : Entails p q)
    (names : p.polarity = false → Known lex p.subject q.subject ∧ Known lex p.object q.object ∧
      Known lex p.instrument q.instrument ∧ Known lex p.place q.place) :
    q ∈ consequences lex p

theorem Lexicon.honest_grounded_chain_is_true [DecidableEq Pred] [DecidableEq E]
    (lex : List E) (w : List (Event Pred E)) (e : Evidence R (Frame Pred E) W L)
    (ok : Admitted (weakening lex) (auditAllCitable (weakening lex)) e)
    (honest : e.auditLog = []) (grounded : e.Grounded (Holds w))
    (p : Frame Pred E) (d : Depth) (pos : 0 < e.licensed (weakening lex) p d) : Holds w p
```

### Concrete mutations

The seal and castle declarations use the concrete instance in `Mutations.lean`. The last signature uses the definitions in `Gorodok.Pooling`.

```lean
theorem worldInjectedSealMark_leaks (r : Bool) (e : ResidentEndowment Bool) :
    let a := uninspected false
    let b := uninspected true
    sensoryCone r a = sensoryCone r b ∧
    observeKernel sealTown r a = observeKernel sealTown r b ∧
    ¬ Dist.SameLaw ((observeKernel sealTown r a).map (fun p => worldInjectedMemory a e [p]))
                   ((observeKernel sealTown r b).map (fun p => worldInjectedMemory b e [p]))

theorem top1_only_audit_escalates_unbacked_claim :
    tauHear exactFacts splitParonym = 7/25 ∧
    Admitted exactFacts auditTop1Only lockReceipt ∧ lockReceipt.auditLog = [] ∧
    ¬ Admitted exactFacts (auditAllCitable exactFacts) lockReceipt ∧
    lockReceipt.licensed exactFacts .lock .namedReport = 9/20 ∧
    lockReceipt.physical exactFacts .lock .namedReport = 0 ∧
    ¬ NoEscalationAt lockReceipt .lock .namedReport

theorem individual_audit_escalates_pooled_weakening :
    tauHear semantics channel = 7/25 ∧
    (channel.Parse true).mass (direct key) = 4/25 ∧ (channel.Parse true).mass (direct shop) = 4/25 ∧
    (channel.Parse true).mass (direct weak) = 0 ∧
    entailedMass semantics (channel.Parse true) ⟨weak, .direct⟩ = 8/25 ∧
    Admitted semantics (auditIndividual semantics) receipt ∧ receipt.auditLog = [] ∧
    ¬ Admitted semantics (auditAllCitable semantics) receipt ∧
    receipt.licensed semantics weak .namedReport = 8/25 ∧ receipt.physical semantics weak .namedReport = 0
```

Validation from the repository root uses `cd lean && lake build`, `cargo test --test weakening_table --test hearing_floor --test calculus_tests`, and, with the speech models, `cargo test --release --test hearing_floor -- --ignored`. Both the top-parse and individual-mass audit mutations run as part of the default Lean target.


### Known holes in the checker

From the Grok audit ([reviews/06](../reviews/06-grok-adversarial-wave2-audit.md), section 2), still open: a fixture is assumed to be operated only from its own room, so someone reaching in from a doorway is never a candidate; a view that frames only a far room's landmark is taken as a view from that room; a register reset that the resident did not see leaves a false zero watch; a "who" question is matched without a majority over more than the six best parses.
