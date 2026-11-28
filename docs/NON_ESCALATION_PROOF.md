# Non-escalation of resident testimony

A receiver can cite a reading the speaker never intended. On the two-reading Russian witness, checking only за́мок (castle) lets the listener cite замо́к (lock) with confidence `9/20`, even though the witness never saw a lock. Checking every citable reading blocks that utterance. An explicit lie instead leaves the speaker and receipt number in its causal history.

The Lean model proves two bounds. A listener decision obeys the likelihood-ratio bound of the physical observation channel. A licensed claim at a specified evidential depth also obeys a semantic bound on what its ancestors observed and transmitted. The latter depends on the admission policy. Ordinary stochastic postprocessing still satisfies the likelihood-ratio inequality when the top-only policy manufactures semantic warrant.

## Physical model and channel

A finite row is a tree of point masses and binary rational splits. Each split carries proofs of nonnegativity and normalization. Duplicate leaves contribute to the same outcome's mass. Binding rows composes kernels, and expectation computes an exact weighted sum. The proof of `Dist.lr_of_atoms` expands an arbitrary nonnegative test in the finite basis of point indicators on the union of both rows' leaves. An entrywise bound on input likelihoods therefore survives every subsequent kernel, including a resident policy that chooses its next claim from its own book.

`sensoryCone` projects a world to a resident's physical stimulus. Location gates the event, illumination and inspection gate the die mark, and illumination and acquaintance gate the coat. The detector independently erases a quarter of in-cone stimuli. Out-of-cone events generate no stream element. The non-interference hypothesis compares the **joint distribution of the entire in-cone stimulus sequence**, allowing correlated histories. The proof factors a separate event-by-event observation implementation through this projection. Its memory fold starts with an explicit acquaintance list. The mutation reads the hidden official mark during memory construction. A Boolean test on the resulting memory distinguishes two worlds with identical observation rows.

`Channel.receive` composes realization with acoustic reception. `Channel.speech` composes this with parsing, including an unresolved outcome. The speaker audits every reachable receiver lattice and every citable reading on that lattice. Duplicate parse paths add before thresholding. A very rare clear lattice can still license a reading when received. Averaging across lattices before auditing would miss it.

The inclusive hearing threshold is a calibration policy. `tauHear` is the largest unconditional probability of any resolved false assertion when the same acoustic receiver and parser process silence. A reading must also have positive support. In the mutation's noise row a false castle reading has mass `7/25` and unresolved noise has `18/25`. This produces the requested 0.28. Estimating a silence row for a deployed recognizer requires measurements. The DPI itself does not identify a unique operating threshold.

## What confidence means

A book maps a fact and requested evidential depth to a rational ceiling. Direct perception credits observed facts. A speaker advertises a strength between zero and one. The gate checks that strength for each admitted reading at its advertised depth. A listener receives that strength times the unconditional parse mass **on the received lattice**. Unidentified testimony can only license anonymous or dubitative claims. Known-source testimony can license named reports. Neither can license direct observation.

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

On this branch, consumers can use `gorodok::calculus::{check_proof, check_deduced_claim}` with ordinary `InhabitantPercept` values. The legacy town auditor still dispatches `EvidenceTerm::Deduced` to `epistemic::verify_deduction`, including its old single-glimpse `ExclusiveAccess` branch. The new checker is the verified Rust entry point described here. Switching that older dispatch requires a shared-file edit in `src/epistemic.rs`. The Lean results describe the finite model. They do not certify the Rust recognizer or the legacy town gate.

## Lean signatures and axiom census

All declarations below live in namespace `Gorodok`. The default Lake target imports the mutation guards and pins the exact `#print axioms` output for the public results with `#guard_msgs`. Every printed dependency list is `[propext, Classical.choice, Quot.sound]`. The development uses Lean 4.36.0 and Std, with zero custom axioms or unfinished proofs.

### Finite

```lean
theorem Dist.lr_of_atoms [DecidableEq α] (a b : Dist α) (c : Rat)
    (h : ∀ x, a.mass x ≤ c * b.mass x) : Dist.LRBound a b c

theorem Dist.postprocess_lr {a b : Dist α} {c : Rat} (h : Dist.LRBound a b c) (k : RowStochastic α β) :
    Dist.LRBound (a.bind k) (b.bind k) c
```

### Observation

```lean
theorem history_noninterference (r : Resident) (e : ResidentEndowment)
    (a b : Dist (List WorldState))
    (h : Dist.SameLaw (a.map (stimulusHistory r)) (b.map (stimulusHistory r))) :
    Dist.SameLaw (a.bind (observeHistory r)) (b.bind (observeHistory r)) ∧
    Dist.SameLaw ((a.bind (observeHistory r)).map (memoryFold e))
                 ((b.bind (observeHistory r)).map (memoryFold e))

theorem worldInjectedSealMark_leaks (r : Resident) (e : ResidentEndowment) :
    let a := uninspected false
    let b := uninspected true
    sensoryCone r a = sensoryCone r b ∧
    observeKernel r a = observeKernel r b ∧
    ¬ Dist.SameLaw ((observeKernel r a).map (fun p => worldInjectedMemory a e [p]))
                   ((observeKernel r b).map (fun p => worldInjectedMemory b e [p]))
```

### ChannelDPI

```lean
theorem auditAllCitable_iff (c : Channel) (s : Book) (u : Claim) :
    auditAllCitable c s u = true ↔
    ∀ l ∈ (c.receive u).support, ∀ q, citable c l q = true → Warrant s q u.strength

theorem honest_chain_non_escalation (e : Evidence) (ok : Admitted auditAllCitable e)
    (honest : e.auditLog = []) (p : Fact) (d : Depth) : e.licensed p d ≤ e.physical p d

theorem lie_isolated_to_commitment (e : Evidence) (ok : Admitted auditAllCitable e)
    (p : Fact) (d : Depth) (excess : e.physical p d < e.licensed p d) :
    ∃ receipt : LoggedLie, receipt ∈ e.auditLog

theorem composed_warrant_bound (r : Resident) (w : WorldState) (steps : List Send)
    (p : Fact) (d : Depth) :
    (experiment r steps w).expect (fun t => t.licensed p d) ≤
    (experiment r steps w).expect (fun t => t.physical p d)

theorem physical_channel_lr (r : Resident) (a b : WorldState) (ratio : Rat)
    (h : Dist.LRBound (observeKernel r a) (observeKernel r b) ratio) (steps : List Send) :
    Dist.LRBound (experiment r steps a) (experiment r steps b) ratio

theorem listener_decision_dpi (r : Resident) (a b : Dist WorldState) (steps : List Send)
    (ratio : Rat)
    (input : ∀ x, (a.bind (observeKernel r)).mass x ≤ ratio * (b.bind (observeKernel r)).mass x)
    (decision : Evidence → Bool) :
    (a.bind (experiment r steps)).expect (fun e => if decision e then 1 else 0) ≤
    ratio * (b.bind (experiment r steps)).expect (fun e => if decision e then 1 else 0)
```

### Mutations

```lean
theorem top1_only_audit_escalates_unbacked_claim :
    tauHear splitParonym = 7/25 ∧
    Admitted auditTop1Only lockReceipt ∧ lockReceipt.auditLog = [] ∧
    ¬ Admitted auditAllCitable lockReceipt ∧
    lockReceipt.licensed .lock .namedReport = 9/20 ∧
    lockReceipt.physical .lock .namedReport = 0 ∧
    ¬ NoEscalationAt lockReceipt .lock .namedReport
```

Remote validation from the lane root uses `cd lean && lake build` and `cargo test --test calculus_tests`. The axiom guards and both mutation checks run as part of the default Lean target.
