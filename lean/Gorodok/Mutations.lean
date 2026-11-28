import Gorodok.ChannelDPI

namespace Gorodok

/-- One acoustic experiment. Both exits use the same lattice, including the
    integrated-away unresolved paths. -/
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

end Gorodok
