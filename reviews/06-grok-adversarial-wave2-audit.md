# Adversarial audit: gorodok Wave 2

Auditor: Grok (session scratch `grok_audit_box`). Scope is the files named in the brief. No `lake`, no `cargo`, no source edits. Proof scripts were read, not re-elaborated. Arithmetic that the file discharges with `decide +kernel` was recomputed by hand on the cited rationals. `PhonemeLattice` / `PrivateMemory` / `RussianLexicon` are used by the Rust in this box and are **not defined here**; divergence notes stay inside what these files actually do.

Status: sections 1–4 written. No `lake` / `cargo`. `Phone`, `PhonemeLattice::sequence_log_prob`, and `transmit_sampled` are not in this box; claims about them are marked as such.

---

## 1. Lean 4.36.0 non-escalation and DPI

Files: `lean/Gorodok/Finite.lean`, `lean/Gorodok/Observation.lean`, `lean/Gorodok/ChannelDPI.lean`, `lean/Gorodok/Mutations.lean`, `lean/Gorodok.lean`.

### 1.1 What actually holds

These statements match their proofs, and the proofs are not circular:

- `factor_observation` (`Observation.lean:45–51`) is a real factorization: `observeHistory` skips `cone = none` and otherwise samples `observeKernel`, which is exactly `sampleStream` on `stimulusHistory`.
- `history_noninterference` (`Observation.lean:53–63`) is that factorization pushed through `Dist.SameLaw.bind`. If two world-history laws agree on the in-cone stimulus list, they agree on percept lists and on `memoryFold`. The hypothesis is not the theorem in disguise. `worldInjectedSealMark_leaks` (`Mutations.lean:50–61`) is the witness that the hypothesis is necessary: `uninspected false` and `uninspected true` have the same cone and the same kernel (the die mark is not inspected), and a fold that closes over `w.officialSealMark` separates them. Expectation of the injected bit is `0` vs `1`.
- `honest_chain_non_escalation` (`ChannelDPI.lean:261–285`) is the real checker theorem. On a `hear` node with `receipt = none`, `Admitted` forces `auditAllCitable` (`ChannelDPI.lean:244–246`). `auditAllCitable_iff` (`188–200`) turns that into `utterance.strength ≤ sender.licensed(cited fact, cited depth)`. The inductive hypothesis lifts sender licensed to sender physical. Both sides of the hear case are `Hop.credit` (`225–228`) with the same boolean condition, so the inequality is that bound times `entailedMass ≥ 0`.
- `entailedMass` (`102–103`) is an expectation of a 0/1 indicator, so two derivations of the same parse outcome are not double-counted. `mem_targets_of_positive` (`138–161`) puts every positive-mass target into `targets`, which is what stops a citable weakening from hiding off `Parse` support. The pooling mutation is the control: marginal masses `4/25` sit under `tauHear = 7/25`, while `entailedMass(weak) = 8/25` (`Mutations.lean:252–260`). Hand check: `8/25 · 1/2 = 4/25` each for `key` and `shop`; both are sublists of `weak` (`200–204`, `216–218`); silence row gives anchor `7/25` (`232–234`). `8/25 ≥ 7/25`.
- `top1_only_audit_escalates_unbacked_claim` (`Mutations.lean:118–127`) is a real attack on `auditTop1Only`, not a hole in `auditAllCitable`. Ambiguous row is castle `11/20`, lock `9/20`. `strongest` (`80–85`) keeps castle. Speaker saw castle only (`109`). Citation is lock (`111–113`). `9/20 ≥ 7/25`, so lock is citable, `licensed(lock, namedReport) = 9/20`, `physical = 0`. Full audit rejects because lock is a target and is not warranted. `Realize` ignores the claim (`98`), so every utterance hits this same row: a strength-1 castle claim is refused by the full gate unless the book also warrants lock. The bad receipt is hand-built; `send` (`302–307`) will not emit it.

`lie_isolated_to_commitment`, `composed_warrant_bound`, and `listener_decision_dpi` are proved for a thinner claim than their names.

### 1.2 `lie_isolated_to_commitment` does not isolate a commitment

```287:293:lean/Gorodok/ChannelDPI.lean
theorem lie_isolated_to_commitment (e : Evidence R P W L) (ok : Admitted sem (auditAllCitable sem) e)
    (p : P) (d : Depth) (excess : e.physical sem p d < e.licensed sem p d) :
    ∃ receipt : LoggedLie R, receipt ∈ e.auditLog := by
  cases h : e.auditLog with
  | nil => exact False.elim ((Rat.lt_iff_le_and_not_ge.mp excess).2
      (honest_chain_non_escalation sem e ok h p d))
  | cons x xs => exact ⟨x, by simp⟩
```

This is the contrapositive of the honest-chain inequality plus “a nonempty list has a head.” It does not say:

- the excess is on the fact that was lied about,
- other facts stay unescalated,
- the receipt names the spoken proposition,
- the logged resident is the resident who chose the false cite.

`LoggedLie` is `(speaker, receipt : Nat)` (`248–251`). The `Nat` is chosen by whoever builds the term. The example at `Mutations.lean:138–146` uses `some 17` and gets `auditLog = [⟨false, 17⟩]` with `licensed(lock) > physical(lock)` while `Admitted` holds under the **full** gate. `Admitted` (`244–246`) is `receipt.isSome ∨ gate …`. A lie receipt skips `auditAllCitable` entirely.

The logged speaker is `s.owner` (`256`), and `Evidence.owner` of a `hear` is `hop.listener` (`215–218`), not the agent who picked `Hop.reading`. On a second hop the blame bit sticks to the previous listener.

Excess propagates through later honest relays. `send` always writes `receipt = none` (`306`) and gates on `e.licensed`, not `e.physical` (`303–304`). A hand-built lie inflates `licensed`. A later `send` proposes against that inflated book, passes `auditAllCitable`, and prepends nothing to `auditLog`. The descendant’s numeric book stays above `physical` on the lied-about consequences, and the ancestor receipt still discharges `lie_isolated_to_commitment` for every `(p, d)` that escalated. One unrelated receipt also discharges it for every cell, including cells the lie did not touch.

### 1.3 `licensed` vs `physical`: what is and is not smuggled

```230:238:lean/Gorodok/ChannelDPI.lean
def Evidence.licensed [DecidableEq P] (sem : Weakening P) : Evidence R P W L → Book P
  | .seen _ fs => directBook sem fs
  | .hear _ h _ => h.credit sem h.utterance.strength
  | .pool a b => poolBook (a.licensed sem) (b.licensed sem)

def Evidence.physical [DecidableEq P] (sem : Weakening P) : Evidence R P W L → Book P
  | .seen _ fs => directBook sem fs
  | .hear s h _ => h.credit sem (s.physical sem h.reading.fact h.reading.depth)
  | .pool a b => poolBook (a.physical sem) (b.physical sem)
```

The hear-case receiver book does **not** read the sender’s physical book. It reads `utterance.strength`, the sender-chosen `reading`, the sender-chosen `identified` bit, and `entailedMass` of that one cited reading. The gate consults `sender.licensed` only. Speaker truth enters the receiver’s number only when the gate is actually run against a book that has not already been inflated.

Holes around that design:

1. **`identified` is not a channel output.** `Depth.relay` (`51–55`) maps `direct`/`namedReport` to `namedReport` when `identified = true`, and leaves `namedReport` at rank 1 on every later identified hop. `relay(anonymousReport) = anonymousReport` and `relay(dubitative) = dubitative`. Depth is a four-point collapse, not a hop count. Concrete chain: Alice `seen` castle; Alice→Bob with `identified = true`, cite `⟨castle, direct⟩`; Bob→Carol with `identified = true`, cite `⟨castle, namedReport⟩`. Carol’s book is positive at `namedReport` (`relay` rank 1 ≤ 1), same grade as Bob, who heard the witness. Carol can carry a named-report warrant for a two-hop relay. Both `licensed` and `physical` use the same `relay`, so `honest_chain_non_escalation` stays true and still misses the escalation relative to hop-counting testimony.

2. **`Send.cite` and `Hop.listener` are unchecked data.** `send` (`302–307`) stores `s.cite l` and `s.listener` with no tie to `Parse l` beyond the later `citable` conjunct inside `Hop.credit`. `pool` (`246`) only requires `a.owner = b.owner`, and the owner of a `hear` is the declared listener. Two hears addressed to the same listener pool by `max` (`223`) even if the senders differ. `max` does not invent a conjunction the weakenings do not already have (`key` and `shop` do not pool into a frame that has both instrument and place). The missing check is authenticity of `listener` / `identified`, not the `max`.

3. **`Weakening` is an oracle.** `refl` and `trans` are fields the caller supplies (`84–87`). `directBook` (`220–221`) gives strength `1` at **every** depth to every consequence. A `consequences` function that returns the whole alphabet makes one seen fact warrant every claim. Nothing in the development proves a particular `Weakening` matches the Rust lexicon. `exactFacts` and `Pooling.semantics` are the only instances, and the latter is sublist-weakening of a record (`207–213`), which is transitive. The security theorems quantify over all oracles.

4. **Silence ties are citable.** `reaches` (`168`) is `0 < mass ∧ threshold ≤ mass`. `tauHear` (`164–166`) is the max silence `entailedMass`. A speech reading whose mass **equals** the loudest silence reading is citable and, if the book warrants it, is credited at `strength * mass`. The gate does not require the speech row to beat silence.

5. **Rejection collapses into a miss.** If the gate fails, `send` returns `.pure (.seen listener [])` (`307`). `seenFacts none = []` (`Mutations.lean:36–39`). `Admitted` for `seen` is `True` (`243`). A downstream rule that reads “`seen` with an empty fact list” cannot tell “audit refused this utterance” from “the sensor returned `miss`.” Both books are identically zero, so the numeric theorem is silent. The trace is not.

6. **`composed_warrant_bound` never sees an adversary.** `experiment` (`339–340`) starts at `.seen r (facts percept)` and only runs `send`, which only writes `receipt = none`. `replay_clean` (`328–335`) preserves `Clean`. The expectation bound (`342–349`) is pointwise on that support via the honest chain. A term with a lie receipt is outside the quantifier. `listener_decision_dpi` (`356–367`) post-processes the same `experiment`. It bounds world→percept leakage for decisions on honest replays. It does not bound a listener who reads `licensed` on a term someone else assembled.

### 1.4 DPI hypotheses that are vacuous on the interesting worlds

`physical_channel_lr` (`351–354`) and `listener_decision_dpi` need a finite likelihood-ratio bound on the percept channel.

`sensor` (`Mutations.lean:34–35`) is `3/4 · pure (some s) + 1/4 · pure none`. For `s ≠ s'` the atom `some s` has mass `3/4` under one world and mass `0` under the other. No `Rat` ratio satisfies `3/4 ≤ ratio * 0`. `lr_of_atoms` (`Finite.lean:144–156`) is a correct finite-alphabet lemma, and `Dist` trees are finite, so the finite-support story is real. The lemma simply does not apply to two worlds whose in-cone stimuli differ. The only worlds with a finite ratio are worlds that already share the same stimulus (ratio `1` after the shared sensor) or worlds outside the cone (`sensoryCone` returns `none`, kernel is `pure miss`). Naming the corollary `listener_decision_dpi` overclaims: listener decisions are ratio-bounded only where the cone already hid the difference.

Secondary thin spots in the same theorem:

- The bound is `P_a(decision) ≤ ratio · P_b(decision)` for a fixed `Bool`, not a total-variation or advantage bound. If `P_b` is tiny the right-hand side exceeds `1` and says nothing. `ratio ≥ 1` is forced when both laws are probability distributions and the atom hypothesis holds, because the constant-`1` test yields `1 ≤ ratio`.
- `experiment` is one `observeKernel` shot, not `observeHistory`. A resident who folds a list of percepts is outside this corollary. `history_noninterference` does not talk about likelihood ratios at all.
- `facts : Percept → List P` is a pure function of the percept. That is the right Markov cut. It is also why a false-positive percept cannot appear: `sensor` never flips `castle` into `lock`. Rust CTC does.

`history_noninterference` itself is conditional. It does not say “secrets outside the cone are hidden” until the caller proves `SameLaw` of the stimulus histories. Out-of-cone **gaps are deleted**, not emitted as `miss` (`observeHistory`, `Observation.lean:39–43`, versus `observeKernel` `28–31` which does emit `miss`). The length of the percept list equals the number of in-cone hits. Two histories with the same in-cone stimuli in the same order match even when the secret changed the number of occluded steps. That is the stated model. It is not a proof about the Rust percept log, which stores `PerceptSeq` indices and `place_cue` (`epistemic.rs` eyewitness path).

### 1.5 Where the finite model diverges from `EpistemicAuditor`

There is no extraction, no shared inductive, and no theorem that mentions `PhonemeLattice`. `Gorodok.lean` only prints axioms. Every listed theorem depends on `propext`, `Classical.choice`, and `Quot.sound`. `mem_targets_of_positive` uses `Classical.byContradiction` (`ChannelDPI.lean:141`). This is a classical existence argument about finite `Rat` trees, not a certificate the Rust checker runs.

Concrete semantic gaps:

| Lean | Rust in this box | Escalation consequence |
| --- | --- | --- |
| `tauHear` is the max silence `entailedMass` of that channel (`164–166`). The mutations happen to compute `7/25 = 0.28`. | `TAU_HEAR : f32 = 0.28` (`epistemic.rs:23`) is a global constant. Silence of the actual lattice is never measured. | A lattice whose silence row puts `> 0.28` on a reading is still citable in Rust at `0.28`. The Lean calibration proof does not apply. |
| Full gate refuses the utterance when any citable target is unwarranted. `send` emits nothing useful. | `verify_realization` licenses the **intended** act first (`313`), then `audit_hearing`. If `lattice.retained_mass < TAU_HEAR` the reading audit returns `Ok(())` immediately (`331`). | Alternate readings carried by a low retained mass are never licensed. The symbolic intent still authorizes the lattice. Lean would credit those readings at `0` only when they are not citable; it would not authorize a lattice and skip them. |
| `entailedMass` + `Weakening` pools by semantic consequence and depth rank (`89–90`, `102–103`). | `contributes_to_testimony` (`196–212`) sums posteriors of assertions with the same predicate, subject, and polarity, **ignoring object, instrument, place, aspect, and evidential source**. If the sum clears `TAU_HEAR`, **each** hypothesis must pass `license` (`349–354`). | Speaker-side this is stricter than “license the weakened claim,” and the comment on `193–195` does not match the code. Listener-side `verify_testimony_backing` (`862–876`) is the weakening that Lean proved must be audited as a pool: object, instrument, and place may be dropped (`prop.….is_none()`), and a perfective hearing backs an imperfective retelling. Masses of “opened the chest” and “opened the door” add toward a single object-free claim. That is the `key`/`shop` → `weak` pattern, implemented as the listener rule, with a fixed `0.28` instead of silence-calibrated entailed mass. |
| `physical` is a book the listener’s term still contains. A lie is a receipt on that term. | `AuditGrade` is “invisible to other residents” (`116–126`). `Lie` mode returns `Ok(LoggedLie …)` (`419–429`) and the lattice is the public artifact. `verify_testimony_backing` never reads `LieRecord`. | A neighbor who heard the lattice re-licenses it with `Honest(Testified)` whenever pooled mass `≥ 0.28` (`811–904`). The lie log does not travel. This is speaker-truth (the original lack of warrant) failing to reach the receiver’s gate. Lean’s inequality is about two books on one term; Rust’s receiver does not hold the physical book. |
| `reply` / decision DPI post-processes the whole evidence law. | `reply_to` (`1755`) keeps `hypotheses.first()` only, and only if that posterior `≥ TAU_HEAR`. | Same shape as `auditTop1Only` / `strongest` (`Mutations.lean:80–91`): a second citable reading cannot change the reply. The reply still re-runs `verify_utterance` (`1801`), so this is wrong-question selection, not an unwarranted assertion. It is still a top-1 cut of the kind the mutation shows is incomplete. |
| Cone membership is `ResidentEndowment.acquaintances`, copied by `memoryFold` (`Observation.lean:22–24`) and not enlarged by speech. | `object_known` accepts a speech hypothesis at posterior `≥ 0.15` inside `parse_distribution(lattice, 4)` (`1234–1256`). `person_mentioned_in_log` sums name hypotheses to `TAU_HEAR` (`1276–1283`). `any_acquaintance_with_episode` fires at `≥ 0.20` on beam `4` (`1331–1337`). `seal_facet_ever_observed_or_reported` fires at `≥ 0.18` (`1300–1307`). | The Rust cone grows from hearings below the testimony threshold. A `0.15` beam-4 mention of an object later satisfies `check_referent_closure` (`446–450`). Lean has no such side door. |
| No fabricate operator. A strength above the book fails the gate or is tagged with a receipt. | `LieEdit::FabricateFromKnownRefs` (`997–1001`) rejects only `SealIntact`. Any other proposition whose referents are in the (hearsay-widened) cone is an authorized lattice with a private `LoggedLie` grade. | The listener path above then treats that lattice as ordinary testimony. |

Smaller Rust cuts that the Lean model does not see:

- `verify_eyewitness` on a negated **perfective** attempt returns `Ok` (`667–671`). A positive perfective is refused as `AspectualOverclaim`; a negative perfective of an action the resident saw in progress is accepted. Lean depth/weakening has no aspect polarity.
- `ExclusiveAccess` and `verify_testimony_backing` look up `MentionId { cue_index: 0 }` (`788–796`, `836–841`) even when the relevant actor is not cue 0. `verify_eyewitness` uses `actor_cue_index.unwrap_or(0)` (`606`). A shifted cue fails closed or hits the wrong prior. Either way it is not the Lean `identified` bit.
- Direct hearing plus `candidate_prob ≥ TAU_MOL_VOICE_ID` (0.52) counts as `NamedReport` mass (`876–879`). Voice error becomes a named source without `LieEdit::FalseAttribution`.
- F32 posteriors vs exact `Rat`. `found_milli: (matched_mass * 1000.0) as u32` (`893`) truncates. A mass of `0.2799` reports `279` against required `280` and is refused; a mass that prints as `0.28` after accumulation of `f32` error can pass. Lean’s `7/25` tie is exact.

### 1.6 Verdict on the Lean claims

`history_noninterference`, the honest-chain inequality, `entailedMass` monotonicity, and the two mutation exhibits are the parts a reviewer can rely on, **inside their hypotheses**.

Do not cite these names as the security property they suggest:

- `lie_isolated_to_commitment` — existence of some `(Resident, Nat)` somewhere in the log.
- `composed_warrant_bound` — expectation bound on lie-free `send` replays from a single percept.
- `listener_decision_dpi` — a likelihood-ratio post-processing lemma that is uninhabited for any two worlds the sensor can actually tell apart.

`licensed` does not copy `physical` into the receiver. Multi-hop testimony is “strength times this hop’s mass,” gated by the sender’s **licensed** book. That misses hop-counting depth, unauthenticated `identified` / `listener`, silence ties, and every Rust path that authorizes a lattice the neighbor will believe without the lie receipt.

---

## 2. Rust natural-deduction calculus

Files: `src/calculus.rs`, `tests/calculus_tests.rs`. Proof terms are untrusted (`calculus.rs:1–2`). Leaves are the only log readers. The spoofs below are closed terms: `check_proof` returns `Ok`, and the conclusion is `Did(Some(innocent), …)` (or a `Not(Did(…))` the exclusion rule eats) while another person can still have done the act. I did not execute them (`cargo` is out of scope). Each one is a term the match arms accept as written.

`check_deduced_claim` (`864–876`) drops `TimeSpan` and place and instrument. A window-long perfective and a point perfective license the same spoken `ClaimProposition`. Every spoof below is speakable as an ordinary episode.

### 2.1 Cast omission pins the only listed coat — the suite already accepts it

`RoleExclusion` (`755–777`) turns `ExistsActor(pred, obj, span)` into `Not(Did(Some(other), pred, obj, Perfective, span))` whenever `other` is absent from `casts[(pred, obj)]`. It does not read a percept about `other`. `SoundRoomExclusion` (`729–752`) treats that `Not` as an elimination of an occupant.

The Open/chest cast in the test endowment is **only Anna** (`tests/calculus_tests.rs:42`). Boris is an acquaintance in the same `тулуп` / `средний`. `each_additional_candidate_requires_an_elimination` (`173–191`) puts Boris in the room at seq 0, next to Anna, counters flat, chest going from shut to open, **no** `CompletedAction` on either of them. `exclusion(full_watch(), [RoleExclusion { other: BORIS }])` is asserted to succeed. The conclusion of that pattern, from the previous test (`158–162`), is:

```text
Did(Some("Анна"), Open, "сундук", Perfective, TimeSpan { 0, 4 })
```

Boris was in the room the whole watched window. He is removed because a table omitted him, not because a counter or an alibi moved him. `TrustAssumption::ExhaustiveCast` is noted and not rechecked. If Boris opened the chest, the term still names Anna. That is the “someone else could have operated the object” spoof, and it is the test’s own happy path.

`PossibleActors` (`415–432`) is the one-step version. An unrecognized actor (`named` fails the clarity cut; the theft fixture uses clarity `0.41`, `tests/calculus_tests.rs:247`) is filtered by coat and stature only. There is **no light check** on this leaf or on `CueSelector::Action` (`354–356`). Facets, occupants, counters, and `CoPresentWitnessing` all consult light (`257–275`, `370`, `399`, `796`). A dark glimpse of a `тулуп` plus a one-person cast is `Did(Some(innocent), …)` with assumption `ExhaustiveCast` only. `alternatives` of a single fact returns that fact (`279–281`).

### 2.2 Who-question does not contain the name it eliminates

`CueSelector::IgnoranceAbout` (`464–517`) parses the lattice with `parse_distribution(lattice, 6)`. For `QuestionKind::Who` the subject used in the match is `None` (`485–488`). The `name` inside the supplied formula is **not** read from the speech. The same acoustics «кто взял суму́» therefore satisfy `IgnoranceAbout(Did(Some(anna), …))` and `IgnoranceAbout(Did(Some(boris), …))`.

`CoPresentWitnessing` (`799–807`) then launders that name into `Knows`:

```799:807:src/calculus.rs
                let observed = |f: &F| {
                    matches!(f, F::Did(who, op, o, a, t)
                    if (*op,*o,*a,*t) == (pred,obj,aspect,TimeSpan::at(*scene))
                    && (who.is_none() || self.named(actor).is_none() || *who == self.named(actor)))
                };
                match &j.conclusion {
                    F::Did(who, ..)
                        if observed(&j.conclusion)
                            && who.is_none_or(|id| recognizes.contains(id)) =>
```

If the face is unrecognized, `named(actor).is_none()` makes **every** hypothesized `who` “observed,” provided `witness_recognition` contains that id. The test endowment lists only Anna (`tests/calculus_tests.rs:28`), so only Anna can be discharged and the remainder Boris looks forced (`294–327`). Extend the guard’s set to `{Анна, Борис}` — the comment on `RoomSurvey.witness_recognition` (`79–81`) says these are faces they can distinguish — and the same log, the same «кто взял суму́», and the test’s own term shape yield both conclusions:

- `exclude_anna` as written (`287–292`) → `Not(Did(Some("Анна"), Take, "сума", …))` → `ExcludeAlternative` → `Did(Some("Борис"), …)`.
- The same term with `theft(BORIS)` in the hypothesis, the `CoPresentWitnessing` event, and the `IgnoranceAbout` cue → `Did(Some("Анна"), …)`.

Neither term is rejected by a leaf. The question never named a suspect. This frames the innocent whenever the witness can recognize both coat-twins and the percept did not.

The unanimity guard does not close this. Matching posterior must be `> 0.5`, and only hypotheses **returned in the top 6** with posterior `≥ TAU_HEAR` (0.28) can veto (`502–514`). A competing assertion at `0.27`, or a seventh hypothesis the beam dropped, does not block. `IgnoranceWords` (`441`) is the same border: best-path mass `> 1 - TAU_HEAR` (0.72) leaves `0.28` of the lattice unchecked, and only the Viterbi phone string is compared (`447–454`). «я ещё не зна́ю, кто» is accepted by `an_explicit_ignorance_reply_…` (`433–435`) and is an evasion, not a denial of a named disjunct.

### 2.3 Vacuous `Implies` lets that ignorance delete a different occupant

`ImpliesIntro` (`535–542`) does not require the body to use the hypothesis. `IgnoranceAnnouncementElim` (`630–638`) does not require `h` and `psi` to be the same formula. It only requires a proved `Implies(h, Knows(speaker, psi))`, an `AnnouncedIgnorance(speaker, psi, t)` with `latest < t`, and then concludes `Not(h)`.

So a body that proves `Knows(guard, Did(Some("Анна"), Take, "сума", point))` from a real co-present leaf, wrapped in a hypothesis the body ignores:

```text
IgnoranceAnnouncementElim {
  conditional: ImpliesIntro {
    hypothesis: Did(Some("Борис"), Open, "сундук", Perfective, window), // h, unused
    body: CoPresentWitnessing { scene: bag_scene, witness: "Марфа",
            event: PerceptLeaf(bag_scene, Action) }  // concludes the bag Did, not h
  },
  announcement: PerceptLeaf(question, IgnoranceAbout(Did(Some("Анна"), Take, "сума", point)))
}
```

`Who` matching (`485–498`) lets the bag question serve as ignorance of Anna-and-the-bag. The consequent matches. The conclusion is `Not(Did(Some("Борис"), Open, "сундук", Perfective, window))`. `SoundRoomExclusion` (`731–735`) accepts that `Not` as Boris’s elimination from the **chest** window. Anna, still in `remaining`, becomes `Did(Some("Анна"), Open, "сундук", …)`. The words, the `Knows`, and the deleted occupant are three different propositions. `Trust(speaker)` is inserted (`637`) and does not repair the mismatch.

`BindIgnoranceReply` (`572–580`) makes the speaker swap explicit: the reply at `q+1` contributes only `HeardIgnoranceWords`, and the formula `phi` is copied from the question. Adjacency of sequence indices is the only relevance check. The test (`398–437`) records this on purpose: Boris asks, the guard says «я ещё не зна́ю, кто», and `Trust` lands on the guard. The same adjacency binds an evasion about an unresolved who-question to whatever `Did(Some(name), …)` the term puts in the cue.

### 2.4 Portal watches are two inscriptions and a shared label

`CounterDelta` (`585–602`) subtracts the two endpoint readings. It never looks at the frames in between. A register that moves `8/3 → 9/4` and is reset to `8/3` before the second leaf has `entries = 0`, `exits = 0`. `checked_sub` (`590–593`) rejects a downward reset and accepts a reset that restores the displayed pair. The “non-resetting” sentence (`calculus.rs:72`) is not a premise. The leaf only inserts `TrustAssumption::ContinuousRegister` (`407`).

`SoundRoomExclusion` then requires every **listed** portal to be a union of those zero deltas (`693–707`). An unlisted door is invisible. A person who used it is not an occupant change the rule can see, and the sole remaining occupant is named.

Shared portal ids are allowed. The alias check (`387–396`) demands that portal id and display **label** agree across rooms, not the inscriptions. `adjacent_room_surveys_can_share_a_portal_but_cannot_alias_its_counter` (`499–513`) locks the shared-id case in as `Ok`. Cherry-pick: office plaque at seq 0 reads `8/3` and at seq 4 reads `9/3`; the shop survey lists the same `("door", "door counter")` and a shop percept at seq 4 still shows a stale `8/3` under that label, with the shop landmark so `room()` (`299–308`) does not see the office. `CounterDelta` on `(office seq 0, shop seq 4)` is a zero watch on `"door"`. The proof term simply does not cite the office’s seq-4 plaque. Someone entered. The watch says nobody did. `Did(Some(innocent), …)` follows from §2.1’s occupant closure.

`localized_event` (`712–725`) accepts `Did(_, …)` — the actor is discarded — including `Did(None, …)` from an unrecognized `Action` leaf. It shrinks alibis to one instant and the conclusion stays the **full** window (`752`). An impersonal glimpse plus a stale zero-watch names a specific resident for the whole interval.

### 2.5 Adjacent view

`fixtures` are described as “operated only from this room” (`77–78`). No rule locates a body at the fixture. `EndpointStateChange` (`604–628`) only checks that both facet views resolve to the fixture’s room via the landmark. `SoundRoomExclusion` (`664`) takes occupants at `span.start` alone. The accepted term in `a_glimpse_is_not_a_continuous_watch_of_every_portal` (`158–162`) is exactly: Anna is the only face at seq 0, both counters are flat through seq 4, the chest goes shut→open, conclusion `Did(Some("Анна"), Open, "сундук", Perfective, window)`. A person who stayed in the doorway room and worked the lid never enters `candidates`, never increments a listed portal, and is not a possible conclusion. The innocent inside is.

`room()` (`299–308`) will also treat a view that contains only the far landmark as a view **from** that room. A doorway shot that frames the office stove and not the shop clock is an office census. The operator standing behind the camera is not in `actors`.

### 2.6 Verdict

| Attack | Term that the checker accepts | Lines |
| --- | --- | --- |
| Other occupant, omitted from the cast | `SoundRoomExclusion` + `RoleExclusion { other: real }` | `calculus.rs:729–777`, test `173–191` |
| Unrecognized coat, singleton cast | `PerceptLeaf(_, PossibleActors)` | `calculus.rs:415–432` |
| Both twins recognizable, same «кто…» | two `ExcludeAlternative` terms, swap the name | `calculus.rs:485–488`, `799–807` |
| Evasion bound to a name the words don’t say | `BindIgnoranceReply` + `Who` cue | `calculus.rs:572–580`, `502–514` |
| Ignorance about event A deletes occupant B | vacuous `ImpliesIntro` + `IgnoranceAnnouncementElim` | `calculus.rs:535–542`, `630–638` |
| Counter reset or stale twin plaque | `CounterDelta` on the quiet endpoints | `calculus.rs:387–396`, `585–602` |
| Reached in from the next room | the test’s own zero-watch exclusion | test `158–162`, `calculus.rs:77–78`, `664` |

The rules that mention sincerity (`Trust`) and exhaustive survey record an assumption. They are not the missing premise that would tie `h` to `psi`, a Who-question to a name, a cast to the people actually in the room, or a portal id to one physical register read at both ends.

---

## 3. Audio front end and CTC

Files: `src/audio.rs`, `src/audio/ctc.rs`, `src/audio/worker.py`, and the hearing gate in `src/epistemic.rs` (`196–212`, `322–357`). No model weights were run.

An unlicensed reading gets past `audit_readings` in three ways that the code actually implements. Beam truncation is only one of them, and it is the least direct.

### 3.1 `retained_mass < TAU_HEAR` skips the gate while the lattice stays normalized

`audit_hearing` (`epistemic.rs:330–331`):

```rust
if lattice.retained_mass < TAU_HEAR { return Ok(()); }
```

`TAU_HEAR` is `0.28` (`epistemic.rs:23`). `verify_realization` has already accepted the symbolic intent (`313`) before this call. A lattice whose kept mass is `0.279` is returned inside `AuthorizedUtterance` and **no hypothesis is licensed**.

The arcs are not on that absolute scale. `decode_labels` (`ctc.rs:232–246`, `277`, `315`) sets

```text
z = logsumexp of kept path weights
first-arc log_prob = weight - z
retained_mass = min(1, exp(z))
```

`weight - z` is the mass **conditional on the beam**. The same file’s test `retained_mass_counts_every_alignment_of_each_kept_prefix` (`383–416`) asserts both `retained_mass < 1` and `sequence_log_prob(seq).exp() ≈` the absolute brute-force mass. Those two assertions agree only if `sequence_log_prob` (on `PhonemeLattice`, not in this box) multiplies the conditional arc weight back by `retained_mass`. The encoder itself does not.

Consumers in this box already disagree:

| Consumer | Formula | Lines |
| --- | --- | --- |
| Lattice arcs | `(weight - z)` conditional | `ctc.rs:277` |
| `IgnoranceWords` | `exp(viterbi - forward) * retained_mass` | `calculus.rs:441` |
| `audit_readings` | raw `parse_distribution` posterior, and it never runs when `retained_mass < 0.28` | `epistemic.rs:331–338`, `349–354` |
| `verify_testimony_backing`, `reply_to` | same posteriors, no `retained_mass` factor | `epistemic.rs:875`, `1755` |

So a one-path lattice with absolute mass `0.27` is stored with first-arc log-prob `0` (conditional `1`). The speaker gate returns `Ok`. A listener who parses arcs sees posterior `1 ≥ 0.28` and may repeat it (`verify_testimony_backing`) or answer it (`reply_to`). The absolute-mass test and the conditional arcs cannot both be what that listener uses. Either way the early return is a hole: the readings are in the lattice and were not passed to `license`.

When `retained_mass ≥ 0.28` the audit does run, but `contributes_to_testimony` (`196–212`) only forces `license` if the **sum of posteriors sharing predicate, subject, and polarity** is `≥ 0.28`. An unlicensed assert at posterior `0.27` with a different predicate is skipped and remains in the lattice. `object_known` later accepts a speech hypothesis at `≥ 0.15` on a beam of 4 (`1234–1237`). The open interval is concrete:

```text
0.15 ≤ posterior < 0.28
```

licenses the object into the cone (`check_referent_closure`, `446–450`) and does not license the claim. Section 1’s side door is fed from here.

### 3.2 Equal multi-scalar splits park that posterior under the threshold

`compose` (`ctc.rs:134–197`) gives every spelling of one scalar run the same conditional weight, `lp - ln(N)`. For `t` + `s` the options are `T+S`, `Tj`, and `Ts` (`145–168`). The test `overlapping_ts_spellings_share_one_scalar_probability` (`364–380`) locks each at `1/3`. A following `ʲ` drops the joined affricate and leaves two options (`156–168`).

Let the forward mass of the scalar alignment be `m`.

- Three-way: each spelling has `m/3`. If `0.28 ≤ m < 0.84`, the scalar event is heavy enough to matter and **each spelling is under `0.28`**.
- Two-way (softened): the same dodge is `0.28 ≤ m < 0.56`.
- Cone vs gate: `m/3 ∈ [0.15, 0.28)` when `m ∈ [0.45, 0.84)`. The unlicensed spelling enters `object_known` and not `audit_readings`.

`t` + `s` + `ʲ` never produces a soft affricate. The mass is only `T` + softened `S`, or a bare `Tj` (`162–165`). A lexicon entry that needed the affricate is absent; whatever word `Tj` or `T+Sʲ` parses as carries half of `m` with no separate audit of the missing spelling.

Length and palatalization are not splits. They **donate the whole mass** to one phone (`170–180`):

- `(Sh, "ː" | "ʲ")` and `(Sj, "ː")` become only `Shch`.
- `(p, "ː")` on a segmental phone becomes `p`. The long reading is deleted.
- `(p, "ʲ")` becomes only `soft_counterpart()` when that differs.

A long-vowel word and its short pair, or `ш` and `щ`, stop being two readings. The survivor keeps `m`. If the survivor is the licensed homophone and the erased one was the unlicensed word the scalars actually emitted, `audit_readings` never sees the unlicensed word. `scalar` (`100–126`) maps an unknown token to `Noise` (`unwrap_or(Noise)`), so a symbol missing from the match table donates its alignment to a noise phone instead of leaving it in the residual.

Word-internal `▁` blocks the join, because the next run is `WordBreak` and the affricate match fails (`144–151`, `116`). The prefix beam can drop `▁` before `compose` runs. Adjacent `t` and `s` from two words then take the three-way split. That is the cross-boundary affricate.

### 3.3 `KEEP = 32` drops mass without ranking the spellings

`candidates` (`ctc.rs:16–53`) is a real prefix beam: sort by logsumexp, then `truncate(32)`. Strings that fall out are not recovered. `align` recomputes forward mass only for survivors (`57–97`, `225–226`). The test at `383–416` is this fact: `retained_mass` is the brute-force mass of the **kept** phone strings, and it is allowed to be `< 1`. The unaudited residual is `1 - retained_mass` by construction. A competitor the beam cut never reaches `parse_distribution`, so `audit_readings` cannot reject it. The authorized lattice is whatever survived. If that survivor is a licensed homophone of a cut unlicensed word, the gate passes.

`compose` uses the same constant without the sort (`184–195`):

```rust
expanded.push((seq, lp - log_choices));
expanded.truncate(KEEP); // no sort
```

Order is “previous vec order × option order,” not mass. Forty prefixes times three affricate options is 120 spellings; the cut keeps the first 32, which are all the options of the earliest prefixes, and drops later prefixes **even when their `lp` is larger**. Each survivor was already divided by the full option count, including the dropped ones (`184`). Their mass is not restored.

Four affricates on one string: `3^4 = 81` spellings, each at `m/81`. The cut keeps 32. Contribution to `retained_mass` is `32/81 m ≈ 0.40 m`. Conditional posterior of each kept spelling is `1/32 ≈ 0.031`, under both `0.15` and `0.28`. `audit_readings` runs whenever `0.40 m ≥ 0.28` and then ignores every spelling. The lattice still contains those 32 phone sequences. One more split stage pushes `retained_mass` itself under `0.28`, and §3.1 returns `Ok` without iterating them.

`candidates`’ label filter (`20–22`) keeps every non-blank within `9` nats of the row peak (`decode`, `205`). `e^{-9} ≈ 1.2·10^{-4}`. The 32-prefix cap is the constraint that bites, not the row window.

### 3.4 The ZIPA worker drops the tail and resets state

`worker.py:47–55`:

```python
while x.shape[1] - start >= 9:
    n = min(1000, x.shape[1] - start)
    ...
    valid = min((n - 7) // 2, int(length[0]), probs.shape[1])
    ...
    start += 2 * valid
```

Each ONNX call is stateless. Output frames are `(n - 7) // 2`, and the input cursor advances by `2 * valid`, i.e. a stride of 2 over 10 ms fbank frames, which is the 20 ms CTC rate `prosody` assumes (`audio.rs:276–279`). The loop stops when fewer than 9 mel frames remain. That is up to 80 ms, plus the 7-frame right context the valid-count already discarded. A final syllable — the nucleus `raise_nucleus` just tried to lift, or the last phone of «не зна́ю» — is absent from `log_probs`. The lattice then spells whatever prefix survived. A licensed prefix of an unlicensed word is what `audit_readings` sees.

At 1000 mel frames (10 s) the session restarts with a cold left context. A word across that boundary is decoded twice, once without its onset. `valid <= 0` raises; an empty posterior makes `decode` return `Err` (`audio.rs:448–454`). Short turns fail closed. Turns that are merely **missing their last 80 ms** do not.

The `+3` fbank index in `prosody` (`2 * start + 3`, `audio.rs:279`) lands the first CTC frame on the fbank centre at 35 ms (`features`, frame centre `f * 10 ms + 5 ms`). That matches a 7-tap field. It does not put the dropped tail back.

### 3.5 Fbank, YIN, PSOLA

The mel path is a Kaldi-shaped fbank: 16 kHz, 400-sample window, hop 160, FFT 512, Povey exponent `0.85` on a length-399 cosine (`audio.rs:197–199`), 80 filters spaced by `(mel(7600) - mel(20)) / 81`, pre-emphasis `0.97` with the Kaldi `x[0] -= 0.97 x[0]` case via `saturating_sub` (`254–255`), natural log. Pitch and the decile “SNR” are **not** taken from that spectrum. Energy is `10 log10` of bins `10..=96` of a second FFT with no pre-emphasis (`249–253`), and `PhonemeLattice.snr_db` is the gap between the 90th and 10th percentile of those frame levels (`ctc.rs:302–308`). It does not use `RoomChannel.noise_dbfs`. A noisy room and a quiet room with the same speech dynamic range get the same `VoiceCue.snr_db` (`audio.rs:411–415`).

`yin` (`174–194`) searches lags `35..=229` (about 457 Hz down to 70 Hz) on a 400-sample frame with a fixed difference length of `400 - 229 = 171` samples (10.7 ms). A 70 Hz period is 14.3 ms, so the bottom of the range the constant claims is shorter than one period of the difference window. The parabolic offset is not clamped to a sample:

```rust
let offset = (a - c) / (2. * (a - 2. * b + c)).max(1e-12);
```

`max(1e-12)` flips the sign when the parabola opens downward, so the reported period can leave the lag that actually minimized `diff`. The first minimum below `0.15` also locks onto a subharmonic. `features` then stores that Hz as `median_hz` and converts the track to semitones (`267–271`). The octave patch in `prosody` (`285–294`) rewrites only `pitch_slope_st`, and only for a one- or two-hop jump within 2 st of 12. It does not correct `median_hz`, the register cuts at 115 / 175 / 235 Hz (`404–409`), or the PSOLA median.

`raise_nucleus` (`504–586`) resamples to 16 kHz to find voiced runs, then indexes the **24 kHz** Silero buffer with `hop = rate/100`. Frame `a` of the 16 kHz track is a 25 ms window centered at `5 + 10a` ms; the PSOLA region starts at sample `a * hop`, which is the **start** of a 10 ms block, half a frame earlier than that centre. The rise can sit on the preceding consonant.

The rise itself is

```rust
dest += p / 2f64.powf((-3. + 14. * phase) / 12.);
```

At `phase = 0` the step is `p * 2^{0.25}` (about −3 st, a dip). At `phase = 1` the step is `p / 2^{11/12}` (about +11 st). Fourteen semitones is enough to cross the octave band the listener’s slope corrector treats as a YIN error when a hop is steep, and it is far larger than an ИК-3. `IgnoranceWords` rejects `Ik3PolarQuestion` (`calculus.rs:457–460`). A contour this large, measured by the same unclamped YIN, is not a reliable picture of the question the speaker requested. `perform` quantizes to PCM16 after the PSOLA (`audio.rs:493–496`); `realize_utterance` quantizes again after the room filter (`633–635`). The track that placed the epochs is not the track the listener computes on the received PCM.

Edge reflection (`audio.rs:227–236`) feeds the reversed onset into both YIN and the mel frames (`j < 0` maps to `-1 - j`). That is a real sample the model scores, not a zero pad.

### 3.6 Verdict

| Path | What the listener can still be fed | Why `audit_readings` does not stop it |
| --- | --- | --- |
| `retained_mass < 0.28` | every kept spelling, arcs renormalized to conditional `1` | function returns `Ok` at `epistemic.rs:331` |
| posterior in `[0.15, 0.28)` | an object or instrument name | `contributes_to_testimony` is false; `object_known` is true |
| `t`+`s` split, `m ∈ [0.28, 0.84)` | `Ts`, `T+S`, and `Tj` each at `m/3` | each posterior under `0.28` unless a parser merges them first |
| `compose` truncate | first 32 spellings in vec order, not the best 32 | dropped mass is residual; survivors sit near `1/32` |
| prefix beam | a licensed homophone of a cut word | the cut word is not a hypothesis |
| worker tail `< 9` frames | a prefix of the utterance | the disambiguating syllable was never in `log_probs` |
| `ː` / `ʲ` collapse | only the short or the `Shch` phone, at full `m` | the other word is not in the lattice |

`candidates` plus `align` do re-sum alignments of a string the prefix beam kept. That part of the file’s comment (`ctc.rs:1–2`) is true, and the brute-force test is aimed at it. It is not true of spellings `compose` cut without sorting, of scalars erased by the `ː` / `ʲ` table, or of any reading the hearing gate skips because the kept mass or the split posterior is under `0.28`.

---

## 4. Dialectal bimachine and reconstruction

Files: `src/philology.rs`, `tests/philology_drift.rs`. The 2-iteration loops are `contextual` (`323–338`). I did not compile the FSTs. The algebra below is the closure itself.

### 4.1 Two iterations close the state set

`Right` is four initials × four nuclei (16 pairs). `prepend` (`188–216`) does only three things:

- boundary or `Noise` → `Right::END` = `(Edge, WeakOrAbsent)`, and the previous accumulator is discarded;
- non-vowel → `initial = Consonant`, nucleus kept;
- vowel → nucleus overwritten by that vowel’s stress and height, initial `U` or `OtherVowel`.

From `END`, one iteration reaches every `(vowel class, that vowel’s nucleus)` and `(Consonant, WeakOrAbsent)`. The second iteration prepends a consonant onto a vowel state and reaches `(Consonant, Low|Mid|High)`. A third consonant prepends onto `(Consonant, _)` and stays there. `(U, Low)` and `(Edge, Low)` are not generated by any number of iterations: `U` never has a low nucleus, and the only `Edge` value is `END`.

`Left` (`239–255`) is the previous phone’s class (vowel / hard / soft / edge) plus one `past_stress` bit. A boundary resets both. One iteration sets the bit with a stressed vowel or sets `previous` from `START`. The second turns `(Vowel, true)` into `(Hard, true)` or `(Soft, true)` by appending a consonant. Another consonant does not create a fifth class.

So a cluster does **not** panic the builder and does **not** fall outside the set `states[&(l, r.prepend(s))]` indexes (`358–359`). `nʲestrˈa` and `nʲea` use the same right-state family. The comment on `328` (“the next segment and the next nucleus suffice”) matches this algebra. What the algebra deletes is the rest of this section.

### 4.2 The nucleus is the nearest vowel, and a boundary throws it away

Outer `prepend` is the nearer phone (`§2` of the transition: `r_before = r_after.prepend(s)`, `357–359`). Walk `nʲesotˈu`, the string the southern test uses (`tests/philology_drift.rs:46`):

- suffix of the first `e` is `s o t ˈu`;
- nearest vowel is unstressed `o` → nucleus `WeakOrAbsent`, then `s` sets `initial = Consonant`;
- the stressed `u` is never consulted.

Soft + `WeakOrAbsent` is `NearI` (`309`). The `o` itself sees `t ˈu` and becomes `a` (`315`). Every profile therefore yields `nʲɪsatˈu`, which the test locks in. Dissimilation (`Zhizdra` / `Don`, `302–307`) cannot see a stressed vowel hiding behind another vowel. A second-pretonic vowel dissimilates against the following **weak** vowel, i.e. it does not dissimilate.

A consonant cluster does not do this. `vodˈa` → `vədˈa` for Zhizdra and Don (`47–52`) because `d` preserves the low nucleus of `ˈa`. That state appears at iteration 2 and is stable at iteration 3, 4, …. **Cluster length is invisible, not uncomputed.** `strˈa` and `rˈa` are the same `Right`. A rule that treated a three-consonant onset differently from one consonant cannot be expressed. Immediate-predecessor palatalization has the same shape on the left: `sʲta` and `ta` are both `previous = Hard`, because `append(t)` overwrites `Soft`. Only the consonant touching the vowel counts. That is the Russian rule for the vowel, and it is also why an earlier soft phone in the onset is not a state.

`Initial::U` is one segment, not “a `u` somewhere after.” North (`279–282`):

| Suffix of `v` | `r.initial` | Result | Test |
| --- | --- | --- | --- |
| `u` | `U` | `w` at 0.65, delete at 0.35 | `ˈavu` → `ˈawu` / `ˈau` (`14–15`) |
| `a` | `OtherVowel` | `w` at 1 | `ˈava` → `ˈawa` |
| `Cu` | `Consonant` | `v` kept | not the `U` arm |
| ` u` (space) | `Edge` | `v` kept | `ˈav u` → `ˈav u` (`17`) |

The cluster and the word boundary both refuse the deletion. The boundary case is what the test calls word-local. The cluster case is the same state collapse: iteration 2 maps `C+u` to `Consonant` and forgets `U`.

`prepend` of a boundary returns `END` without reading `self` (`190–192`). Extra iterations do not look past a space or a newline. Consequences the tables actually implement:

- Word-final `g` before a consonant in the next word is `x`, not `ɣ`. `snʲˈeɡ ɡˈus` → `snʲˈex ɣˈus` (`57–62`, rule `287–288`). There is no state `(Edge, Consonant)` or `(Edge, Low)`. Intervocalic `g#a` is also `x`.
- Syncope requires `r.initial == Consonant` (`407–414`). Word-internal `zˈoloto` deletes the medial schwa at 0.28 and cannot delete the final one (`0` on `zˈolt`, `66–68`), because the final schwa’s nearer phone is the end, i.e. `Edge`. The same schwa before `k` in the **next** word (`zˈoloto k…`) is still `Edge`: the space returns `END` and the `k` is not prepended onto anything. **`ək` syncopates; `ə#k` does not.** That is the word-boundary edge case. It is not fixed by raising `0..2` to `0..3`.
- `Left::append` of a boundary returns `START` (`241–242`), so `past_stress` does not cross a word either. Posttonic schwa is word-local, which is why `l.past_stress` means “stress already occurred in this word” (`295–297`) and not “stress in the line.”

Southern `g`/`ɣ`/`x`, syncope, and northern `v`/`w` are one-segment rules sitting on an abstraction that cannot name “consonant after a boundary” or “`u` after a cluster.” The tests that look word-local are checks of the reset, not evidence that a longer suffix was inspected.

### 4.3 Syncope is one simultaneous pass, and its inverse prefers the short form

The southern speaker is yakanye, then one schwa transducer (`405–418`). Both schwas in `zˈolətə` are decided on the **input** of that second pass. Deleting the medial schwa does not move the final schwa into a consonantal right context, so a second deletion is not a later iteration; it is a missing stage. `mass(..., "zˈolt") == 0` is that fact (`68`).

`variants(Schwa, None, 0.28)` is keep `0.72`, delete `0.28` (`263–264`, `414`). `invert` (`420–428`) swaps the arcs: an epsilon input inserts schwa at weight `-ln(0.28)`, and schwa stays schwa at `-ln(0.72)`. The best path therefore **keeps the syncopated string**. Restoration exists in the lattice at a lower weight, which is why `common` can still intersect a northern unreduced string, while `most_likely` on the southern side alone leans short. `ancestors` runs syncope’s inverse **before** yakanye’s inverse (`420–421`, `830–832`), which is the right order for undoing the speaker. It does not add a second forward syncope.

A deletion arc is not a self-loop: the rule fires only for `r.initial == Consonant`, while `r.prepend(schwa)` has `initial == OtherVowel`, so the source state and the target state differ. `readings` then `top_sort`s and expects an acyclic lattice (`472–475`). I did not find a one-state epsilon cycle. A longer epsilon cycle would panic there rather than return a wrong string.

### 4.4 `common` intersects annotations the ear and the clock can split

`ancestors` (`817–844`) starts from `recording(heard)`, not from `hear(recording)`. `pass` (`632–636`) does the opposite with the memory it stores: it hears, then keeps `best_string`. The field lattice still has the decoder’s phones. The forward ear (`430–442`) would merge northern `OpenO→O` and `Ch→Ts`, and southern `TurnA→A`, and would leave `Gamma` as `Gamma`. That merge is not applied to the leaf recording. Generation 0 of the inverse is speaker-only (`826–832`). The `G-1` ear inverses sit **between** generations. A phone the acoustic decoder emits on the unmerged side of the ear (`OpenO`, `TurnA`, `Gamma`) is not the phone `hear` would have stored in memory.

The last map then drops non-proto phones instead of folding them (`805–810`, `837–843`):

```rust
!matches!(s.phone, OpenO | TurnA | Schwa | NearI | Gamma | W | RApprox | Dz | Dzh | Noise)
```

`Gamma`, `W`, `Schwa`, `NearI`, `OpenO` are exactly the southern and northern outputs. A path the inverse failed to rewrite into `G` / `V` / a full vowel is deleted, not marginalized. `phones()` (`779–781`) only strips stress and origin **after** `common`. `common` (`772–776`) intersects the annotated labels. Stress is part of the label (`51–52`). `recording` sets it with a hard cut (`614`):

```rust
s.stressed = s.phone.is_vowel() && arc.prosody.duration_ms >= 100;
```

`recite` writes 140 ms on a stressed vowel and 60 ms on an unstressed one (`569–574`). A channel that lands a vowel at 99 ms clears the bit on one recording and not the other. Those two antecedents do not compose, even when `phones()` would have identified them. Yat versus plain `E` is the same intersection: origin is in the label (`128 * origin`), `surface` clears it only inside `phones()`.

`best_string` (`480–507`) does not break ties lexicographically on the output, which is what `481–482` says. `candidate < cost` keeps the first arc, and `tr_sort` ordered arcs by **input** label (`369`, `476`). Among equal `-log` masses the smaller ilabel wins, including when its olabel is later in phone order. The empty-suffix half of the comment is real: a final weight ties with an extension and the extension does not replace it.

`sample` (`518–552`) subtracts `exp(total - arc - suffix)` and, if f32 leaves a positive residual on a non-final state, takes `arcs.trs().last()` — the highest ilabel, not a residual-proportional choice (`538–543`). Syncope’s `0.28` / `0.72` split is on that path.

### 4.5 Reader and charm meter

`read_score` (`79–107`) picks the longest IPA prefix and otherwise treats `t`+`s` as two phones. The tie `·` is the only disambiguator (`84–87`). `RIDGE` writes `pod·zˈolotom` (`712`) so `d`+`z` is not the affricate whose IPA is longer. An undotted cluster that is also an affricate spelling is one segment before it ever reaches `contextual`. The bimachine cannot recover the boundary the reader collapsed. `t³` is rejected unless it ends the word (`119–122`); a mid-word `t³` has **no** arc in either valley (`271–273`, mass `0`), and `sample` then hits `expect("a memory always has a pronunciation")` (`520`).

`CharmLaw::measure` (`733–748`) stores, as the onset, only the last segmental consonant before a vowel. `strˈa` alliterates on `r`. A repeated `s` in `st` clusters is not alliteration. A `PhraseBreak` pushes another beat vector, so a channel-inserted newline adds an empty line and `works` fails.

`ProtoForms::support` (`793–801`) is `exp(log_mass(audible) + normalizer[start])` with `LogWeight` values treated as `-ln`. It then clamps at `1`. Two weight-`0` arcs into the same string (the ear map emits both `O→O` and `OpenO→O` at probability `1`, `434–441`) log-add to `-ln(2)` before the proto filter deletes `OpenO`. The clamp hides an over-unity sum; it does not put the deleted `OpenO` history back into `O`.

### 4.6 Verdict

| Question | Result |
| --- | --- |
| Does a long consonant cluster escape `for _ in 0..2`? | No. Consonant `prepend` / `append` is idempotent. `(Consonant, Low)` and `(Hard, true)` appear on iteration 2 and stay there. |
| What does the cluster collapse? | `C*u` is not `Initial::U` (`ˈavtu` keeps `v`). `sʲtV` is not soft. `str` alliterates as `r`. |
| What does the boundary collapse? | `prepend(boundary) = END` drops a following nucleus **and** a following consonant. `g#C` → `x`, `v#u` stays `v`, `ə#C` does not syncopate. Raising the iteration count does not change this. |
| Syncope inversion | One forward pass; inverse weight `0.28` on insertion, so the mode is the short form. `zˈolt` is unreachable, including by deleting two schwas at once. |
| `ancestors` / `common` | Leaf recording skips `hear`. Intersection is on stress and yat, not on audible phones. Non-proto outputs are deleted rather than folded. |

The southern tables match the tests that are about one following vowel inside the word (`31–53`, `57–71`). They do not implement “stressed nucleus of the word” once another vowel, a cluster before `u`, or a word boundary sits in the suffix. The 2-iteration bound is tight for the state set that was chosen, and that state set is the limit.

---

## Close

The Lean honest-chain inequality holds for a lie-free `send` replay and does not isolate a lie, bound a listener of a singular percept, or describe `EpistemicAuditor`. The calculus accepts `Did(Some(innocent), …)` from a cast omission, from a Who-question that does not contain the name, from a vacuous `Implies`, and from a zero watch on a stale or reset counter. CTC splits and the `retained_mass < 0.28` return let an unlicensed spelling sit in an authorized lattice. The philology closure is algebraically shut at two iterations; word boundaries and nearest-vowel nuclei are what that shut algebra cannot see.
