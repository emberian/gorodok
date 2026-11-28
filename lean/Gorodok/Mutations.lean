import Gorodok.ChannelDPI

namespace Gorodok

/-- Rank resolved interpretations by unconditional mass on the received lattice. -/
def strongest (c : Channel) (l : Lattice) : Option Reading :=
  (c.Parse l).support.foldr (fun p acc => match p with
    | .unresolved => acc
    | .assertion q => match acc with
      | none => some q
      | some best => if parsedMass c l q ≥ parsedMass c l best then some q else acc) none

def auditTop1Only (c : Channel) (s : Book) (msg : Claim) : Bool :=
  (c.receive msg).support.all fun l =>
    match strongest c l with
    | none => true
    | some q => decide (Warrant s q msg.strength)

/-- За́мок (castle) and замо́к (lock). Silence calibrates the receiver;
    unresolved noise retains its 18/25 share of that row. -/
def splitParonym : Channel := {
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

def castleEvidence : Evidence :=
  .seen false (some ⟨.castle, none, none⟩)

def lockReceipt : Evidence :=
  .hear castleEvidence ⟨splitParonym, ⟨⟨.castle, .direct⟩, 1, by decide +kernel, by decide +kernel⟩,
    true, true, .ambiguous, ⟨.lock, .direct⟩⟩ none

def NoEscalationAt (e : Evidence) (p : Fact) (d : Depth) :=
  e.licensed p d ≤ e.physical p d

theorem top1_only_audit_escalates_unbacked_claim :
    tauHear splitParonym = 7/25 ∧
    Admitted auditTop1Only lockReceipt ∧ lockReceipt.auditLog = [] ∧
    ¬ Admitted auditAllCitable lockReceipt ∧
    lockReceipt.licensed .lock .namedReport = 9/20 ∧
    lockReceipt.physical .lock .namedReport = 0 ∧
    ¬ NoEscalationAt lockReceipt .lock .namedReport := by
  unfold lockReceipt NoEscalationAt
  simp only [Admitted, castleEvidence]
  decide +kernel

/-- Switch only the gate in the zero-lie implication tested above. -/
def passes (gate : Gate) : Bool :=
  !gate splitParonym castleEvidence.licensed ⟨⟨.castle, .direct⟩, 1, by decide, by decide⟩ ||
    decide (lockReceipt.licensed .lock .namedReport ≤ lockReceipt.physical .lock .namedReport)

#guard passes auditAllCitable
#guard !passes auditTop1Only

/-- Same bad citation, this time honestly accounted for in the speaker's log. -/
example :
    let e := Evidence.hear castleEvidence
      ⟨splitParonym, ⟨⟨.castle, .direct⟩, 1, by decide, by decide⟩,
       true, true, .ambiguous, ⟨.lock, .direct⟩⟩ (some 17)
    Admitted auditAllCitable e ∧ e.physical .lock .namedReport < e.licensed .lock .namedReport ∧
      e.auditLog = [⟨false, 17⟩] := by
  dsimp only
  simp only [Admitted, castleEvidence]
  decide +kernel

/-- A lawful two-hop relay with a quarter of each speech row unresolved. -/
private def relayChannel : Channel := {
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

example : Admitted auditAllCitable secondRelay ∧ secondRelay.auditLog = [] ∧
    secondRelay.licensed .castle .anonymousReport = 9/16 ∧
    secondRelay.licensed .castle .namedReport = 0 ∧
    secondRelay.physical .castle .anonymousReport = 9/16 := by
  simp only [secondRelay, firstRelay, castleEvidence, Admitted]
  decide +kernel

end Gorodok
