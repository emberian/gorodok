import Gorodok.Observation

namespace Gorodok

namespace Dist

/-- Leaves of positive probability. Membership ignores duplicate derivations,
    while 'mass' sums all their weights. -/
def support : Dist α → List α
  | .pure x => [x]
  | .mix w l r => (if 0 < w.left then l.support else []) ++
                  (if 0 < w.right then r.support else [])

theorem mem_support_mix {w : Split} {l r : Dist α} {x : α} :
    x ∈ (mix w l r).support ↔ (0 < w.left ∧ x ∈ l.support) ∨ (0 < w.right ∧ x ∈ r.support) := by
  simp only [support, List.mem_append]
  split <;> split <;> simp [*]

theorem bind_support (d : Dist α) (k : RowStochastic α β) (y : β) :
    y ∈ (d.bind k).support ↔ ∃ x ∈ d.support, y ∈ (k x).support := by
  induction d with
  | pure x => simp [support, bind]
  | mix w l r hl hr =>
    simp only [bind, mem_support_mix, hl, hr]
    grind

theorem expect_mono_on (d : Dist α) {f g : α → Rat}
    (h : ∀ x ∈ d.support, f x ≤ g x) : d.expect f ≤ d.expect g := by
  induction d with
  | pure x => exact h x (by simp [support])
  | mix w l r hl hr =>
    have weight (a : Rat) (ha : 0 ≤ a) (x y : Rat) (imp : 0 < a → x ≤ y) : a*x ≤ a*y := by
      by_cases pos : 0 < a
      · exact Rat.mul_le_mul_of_nonneg_left (imp pos) ha
      · have : a = 0 := by grind
        simp [this]
    exact Rat.le_trans (Rat.add_le_add_right.mpr (weight _ w.nonnegL _ _ fun hp =>
      hl fun x hx => h x (mem_support_mix.mpr (.inl ⟨hp, hx⟩))))
      (Rat.add_le_add_left.mpr (weight _ w.nonnegR _ _ fun hp =>
      hr fun x hx => h x (mem_support_mix.mpr (.inr ⟨hp, hx⟩))))

end Dist

inductive Depth where
  | direct | namedReport | anonymousReport | dubitative
  deriving DecidableEq, Repr

def Depth.rank : Depth → Nat
  | .direct => 0 | .namedReport => 1 | .anonymousReport => 2 | .dubitative => 3

def Depth.relay (d : Depth) (identified : Bool) : Depth :=
  match d with
  | .dubitative => .dubitative
  | .anonymousReport => .anonymousReport
  | _ => if identified then .namedReport else .anonymousReport

structure Reading where
  fact : Fact
  depth : Depth
  deriving DecidableEq, Repr

inductive ParsedClaim where
  | unresolved | assertion (q : Reading)
  deriving DecidableEq, Repr

structure Claim where
  intended : Reading
  strength : Rat
  nonneg : 0 ≤ strength
  bounded : strength ≤ 1

inductive Waveform where
  | silence | firstStress | lastStress
  deriving DecidableEq
inductive Lattice where
  | noise | clear | ambiguous
  deriving DecidableEq

structure Channel where
  Realize : RowStochastic Claim Waveform
  AcousticZipa : RowStochastic Waveform Lattice
  Parse : RowStochastic Lattice ParsedClaim

def Channel.receive (c : Channel) := Dist.comp c.Realize c.AcousticZipa
def Channel.speech (c : Channel) := Dist.comp c.receive c.Parse

def parsedMass (c : Channel) (l : Lattice) (q : Reading) := (c.Parse l).mass (.assertion q)

/-- Largest single false assertion under the same receiver's silence control.
    The inclusive decision boundary is a policy choice. -/
def tauHear (c : Channel) : Rat :=
  let noise := (Dist.comp c.AcousticZipa c.Parse) .silence
  noise.support.foldr (fun p acc => match p with
    | .unresolved => acc
    | .assertion _ => max (noise.mass p) acc) 0

def citable (c : Channel) (l : Lattice) (q : Reading) : Bool :=
  decide (.assertion q ∈ (c.Parse l).support) && decide (tauHear c ≤ parsedMass c l q)

abbrev Book := Fact → Depth → Rat

def Warrant (book : Book) (q : Reading) (amount : Rat) : Prop :=
  amount ≤ book q.fact q.depth

instance (b : Book) (q : Reading) (x : Rat) : Decidable (Warrant b q x) :=
  inferInstanceAs (Decidable (x ≤ b q.fact q.depth))

/-- Include every lattice the receiver can actually get, including rare clear ones. -/
def auditAllCitable (c : Channel) (speaker : Book) (u : Claim) : Bool :=
  (c.receive u).support.all fun l => (c.Parse l).support.all fun
    | .unresolved => true
    | .assertion q => !citable c l q || decide (Warrant speaker q u.strength)

theorem auditAllCitable_iff (c : Channel) (s : Book) (u : Claim) :
    auditAllCitable c s u = true ↔
    ∀ l ∈ (c.receive u).support, ∀ q, citable c l q = true → Warrant s q u.strength := by
  simp only [auditAllCitable, List.all_eq_true]
  constructor
  · intro h l hl q hc
    have hm : ParsedClaim.assertion q ∈ (c.Parse l).support := by
      simpa [citable] using (Bool.and_eq_true_iff.mp hc).1
    simpa [hc] using h l hl (.assertion q) hm
  · intro h l hl p _
    cases p with
    | unresolved => rfl
    | assertion q => cases hc : citable c l q <;> simp [hc, h l hl]

structure Hop where
  channel : Channel
  utterance : Claim
  listener : Resident
  identified : Bool
  lattice : Lattice
  reading : Reading

/-- One citable ticket. Pooling two tickets takes their strongest individual
    bound; dependent reports never count as independent evidence. -/
inductive Evidence where
  | seen (owner : Resident) (percept : Percept)
  | hear (sender : Evidence) (hop : Hop) (lieReceipt : Option Nat)
  | pool (left right : Evidence)

def Evidence.owner : Evidence → Resident
  | .seen r _ => r
  | .hear _ h _ => h.listener
  | .pool a _ => a.owner

def directBook (p : Percept) : Book := fun f _ => if f ∈ seenFacts p then 1 else 0

def poolBook (a b : Book) : Book := fun f d => max (a f d) (b f d)

def Hop.credit (h : Hop) (amount : Rat) : Book := fun f d =>
  if f = h.reading.fact ∧ (h.reading.depth.relay h.identified).rank ≤ d.rank ∧
      citable h.channel h.lattice h.reading then amount * parsedMass h.channel h.lattice h.reading
  else 0

/-- The receiver has access to the advertised strength and its own parse mass. -/
def Evidence.licensed : Evidence → Book
  | .seen _ x => directBook x
  | .hear _ h _ => h.credit h.utterance.strength
  | .pool a b => poolBook a.licensed b.licensed

/-- Physical support transported at each citation by its parse kernel. The
    calibration uses the original percept; a sender's declared strength is ignored. -/
def Evidence.physical : Evidence → Book
  | .seen _ x => directBook x
  | .hear s h _ => h.credit (s.physical h.reading.fact h.reading.depth)
  | .pool a b => poolBook a.physical b.physical

abbrev Gate := Channel → Book → Claim → Bool

/-- The log is part of this utterance's causal record. Only its speaker can
    receive the blame. Pooling requires both receipts to belong to the same resident. -/
def Admitted (gate : Gate) : Evidence → Prop
  | .seen .. => True
  | .hear s h receipt => Admitted gate s ∧ h.lattice ∈ (h.channel.receive h.utterance).support ∧
      (receipt.isSome = true ∨ gate h.channel s.licensed h.utterance = true)
  | .pool a b => a.owner = b.owner ∧ Admitted gate a ∧ Admitted gate b

structure LoggedLie where
  speaker : Resident
  receipt : Nat
  deriving DecidableEq, Repr

def Evidence.auditLog : Evidence → List LoggedLie
  | .seen .. => []
  | .hear s _ none => s.auditLog
  | .hear s _ (some id) => ⟨s.owner, id⟩ :: s.auditLog
  | .pool a b => a.auditLog ++ b.auditLog

theorem honest_chain_non_escalation (e : Evidence) (ok : Admitted auditAllCitable e)
    (honest : e.auditLog = []) (p : Fact) (d : Depth) : e.licensed p d ≤ e.physical p d := by
  induction e generalizing p d with
  | seen => exact Rat.le_refl
  | pool a b ha hb =>
    obtain ⟨_, aok, bok⟩ := ok
    obtain ⟨al, bl⟩ := List.append_eq_nil_iff.mp honest
    have hl := ha aok al p d
    have hr := hb bok bl p d
    change max _ _ ≤ max _ _
    grind
  | hear s h receipt ih =>
    cases receipt with
    | some id => contradiction
    | none =>
      obtain ⟨sok, hl, logged | gate⟩ := ok
      · contradiction
      unfold Evidence.licensed Evidence.physical Hop.credit
      split
      · rename_i hit
        have backing := (auditAllCitable_iff ..).mp gate h.lattice hl h.reading hit.2.2
        exact Rat.mul_le_mul_of_nonneg_right (Rat.le_trans backing (ih sok honest _ _))
          (Dist.mass_nonneg ..)
      · exact Rat.le_refl

theorem lie_isolated_to_commitment (e : Evidence) (ok : Admitted auditAllCitable e)
    (p : Fact) (d : Depth) (excess : e.physical p d < e.licensed p d) :
    ∃ receipt : LoggedLie, receipt ∈ e.auditLog := by
  cases h : e.auditLog with
  | nil => exact False.elim ((Rat.lt_iff_le_and_not_ge.mp excess).2
      (honest_chain_non_escalation e ok h p d))
  | cons x xs => exact ⟨x, by simp⟩

/-- Unconditional bound for the actual Markov experiment. Each citing listener
    can choose a reading after seeing its lattice. The scheduler can choose the next
    claim from the speaker's local book. Dropped utterances produce empty evidence. -/
structure Send where
  channel : Channel
  propose : Book → Claim
  listener : Resident
  identified : Bool
  cite : Lattice → Reading

def send (s : Send) (e : Evidence) : Dist Evidence :=
  let u := s.propose e.licensed
  if auditAllCitable s.channel e.licensed u then
    (s.channel.receive u).map fun l =>
      .hear e ⟨s.channel, u, s.listener, s.identified, l, s.cite l⟩ none
  else .pure (.seen s.listener none)

def replay : List Send → RowStochastic Evidence Evidence
  | [], e => .pure e
  | s :: ss, e => (send s e).bind (replay ss)

def experiment (r : Resident) (steps : List Send) : RowStochastic WorldState Evidence :=
  Dist.comp (observeKernel r) (fun x => replay steps (.seen r x))

def Clean (e : Evidence) := Admitted auditAllCitable e ∧ e.auditLog = []

theorem send_clean (s : Send) (e : Evidence) (he : Clean e) :
    ∀ t ∈ (send s e).support, Clean t := by
  unfold send
  dsimp only
  split
  · rename_i gate
    intro t ht
    obtain ⟨l, hl, h⟩ := (Dist.bind_support ..).mp ht
    simp only [Dist.support, List.mem_singleton] at h
    subst t
    exact ⟨⟨he.1, hl, Or.inr gate⟩, he.2⟩
  · simp [Dist.support, Clean, Admitted, Evidence.auditLog]

theorem replay_clean (steps : List Send) (e : Evidence) (he : Clean e) :
    ∀ t ∈ (replay steps e).support, Clean t := by
  induction steps generalizing e with
  | nil => simpa [replay, Dist.support] using he
  | cons s ss ih =>
    intro t ht
    obtain ⟨m, hm, ht⟩ := (Dist.bind_support ..).mp ht
    exact ih m (send_clean s e he m hm) t ht

theorem composed_warrant_bound (r : Resident) (w : WorldState) (steps : List Send)
    (p : Fact) (d : Depth) :
    (experiment r steps w).expect (fun t => t.licensed p d) ≤
    (experiment r steps w).expect (fun t => t.physical p d) := by
  apply Dist.expect_mono_on
  intro t ht
  obtain ⟨x, _, ht⟩ := (Dist.bind_support ..).mp ht
  have clean := replay_clean steps (.seen r x) ⟨trivial, rfl⟩ t ht
  exact honest_chain_non_escalation t clean.1 clean.2 p d

theorem physical_channel_lr (r : Resident) (a b : WorldState) (ratio : Rat)
    (h : Dist.LRBound (observeKernel r a) (observeKernel r b) ratio) (steps : List Send) :
    Dist.LRBound (experiment r steps a) (experiment r steps b) ratio :=
  Dist.postprocess_lr h _

/-- Entrywise likelihood-ratio DPI for any final listener decision. The two
    input hypotheses may be mixtures of worlds with correlated hidden facets. -/
theorem listener_decision_dpi (r : Resident) (a b : Dist WorldState) (steps : List Send)
    (ratio : Rat)
    (input : ∀ x, (a.bind (observeKernel r)).mass x ≤ ratio * (b.bind (observeKernel r)).mass x)
    (decision : Evidence → Bool) :
    (a.bind (experiment r steps)).expect (fun e => if decision e then 1 else 0) ≤
    ratio * (b.bind (experiment r steps)).expect (fun e => if decision e then 1 else 0) := by
  let k (x : Percept) := replay steps (.seen r x)
  have physicalLR := Dist.lr_of_atoms _ _ ratio input
  have transported := Dist.postprocess_lr physicalLR k
  have result := transported (fun e => if decision e then 1 else 0)
    (fun _ => by split <;> decide)
  simpa only [Dist.expect_bind, experiment, Dist.comp, k] using result

end Gorodok
