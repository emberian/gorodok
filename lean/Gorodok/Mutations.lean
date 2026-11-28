import Gorodok.ChannelDPI

namespace Gorodok

inductive Fact where
  | castle | lock | die (mark : Bool) | coat (dark : Bool)
  deriving DecidableEq, Repr

structure WorldState where
  site : Bool
  station : Bool → Bool
  inspecting : Bool → Bool
  met : Bool → Bool
  bright : Bool
  castleVisible : Bool
  officialSealMark : Bool
  darkCoat : Bool

structure Stimulus where
  object : Fact
  mark : Option Bool
  coat : Option Bool
  deriving DecidableEq

/-- No event clock arrives through an occluded wall. A die is legible only on inspection. -/
def sensoryCone (r : Bool) (w : WorldState) : Option Stimulus := do
  guard (w.station r == w.site)
  return ⟨if w.castleVisible then .castle else .lock,
          if w.bright && w.inspecting r then some w.officialSealMark else none,
          if w.bright && w.met r then some w.darkCoat else none⟩

abbrev Percept := Option Stimulus

def sensor (s : Stimulus) : Dist Percept :=
  .mix ⟨3/4, 1/4, by decide +kernel, by decide +kernel, by decide +kernel⟩ (.pure (some s)) (.pure none)

def seenFacts : Percept → List Fact
  | none => []
  | some s => [s.object] ++ s.mark.toList.map Fact.die ++ s.coat.toList.map Fact.coat

def sealTown : SensoryProjection Bool WorldState Stimulus Percept :=
  ⟨sensoryCone, fun _ => sensor, none⟩

def uninspected (mark : Bool) : WorldState :=
  ⟨true, fun _ => true, fun _ => false, fun _ => false, true, true, mark, !mark⟩

def worldInjectedMemory (w : WorldState) (e : ResidentEndowment Bool) (ps : List Percept) :=
  (memoryFold seenFacts e ps, w.officialSealMark)

theorem worldInjectedSealMark_leaks (r : Bool) (e : ResidentEndowment Bool) :
    let a := uninspected false
    let b := uninspected true
    sensoryCone r a = sensoryCone r b ∧
    observeKernel sealTown r a = observeKernel sealTown r b ∧
    ¬ Dist.SameLaw ((observeKernel sealTown r a).map (fun p => worldInjectedMemory a e [p]))
                   ((observeKernel sealTown r b).map (fun p => worldInjectedMemory b e [p])) := by
  refine ⟨rfl, rfl, fun eq => ?_⟩
  have bad := eq (fun m => if m.2 then 1 else 0)
  simp only [Dist.expect_map, worldInjectedMemory, uninspected, Bool.false_eq_true,
    ite_false, ite_true, Dist.expect_const] at bad
  exact (by decide +kernel : (0 : Rat) ≠ 1) bad


/-- An eye that takes one thing for the other a quarter of the time. Unlike
    `sensor`, which either shows the stimulus or nothing, no percept here
    settles which world it came from, so the likelihood ratio is finite. -/
def blurred (s : Bool) : Dist Bool :=
  .mix ⟨3/4, 1/4, by decide +kernel, by decide +kernel, by decide +kernel⟩ (.pure s) (.pure (!s))

def blurTown : SensoryProjection Unit Bool Bool Bool := ⟨fun _ w => some w, fun _ => blurred, false⟩

inductive Waveform where
  | silence | firstStress | lastStress
  deriving DecidableEq
inductive Lattice where
  | noise | clear | ambiguous
  deriving DecidableEq

def exactFacts : Weakening Fact where
  consequences f := [f]
  refl _ := by simp
  trans := by simp_all

abbrev ParonymChannel := Channel Fact Waveform Lattice
abbrev ParonymEvidence := Evidence Bool Fact Waveform Lattice

/-- Rank resolved interpretations by unconditional mass on the received lattice. -/
def strongest (c : ParonymChannel) (l : Lattice) : Option (Reading Fact) :=
  (c.Parse l).support.foldr (fun p acc => match p with
    | .unresolved => acc
    | .assertion q => match acc with
      | none => some q
      | some best => if (c.Parse l).mass (.assertion q) ≥ (c.Parse l).mass (.assertion best) then some q else acc) none

def auditTop1Only (c : ParonymChannel) (s : Book Fact) (msg : Claim Fact) : Bool :=
  (c.receive msg).support.all fun l =>
    match strongest c l with
    | none => true
    | some q => decide (Warrant s q msg.strength)

/-- За́мок (castle) and замо́к (lock). Silence calibrates the receiver;
    unresolved noise retains its 18/25 share of that row. -/
def splitParonym : ParonymChannel := {
  silence := .silence
  Realize := fun _ => .pure .firstStress
  AcousticZipa := fun wave => match wave with
    | .silence => .pure .noise
    | _ => .pure .ambiguous
  Parse := fun l => match l with
    | .noise => .mix ⟨7/25, 18/25, by decide +kernel, by decide +kernel, by decide +kernel⟩
        (.pure (.assertion ⟨.castle, .direct⟩)) (.pure .unresolved)
    | .clear => .pure (.assertion ⟨.castle, .direct⟩)
    | .ambiguous => .mix ⟨11/20, 9/20, by decide +kernel, by decide +kernel, by decide +kernel⟩
        (.pure (.assertion ⟨.castle, .direct⟩)) (.pure (.assertion ⟨.lock, .direct⟩))
}

def castleEvidence : ParonymEvidence := .seen false [.castle]

def lockReceipt : ParonymEvidence :=
  .hear castleEvidence ⟨splitParonym, ⟨⟨.castle, .direct⟩, 1, by decide +kernel, by decide +kernel⟩,
    true, true, .ambiguous, ⟨.lock, .direct⟩⟩ none

def NoEscalationAt (e : ParonymEvidence) (p : Fact) (d : Depth) :=
  e.licensed exactFacts p d ≤ e.physical exactFacts p d

theorem top1_only_audit_escalates_unbacked_claim :
    tauHear exactFacts splitParonym = 7/25 ∧
    Admitted exactFacts auditTop1Only lockReceipt ∧ lockReceipt.auditLog = [] ∧
    ¬ Admitted exactFacts (auditAllCitable exactFacts) lockReceipt ∧
    lockReceipt.licensed exactFacts .lock .namedReport = 9/20 ∧
    lockReceipt.physical exactFacts .lock .namedReport = 0 ∧
    ¬ NoEscalationAt lockReceipt .lock .namedReport := by
  unfold lockReceipt NoEscalationAt
  simp only [Admitted, castleEvidence]
  decide +kernel

/-- `listener_decision_dpi` with its hypothesis discharged: through the blurred eye,
    no decision taken after any gated relays is more than three times as likely
    in the castle world as in the lock world. -/
theorem blurred_eye_bounds_every_decision (steps : List (Send Unit Fact Waveform Lattice))
    (decision : Evidence Unit Fact Waveform Lattice → Bool) :
    let facts : Bool → List Fact := fun b => if b then [.castle] else [.lock]
    ((Dist.pure true).bind (experiment exactFacts blurTown facts () steps)).expect
        (fun e => if decision e then 1 else 0) ≤
    3 * ((Dist.pure false).bind (experiment exactFacts blurTown facts () steps)).expect
        (fun e => if decision e then 1 else 0) :=
  listener_decision_dpi exactFacts blurTown _ () (.pure true) (.pure false) steps 3
    (fun x => by cases x <;> decide +kernel) decision

/-- Switch only the gate in the zero-lie implication tested above. -/
def passes (gate : Gate Fact Waveform Lattice) : Bool :=
  !gate splitParonym (castleEvidence.licensed exactFacts) ⟨⟨.castle, .direct⟩, 1, by decide, by decide⟩ ||
    decide (lockReceipt.licensed exactFacts .lock .namedReport ≤ lockReceipt.physical exactFacts .lock .namedReport)

#guard passes (auditAllCitable exactFacts)
#guard !passes auditTop1Only

/-- Same bad citation, this time honestly accounted for in the speaker's log. -/
example :
    let e := Evidence.hear castleEvidence
      ⟨splitParonym, ⟨⟨.castle, .direct⟩, 1, by decide, by decide⟩,
       true, true, .ambiguous, ⟨.lock, .direct⟩⟩ (some 17)
    Admitted exactFacts (auditAllCitable exactFacts) e ∧ e.physical exactFacts .lock .namedReport < e.licensed exactFacts .lock .namedReport ∧
      e.auditLog = [⟨false, 17⟩] := by
  dsimp only
  simp only [Admitted, castleEvidence]
  decide +kernel

/-- A lawful two-hop relay with a quarter of each speech row unresolved. -/
private def relayChannel : ParonymChannel := {
  silence := .silence
  Realize := fun u => .pure (if u.intended.depth = .direct then .firstStress else .lastStress)
  AcousticZipa := fun
    | .silence => .pure .noise | .firstStress => .pure .clear | .lastStress => .pure .ambiguous
  Parse := fun l => if l = .noise then .pure .unresolved else
    .mix ⟨3/4, 1/4, by decide +kernel, by decide +kernel, by decide +kernel⟩
      (.pure (.assertion ⟨.castle, if l = .clear then .direct else .namedReport⟩)) (.pure .unresolved)
}

private def firstRelay := Evidence.hear castleEvidence
  ⟨relayChannel, ⟨⟨.castle, .direct⟩, 1, by decide, by decide⟩, true, true, .clear, ⟨.castle, .direct⟩⟩ none
private def secondRelay := Evidence.hear firstRelay
  ⟨relayChannel, ⟨⟨.castle, .namedReport⟩, 3/4, by decide +kernel, by decide +kernel⟩,
    false, false, .ambiguous, ⟨.castle, .namedReport⟩⟩ none

example : Admitted exactFacts (auditAllCitable exactFacts) secondRelay ∧ secondRelay.auditLog = [] ∧
    secondRelay.licensed exactFacts .castle .anonymousReport = 9/16 ∧
    secondRelay.licensed exactFacts .castle .namedReport = 0 ∧
    secondRelay.physical exactFacts .castle .anonymousReport = 9/16 := by
  simp only [secondRelay, firstRelay, castleEvidence, Admitted]
  decide +kernel

namespace Pooling

/-- Dropping a slot weakens a claim. Dropping 'completed' weakens aspect to
    imperfective. Subject, predicate and polarity stay fixed under weakening. -/
inductive Detail where
  | completed | object (id : Nat) | instrument (id : Nat) | place (id : Nat)
  deriving DecidableEq, Repr

structure Frame where
  subject : Nat
  predicate : Nat
  positive : Bool
  details : List Detail
  deriving DecidableEq, Repr

private def sublists : List α → List (List α)
  | [] => [[]]
  | x :: xs => let rest := sublists xs; rest ++ rest.map (x :: ·)

private theorem mem_sublists {xs ys : List α} : ys ∈ sublists xs ↔ ys.Sublist xs := by
  induction xs generalizing ys with
  | nil => simp [sublists]
  | cons x xs ih =>
    simp only [sublists, List.mem_append, List.mem_map, ih, List.sublist_cons_iff]
    grind

private def weaken (p : Frame) := (sublists p.details).map (fun ds => {p with details := ds})

private theorem mem_weaken (p q : Frame) : q ∈ weaken p ↔
    q.subject = p.subject ∧ q.predicate = p.predicate ∧ q.positive = p.positive ∧
    q.details.Sublist p.details := by
  cases p; cases q
  simp [weaken, mem_sublists, Frame.mk.injEq]
  grind

def semantics : Weakening Frame where
  consequences := weaken
  refl p := (mem_weaken ..).mpr ⟨rfl, rfl, rfl, List.Sublist.refl _⟩
  trans hpq hqr := by
    obtain ⟨s, v, n, d⟩ := (mem_weaken ..).mp hpq
    obtain ⟨t, w, m, e⟩ := (mem_weaken ..).mp hqr
    exact (mem_weaken ..).mpr ⟨t.trans s, w.trans v, m.trans n, e.trans d⟩

/-- Same actor, predicate and chest. The common imperfective lacks both extra slots. -/
def weak : Frame := ⟨7, 1, true, [.object 4]⟩
def key : Frame := {weak with details := [.object 4, .completed, .instrument 9]}
def shop : Frame := {weak with details := [.object 4, .completed, .place 11]}
def anchor : Frame := ⟨10, 2, true, []⟩

def direct (p : Frame) : ParsedClaim Frame := .assertion ⟨p, .direct⟩
private def speechRow : Dist (ParsedClaim Frame) :=
  .mix ⟨8/25, 17/25, by decide +kernel, by decide +kernel, by decide +kernel⟩
    (.mix ⟨1/2, 1/2, by decide +kernel, by decide +kernel, by decide +kernel⟩
      (.pure (direct key)) (.pure (direct shop))) (.pure (direct anchor))

/-- A deterministic two-row test receiver over PCM16 buffers. -/
def channel : Channel Frame (Array Int16) Bool where
  silence := #[]
  Realize _ := .pure #[1]
  AcousticZipa samples := .pure (!samples.isEmpty)
  Parse voiced := if voiced then speechRow else
    .mix ⟨7/25, 18/25, by decide +kernel, by decide +kernel, by decide +kernel⟩
      (.pure (direct anchor)) (.pure .unresolved)

/-- Mutate only the audit: it operates on exact marginal hypotheses. Listener
    credit, evidential depth, calibration and the utterance all stay identical. -/
def auditIndividual [DecidableEq P] (sem : Weakening P) (c : Channel P W L) (s : Book P)
    (u : Claim P) : Bool :=
  (c.receive u).support.all fun l =>
    let row := c.Parse l
    row.support.all fun
      | .unresolved => true
      | .assertion q => decide (row.mass (.assertion q) ≤ tauHear sem c) ||
          decide (Warrant s q u.strength)

def speaker : Evidence Nat Frame (Array Int16) Bool := .seen 105 [anchor]
def message : Claim Frame := ⟨⟨anchor, .direct⟩, 1, by decide, by decide⟩
def receipt : Evidence Nat Frame (Array Int16) Bool :=
  .hear speaker ⟨channel, message, 106, true, true, ⟨weak, .direct⟩⟩ none

theorem individual_audit_escalates_pooled_weakening :
    tauHear semantics channel = 7/25 ∧
    (channel.Parse true).mass (direct key) = 4/25 ∧ (channel.Parse true).mass (direct shop) = 4/25 ∧
    (channel.Parse true).mass (direct weak) = 0 ∧
    entailedMass semantics (channel.Parse true) ⟨weak, .direct⟩ = 8/25 ∧
    Admitted semantics (auditIndividual semantics) receipt ∧ receipt.auditLog = [] ∧
    ¬ Admitted semantics (auditAllCitable semantics) receipt ∧
    receipt.licensed semantics weak .namedReport = 8/25 ∧ receipt.physical semantics weak .namedReport = 0 := by
  simp only [receipt, speaker, Admitted]
  decide +kernel

#guard auditIndividual semantics channel (speaker.licensed semantics) message
#guard !auditAllCitable semantics channel (speaker.licensed semantics) message

-- A speaker who saw either stronger claim DOES warrant the common weakening.
#guard auditAllCitable semantics channel (directBook semantics [anchor, key]) message

-- Only the compatible fraction of a mixed-depth row can back a direct reading.
private def mixedDepth : Dist (ParsedClaim Frame) :=
  .mix ⟨1/2, 1/2, by decide +kernel, by decide +kernel, by decide +kernel⟩
    (.pure (direct key)) (.pure (.assertion ⟨shop, .anonymousReport⟩))
#guard entailedMass semantics mixedDepth ⟨weak, .direct⟩ == 1/2
#guard entailedMass semantics mixedDepth ⟨weak, .anonymousReport⟩ == 1

-- A receipt citing a specific completion retains its weaker implications.
private def keyReceipt : Evidence Nat Frame (Array Int16) Bool :=
  .hear (.seen 105 [key, shop]) ⟨{channel with Parse := fun l => if l then mixedDepth else channel.Parse false},
    ⟨⟨key, .direct⟩, 1, by decide, by decide⟩, 106, true, true, ⟨key, .direct⟩⟩ none

example : Admitted semantics (auditAllCitable semantics) keyReceipt ∧
    keyReceipt.licensed semantics weak .namedReport = 1/2 ∧
    keyReceipt.physical semantics weak .namedReport = 1/2 := by
  simp only [keyReceipt, Admitted]
  decide +kernel

-- At the town's cut of one half the pooled weakening is no longer citable,
-- and the two gates agree on this row.
private def majorityChannel : Channel Frame (Array Int16) Bool := {channel with cut := 1/2}
#guard tauHear semantics majorityChannel == 1/2
#guard auditAllCitable semantics majorityChannel (speaker.licensed semantics) message

-- Pool spurious silence readings under the same weakening policy as speech.
private def pooledSilence : Channel Frame (Array Int16) Bool := {channel with
  Parse := fun l => if l then speechRow else
    .mix ⟨8/25, 17/25, by decide +kernel, by decide +kernel, by decide +kernel⟩
      mixedDepth (.pure .unresolved)}
#guard tauHear semantics pooledSilence == 8/25

end Pooling
end Gorodok
