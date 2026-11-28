# Non-escalation of resident testimony

A receiver can cite a reading the speaker never intended. On the two-reading Russian witness, checking only за́мок (castle) lets the listener cite замо́к (lock) with confidence `9/20`, even though the witness never saw a lock. Checking every citable reading blocks that utterance. An explicit lie instead leaves the speaker and receipt number in its causal history.

The pooling witness has three resolved readings. An unrelated assertion has mass `17/25` and the speaker can back it. Two readings about Fyodor opening a chest have mass `4/25` each. One adds a key, the other a shop. Both entail the imperfective claim about Fyodor and the chest. That claim has zero exact parse mass and `8/25` entailed mass, which clears the silence threshold of `7/25`. Auditing the individual hypotheses admits a lie-free utterance and gives the listener `8/25` named testimony against zero physical support. The pooled audit rejects it.

The Lean model proves two bounds. A listener decision obeys the likelihood-ratio bound of the physical observation channel. A licensed claim at a specified evidential depth also obeys a semantic bound on what its ancestors observed and transmitted. The latter depends on the admission policy. Ordinary stochastic postprocessing still satisfies the likelihood-ratio inequality when the top-only policy manufactures semantic warrant.

## Physical model and channel

A finite row is a tree of point masses and binary rational splits. Each split carries proofs of nonnegativity and normalization. Duplicate leaves contribute to the same outcome's mass. Binding rows composes kernels, and expectation computes an exact weighted sum. The proof of `Dist.lr_of_atoms` expands an arbitrary nonnegative test in the finite basis of point indicators on the union of both rows' leaves. An entrywise bound on input likelihoods therefore survives every subsequent kernel, including a resident policy that chooses its next claim from its own book.

The theorem parameters are the population `R`, proposition symbols `P`, waveform values `W`, lattice values `L`, world states, physical stimuli, and percepts. Each kernel row has finite support. The types themselves may be infinite. Acoustic encoders can use PCM16 sample buffers and receivers can use 50 Hz lattice representations. The proofs use decidable equality on propositions for the executable audit and on percepts for the pointwise likelihood-ratio hypothesis. Resident, waveform and lattice equality need no decision procedure.

`SensoryProjection R World Stimulus Percept` supplies a resident-local cone, a stochastic sensor acting only on its resident and stimulus, and an out-of-cone percept for a single observation. Out-of-cone events generate no history element. `history_noninterference` compares the joint distribution of whole stimulus histories, including correlations between times. The proof factors the event-by-event observer through the sampled stimulus stream. Memory starts from an explicit acquaintance list and reads observations through a function of the percept alone. The two-resident seal example in `Mutations.lean` instantiates this interface. Its injected memory reads an uninspected official mark and distinguishes two worlds with the same physical observation row.

`Weakening P` enumerates the consequences of each individual proposition. Membership defines entailment, and the interface requires proofs of reflexivity and transitivity. The executable gate requires finitely many weakenings per parsed fact. It never enumerates the town's whole language. The same semantics applies at every hop. In the frame example, forgetting completion or an object, instrument, or place detail preserves subject, predicate, and polarity.

`entailedMass sem row q` integrates an indicator over the complete parse row. A resolved parse contributes its probability once when it entails `q.fact` and its depth can weaken to `q.depth`. An unresolved parse contributes zero and retains its probability in the row. Direct and anonymous readings can count together toward anonymous testimony. Only the direct one counts toward a direct claim. The event grows monotonically under further weakening. The gate considers each reachable receiver lattice separately. Its numerical citation test requires positive mass and an inclusive threshold. `mem_targets_of_positive` proves that every positive-mass target is in the finite enumeration, including weakenings absent from raw parse support.

`tauHear` takes the maximum **pooled** event probability on the channel's silence control, using the same entailment and depth rules. The homograph control gives `7/25` to one false assertion and `18/25` to unresolved noise. A separate control pools two `4/25` false readings and raises the threshold to `8/25`. Calibration for a deployed recognizer would require its measured silence row.

In the audio lane, Rust's `contributes_to_testimony` groups speaker-side candidate readings by predicate, subject, and polarity. The listener's `verify_testimony_backing` sums the readings compatible with the requested slots, aspect, and source. The Lean gate checks the target of each pooled event directly. The depth model records identified versus anonymous transmission. Name-specific voice recognition and the deployed parser are outside this finite-kernel proof.

## What confidence means

A book maps a fact and requested evidential depth to a rational ceiling. Direct perception credits observed facts and their licensed weakenings. A speaker advertises a strength between zero and one. The gate checks that strength for each admitted reading at its advertised depth. A listener receives that strength times the pooled entailed mass **on the received lattice**. Unidentified testimony can only license anonymous or dubitative claims. A ticket also supports its logical weakenings at the same strength. Known-source testimony can license named reports. Neither can license direct observation.

`Evidence.physical` recomputes the ceiling using physical evidence at the leaves and the same parse weights along the cited path. It ignores every speaker's advertised strength. Pooling receipts of one resident takes a maximum, so correlated copies cannot accumulate as independent samples. A shared DAG can be unfolded into this tree without changing either ceiling. Its log enumerates ancestor receipts and may repeat a shared ancestor. It contains no unrelated town events.

`honest_chain_non_escalation` compares both ceilings at **every particular admitted ticket**, including pooled tickets. `composed_warrant_bound` integrates that result under a world observation followed by arbitrarily many adaptive sends. The receiver can select its citation after seeing the lattice. Lattice probabilities enter this integration once and the parse probability enters the ticket once. `listener_decision_dpi` separately bounds the two probabilities of any Boolean listener decision under two world hypotheses. Its cross-multiplied form also covers zero denominators. For positive denominators, multiplying a likelihood ratio by fixed prior odds gives the corresponding posterior odds bound.

`Mutations.lean` checks the all-parse/top-only switch with executable guards. It also constructs a logged violation blaming receipt 17, and a lawful two-hop example retaining `3/4 × 3/4 = 9/16` as anonymous testimony after source identification is lost.

## Rust proof checker

The public entry point is `check_proof(log, endowment, term) -> Result<Judgement, ProofError>`. The judgement contains a formula, its explicit trust assumptions, and its latest source sequence. Hypotheses live in a lexical proof context and must be discharged. `check_deduced_claim` checks polarity, subject, predicate, aspect, object and every ancillary claim slot against the conclusion. It returns the assumptions with that conclusion.

| Rule | Evidence and conclusion |
| --- | --- |
| `PerceptLeaf` | Indexes a single local percept and checks its sequence tag. Action extraction uses the transition's actor cue, completion status and target. Naming requires a clear face and acquaintance. Object facets require a unique visible match and the projected optical evidence. A missing loupe-resolved mark stays missing. |
| `EndpointStateChange` | Ordered closed/open or sealed/unsealed observations of a surveyed fixed object yield an existential event. A fixed landmark identifies the image's source room. The observer's own place can differ. |
| `CounterDelta` | Two readings of one surveyed non-resetting, continuously running portal register yield the checked differences in entries and exits. A resident sees its physical display as an ordinary legible inscription containing two unsigned totals separated by a slash. Decreasing totals, a difference larger than a 16-bit count, and unreadable displays fail. The calibrated-register assumption remains in the judgement. |
| `SoundRoomExclusion` | Requires a complete, bright, named starting census in the fixed object's surveyed room. Sorted unions of zero-crossing intervals must cover the window on every portal, including touching boundaries. The suspect must be present. Every other candidate needs a matching elimination. |
| `RoleExclusion` | A candidate outside an explicitly exhaustive role cast cannot perform its event. This records the cast assumption. |
| `CoPresentWitnessing` | Checks the identified second witness, event, time, illumination, shared view and recognition capability. Under an actor hypothesis it can prove what the witness would have known. For a physically derived disjunction it recomputes the visible cast before issuing possibility claims. |
| `ImpliesIntro`, `Hypothesis`, `AndIntro`, projections, `ExcludeAlternative` | Introduce scoped counterfactuals, compose proofs, and eliminate a disjunct with its exact negation. Proof composition unions assumptions. |
| `IgnoranceAnnouncementElim` | Matches the resident and full embedded formula of a checked implication against a subsequent question or ignorance reply. It records `Trust(speaker)`, including the information-seeking and recall assumptions, and derives the negation of the hypothesis. |
| `BindIgnoranceReply` | Binds «не знаю» or «я ещё не знаю, кто» to the immediately preceding focused question. Both speakers come from the perceived speaking faces. A conservative lower bound on matching path mass distinguishes an audible ignorance reply from another evasion such as «поглядим». |

The room model assumes an exhaustive panoramic survey when its fixed landmark and all faces are visible. Its genesis configuration specifies stationary landmarks, fixed locally operated objects, the complete portal roster, calibrated continuous registers and any known cast. These are part of the puzzle's physics and appear as judgement dependencies. Installing or simulating a physical crossing register is a world-producer responsibility. Ordinary visual snapshots alone never manufacture a continuous watch.

An endpoint change locates an opening somewhere in a window. An alibi covering that window can exclude an actor. A midpoint alibi is admissible when an additional checked completed action localizes the operation at that instant. All candidates’ alibis must cover that same event. Without that timing evidence a single sighting elsewhere is insufficient. The two-witness example needs no interval alibi. One guard saw a coat shared by two suspects. The other would have recognized Anna. Her later admission of ignorance eliminates Anna, leaving Boris. Removing the second guard's view, changing the question, or replacing her answer with an evasion breaks the derivation.

### Runtime integration boundary

`EpistemicAuditor` dispatches `EvidenceTerm::Deduced(ProofTerm)` to `gorodok::calculus::check_deduced_claim` for honest assertions and deduced lie anchors. It uses the speaker's local prefix and personal endowment; the old `DeductionRule` enum is gone. Miratives require new evidence after the prior expectation. A resolved nick or broken wax remnant can establish an impersonal historical seal break, not a time window for naming its perpetrator. A changed resolved impression on a surveyed fixed container can establish an endpoint change. Merely seeing wax unlike an official die does not establish who broke a seal.

The auditor test `naming_an_unseen_opener_requires_every_portal_over_the_entire_window` exercises the public utterance API: the same claim fails with a glimpse, a missing portal or a shortened watch, and succeeds with both complete zero-crossing registers. The Lean results describe the model and its hypotheses; they do not certify Rust, the speech models, or the physical completeness of a supplied room survey.

## Lean signatures and axiom census

The default Lake target imports the executable mutations and checks the exact `#print axioms` output for all 30 public theorems with `#guard_msgs`. This includes the original eleven guards. Each theorem reports exactly `[propext, Classical.choice, Quot.sound]`. The development uses Lean 4.36.0 and Std.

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

theorem lie_isolated_to_commitment [DecidableEq P] (sem : Weakening P)
    (e : Evidence R P W L) (ok : Admitted sem (auditAllCitable sem) e)
    (p : P) (d : Depth) (excess : e.physical sem p d < e.licensed sem p d) :
    ∃ receipt : LoggedLie R, receipt ∈ e.auditLog

theorem composed_warrant_bound [DecidableEq P] (sem : Weakening P)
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

Remote validation from the lane root uses `cd lean && lake build` and `cargo test --test calculus_tests`. Both the top-parse and individual-mass audit mutations run as part of the default Lean target.
