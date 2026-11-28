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

/-- Only words heard from the witness can be repeated under the witness's name.
    A report that was already a report when it arrived is repeated as 'говорят'. -/
def Depth.relay (d : Depth) (identified : Bool) : Depth :=
  match d with
  | .dubitative => .dubitative
  | .direct => if identified then .namedReport else .anonymousReport
  | _ => .anonymousReport

structure Reading (PropSym : Type) where
  fact : PropSym
  depth : Depth
  deriving DecidableEq, Repr

inductive ParsedClaim (PropSym : Type) where
  | unresolved | assertion (q : Reading PropSym)
  deriving DecidableEq, Repr

structure Claim (PropSym : Type) where
  intended : Reading PropSym
  strength : Rat
  nonneg : 0 ≤ strength
  bounded : strength ≤ 1

structure Channel (PropSym Wave Lat : Type) where
  silence : Wave
  Realize : RowStochastic (Claim PropSym) Wave
  AcousticZipa : RowStochastic Wave Lat
  Parse : RowStochastic Lat (ParsedClaim PropSym)
  /-- A further cut that speaker and listeners of this channel share. The town
      uses one half (`Dist.majority_is_unique`); the theorems hold for any. -/
  cut : Rat := 0

def Channel.receive (c : Channel P W L) := Dist.comp c.Realize c.AcousticZipa
def Channel.speech (c : Channel P W L) := Dist.comp c.receive c.Parse

/-- Enumerate all consequences of ONE fact. The town alphabet itself may be infinite.
    Membership is the entailment relation, so a checker cannot omit a semantic
    consequence from a separate candidate list. -/
structure Weakening (PropSym : Type) where
  consequences : PropSym → List PropSym
  refl : ∀ p, p ∈ consequences p
  trans : ∀ {p q r}, q ∈ consequences p → r ∈ consequences q → r ∈ consequences p

def Reading.Entails (r : Reading P) (sem : Weakening P) (q : Reading P) : Prop :=
  q.fact ∈ sem.consequences r.fact ∧ r.depth.rank ≤ q.depth.rank

instance [DecidableEq P] (r : Reading P) (sem : Weakening P) (q : Reading P) :
    Decidable (r.Entails sem q) := inferInstanceAs (Decidable (_ ∧ _))

private def contributions [DecidableEq P] (sem : Weakening P) (q : Reading P) :
    ParsedClaim P → Rat
  | .unresolved => 0
  | .assertion r => if r.Entails sem q then 1 else 0

/-- Integrate an indicator once per parse outcome, independently of how many
    logical derivations establish entailment. Unresolved paths contribute zero. -/
def entailedMass [DecidableEq P] (sem : Weakening P) (row : Dist (ParsedClaim P))
    (q : Reading P) : Rat := row.expect (contributions sem q)

theorem entailedMass_nonneg [DecidableEq P] (sem : Weakening P)
    (row : Dist (ParsedClaim P)) (q : Reading P) : 0 ≤ entailedMass sem row q := by
  apply Dist.expect_nonneg
  intro x
  cases x with
  | unresolved => exact Rat.le_refl
  | assertion r => simp only [contributions]; split <;> decide

theorem entailedMass_mono [DecidableEq P] (sem : Weakening P) (row : Dist (ParsedClaim P))
    {a b : Reading P} (hab : a.Entails sem b) : entailedMass sem row a ≤ entailedMass sem row b := by
  apply Dist.expect_mono
  intro x
  cases x with
  | unresolved => exact Rat.le_refl
  | assertion r =>
    have trans (h : r.Entails sem a) : r.Entails sem b :=
      ⟨sem.trans h.1 hab.1, Nat.le_trans h.2 hab.2⟩
    simp only [contributions]
    by_cases ha : r.Entails sem a
    · simp [ha, trans ha]
    · simp [ha]; split <;> decide

private def depths : List Depth := [.direct, .namedReport, .anonymousReport, .dubitative]

private def targetsOf (sem : Weakening P) : ParsedClaim P → List (Reading P)
  | .unresolved => []
  | .assertion r => (sem.consequences r.fact).flatMap fun f =>
      (depths.filter (fun d => r.depth.rank ≤ d.rank)).map (fun d => ⟨f, d⟩)

def targets [DecidableEq P] (sem : Weakening P) (row : Dist (ParsedClaim P)) :=
  (row.support.flatMap (targetsOf sem)).eraseDups

/-- Coverage follows from numerical mass, even for a target absent from parse support. -/
theorem mem_targets_of_positive [DecidableEq P] (sem : Weakening P)
    (row : Dist (ParsedClaim P)) (q : Reading P) (pos : 0 < entailedMass sem row q) :
    q ∈ targets sem row := by
  apply Classical.byContradiction
  intro absent
  have upper : row.expect (contributions sem q) ≤ row.expect (fun _ => 0) := by
    apply Dist.expect_mono_on
    intro x hx
    cases x with
    | unresolved => exact Rat.le_refl
    | assertion r =>
      simp only [contributions]
      split
      · rename_i hit
        apply False.elim ∘ absent
        apply List.mem_eraseDups.mpr
        apply List.mem_flatMap.mpr ⟨.assertion r, hx, ?_⟩
        apply List.mem_flatMap.mpr ⟨q.fact, hit.1, ?_⟩
        apply List.mem_map.mpr ⟨q.depth, ?_, rfl⟩
        have hd : q.depth ∈ depths := by cases q.depth <;> decide
        simp [List.mem_filter, hd, hit.2]
      · exact Rat.le_refl
  rw [Dist.expect_const] at upper
  exact (Rat.lt_iff_le_and_not_ge.mp pos).2 upper

/-- Calibrate silence against the same pooled events and depth policy used in speech,
    and never go below the channel's shared cut. -/
def tauHear [DecidableEq P] (sem : Weakening P) (c : Channel P W L) : Rat :=
  let noise := (Dist.comp c.AcousticZipa c.Parse) c.silence
  (targets sem noise).foldr (fun q acc => max (entailedMass sem noise q) acc) c.cut

/-- A reading is heard only if it carries strictly more than the room's own noise does. -/
private def reaches (threshold mass : Rat) : Bool := decide (0 < mass ∧ threshold < mass)

def citable [DecidableEq P] (sem : Weakening P) (c : Channel P W L) (l : L) (q : Reading P) :=
  reaches (tauHear sem c) (entailedMass sem (c.Parse l) q)

abbrev Book (PropSym : Type) := PropSym → Depth → Rat

def Warrant (book : Book P) (q : Reading P) (amount : Rat) : Prop := amount ≤ book q.fact q.depth

instance (b : Book P) (q : Reading P) (x : Rat) : Decidable (Warrant b q x) :=
  inferInstanceAs (Decidable (x ≤ b q.fact q.depth))

def auditAllCitable [DecidableEq P] (sem : Weakening P) (c : Channel P W L) (s : Book P)
    (u : Claim P) : Bool :=
  let threshold := tauHear sem c
  (c.receive u).support.all fun l =>
    let row := c.Parse l
    (targets sem row).all fun q =>
      !reaches threshold (entailedMass sem row q) || decide (Warrant s q u.strength)

theorem auditAllCitable_iff [DecidableEq P] (sem : Weakening P) (c : Channel P W L)
    (s : Book P) (u : Claim P) :
    auditAllCitable sem c s u = true ↔
    ∀ l ∈ (c.receive u).support, ∀ q, citable sem c l q = true → Warrant s q u.strength := by
  change ((c.receive u).support.all fun l => (targets sem (c.Parse l)).all fun q =>
    !citable sem c l q || decide (Warrant s q u.strength)) = true ↔ _
  simp only [List.all_eq_true]
  constructor
  · intro h l hl q hc
    have pos := (of_decide_eq_true hc).1
    simpa [hc] using h l hl q (mem_targets_of_positive sem _ q pos)
  · intro h l hl q _
    cases hc : citable sem c l q <;> simp [hc, h l hl]

structure Hop (Resident P W L : Type) where
  channel : Channel P W L
  utterance : Claim P
  listener : Resident
  identified : Bool
  lattice : L
  reading : Reading P

inductive Evidence (Resident P W L : Type) where
  | seen (owner : Resident) (facts : List P)
  | hear (sender : Evidence Resident P W L) (hop : Hop Resident P W L) (lieReceipt : Option Nat)
  /-- The gate refused the sender's utterance: the listener heard nothing, and knows it. -/
  | refused (sender : Evidence Resident P W L) (listener : Resident)
  | pool (left right : Evidence Resident P W L)

def Evidence.owner : Evidence R P W L → R
  | .seen r _ => r
  | .hear _ h _ => h.listener
  | .refused _ l => l
  | .pool a _ => a.owner

def directBook [DecidableEq P] (sem : Weakening P) (facts : List P) : Book P := fun f _ =>
  if facts.any (fun p => (sem.consequences p).contains f) then 1 else 0

def poolBook (a b : Book P) : Book P := fun f d => max (a f d) (b f d)

def Hop.credit [DecidableEq P] (h : Hop R P W L) (sem : Weakening P) (amount : Rat) : Book P := fun f d =>
  if f ∈ sem.consequences h.reading.fact ∧ (h.reading.depth.relay h.identified).rank ≤ d.rank ∧
      citable sem h.channel h.lattice h.reading then amount * entailedMass sem (h.channel.Parse h.lattice) h.reading
  else 0

def Evidence.licensed [DecidableEq P] (sem : Weakening P) : Evidence R P W L → Book P
  | .seen _ fs => directBook sem fs
  | .hear _ h _ => h.credit sem h.utterance.strength
  | .refused .. => fun _ _ => 0
  | .pool a b => poolBook (a.licensed sem) (b.licensed sem)

def Evidence.physical [DecidableEq P] (sem : Weakening P) : Evidence R P W L → Book P
  | .seen _ fs => directBook sem fs
  | .hear s h _ => h.credit sem (s.physical sem h.reading.fact h.reading.depth)
  | .refused .. => fun _ _ => 0
  | .pool a b => poolBook (a.physical sem) (b.physical sem)

abbrev Gate (P W L : Type) := Channel P W L → Book P → Claim P → Bool

def Admitted [DecidableEq P] (sem : Weakening P) (gate : Gate P W L) : Evidence R P W L → Prop
  | .seen .. => True
  | .hear s h receipt => Admitted sem gate s ∧ h.lattice ∈ (h.channel.receive h.utterance).support ∧
      (receipt.isSome = true ∨ gate h.channel (s.licensed sem) h.utterance = true)
  | .refused s _ => Admitted sem gate s
  | .pool a b => a.owner = b.owner ∧ Admitted sem gate a ∧ Admitted sem gate b

structure LoggedLie (Resident : Type) where
  speaker : Resident
  receipt : Nat
  deriving DecidableEq, Repr

def Evidence.auditLog : Evidence R P W L → List (LoggedLie R)
  | .seen .. => []
  | .hear s _ none => s.auditLog
  | .hear s _ (some id) => ⟨s.owner, id⟩ :: s.auditLog
  | .refused s _ => s.auditLog
  | .pool a b => a.auditLog ++ b.auditLog

/-- Each logged lie with the reading its listener took from it. The logged
    resident is the owner of the sending evidence: the one who spoke ungated. -/
def Evidence.lieCites : Evidence R P W L → List (LoggedLie R × Reading P)
  | .seen .. => []
  | .hear s _ none => s.lieCites
  | .hear s h (some id) => (⟨s.owner, id⟩, h.reading) :: s.lieCites
  | .refused s _ => s.lieCites
  | .pool a b => a.lieCites ++ b.lieCites

/-- Every `seen` leaf holds only facts that satisfy `T`. -/
def Evidence.Grounded (T : P → Prop) : Evidence R P W L → Prop
  | .seen _ fs => ∀ f ∈ fs, T f
  | .hear s _ _ => s.Grounded T
  | .refused s _ => s.Grounded T
  | .pool a b => a.Grounded T ∧ b.Grounded T

variable [DecidableEq P] (sem : Weakening P)

theorem honest_chain_non_escalation (e : Evidence R P W L)
    (ok : Admitted sem (auditAllCitable sem) e) (honest : e.auditLog = []) (p : P) (d : Depth) :
    e.licensed sem p d ≤ e.physical sem p d := by
  induction e generalizing p d with
  | seen => exact Rat.le_refl
  | refused => exact Rat.le_refl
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
          (entailedMass_nonneg ..)
      · exact Rat.le_refl

omit [DecidableEq P] in
theorem lieCites_log (e : Evidence R P W L) : e.lieCites.map Prod.fst = e.auditLog := by
  induction e with
  | seen => rfl
  | refused s l ih => exact ih
  | pool a b ha hb => simp [Evidence.lieCites, Evidence.auditLog, ha, hb]
  | hear s h receipt ih => cases receipt <;> simp [Evidence.lieCites, Evidence.auditLog, ih]

/-- Any excess of licensed over physical confidence, at any fact and depth and
    after any number of gated relays, is at a consequence of a reading that
    some listener took from a logged lie. Nothing else in the book is inflated. -/
theorem escalation_traces_to_a_logged_lie (e : Evidence R P W L)
    (ok : Admitted sem (auditAllCitable sem) e) (p : P) (d : Depth)
    (excess : e.physical sem p d < e.licensed sem p d) :
    ∃ entry ∈ e.lieCites, p ∈ sem.consequences entry.2.fact := by
  induction e generalizing p d with
  | seen => exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp excess).2
  | refused => exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp excess).2
  | pool a b ha hb =>
    obtain ⟨_, aok, bok⟩ := ok
    have side : a.physical sem p d < a.licensed sem p d ∨ b.physical sem p d < b.licensed sem p d := by
      change max _ _ < max _ _ at excess
      grind
    rcases side with h | h
    · obtain ⟨x, hx, hp⟩ := ha aok p d h
      exact ⟨x, List.mem_append_left _ hx, hp⟩
    · obtain ⟨x, hx, hp⟩ := hb bok p d h
      exact ⟨x, List.mem_append_right _ hx, hp⟩
  | hear s h receipt ih =>
    obtain ⟨sok, hl, gate⟩ := ok
    unfold Evidence.licensed Evidence.physical Hop.credit at excess
    split at excess
    · rename_i hit
      cases receipt with
      | some id => exact ⟨(⟨s.owner, id⟩, h.reading), by simp [Evidence.lieCites], hit.1⟩
      | none =>
        rcases gate with logged | gate
        · contradiction
        have backing := (auditAllCitable_iff ..).mp gate h.lattice hl h.reading hit.2.2
        have up : s.physical sem h.reading.fact h.reading.depth <
            s.licensed sem h.reading.fact h.reading.depth := by
          apply Classical.byContradiction
          intro no
          exact (Rat.lt_iff_le_and_not_ge.mp excess).2
            (Rat.mul_le_mul_of_nonneg_right (Rat.le_trans backing (Rat.not_lt.mp no))
              (entailedMass_nonneg ..))
        obtain ⟨x, hx, hp⟩ := ih sok _ _ up
        exact ⟨x, hx, sem.trans hp hit.1⟩
    · exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp excess).2

/-- If the seen facts satisfy a predicate that consequences preserve, every fact
    with positive physical confidence satisfies it too. Mishearing cannot break
    this: a hop gives credit only at consequences of the reading it cites, in
    proportion to the sender's own physical confidence in that reading. -/
theorem physical_positive_true (T : P → Prop)
    (closed : ∀ {p q : P}, q ∈ sem.consequences p → T p → T q)
    (e : Evidence R P W L) (grounded : e.Grounded T) (p : P) (d : Depth)
    (pos : 0 < e.physical sem p d) : T p := by
  induction e generalizing p d with
  | seen r fs =>
    unfold Evidence.physical directBook at pos
    split at pos
    · rename_i h
      obtain ⟨x, hx, hc⟩ := List.any_eq_true.mp h
      exact closed (by simpa using hc) (grounded x hx)
    · exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp pos).2
  | refused => exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp pos).2
  | pool a b ha hb =>
    have side : 0 < a.physical sem p d ∨ 0 < b.physical sem p d := by
      change 0 < max _ _ at pos
      grind
    rcases side with h | h
    · exact ha grounded.1 p d h
    · exact hb grounded.2 p d h
  | hear s h receipt ih =>
    unfold Evidence.physical Hop.credit at pos
    split at pos
    · rename_i hit
      have amount : 0 < s.physical sem h.reading.fact h.reading.depth := by
        apply Classical.byContradiction
        intro no
        have := Rat.mul_le_mul_of_nonneg_right (Rat.not_lt.mp no)
          (entailedMass_nonneg sem (h.channel.Parse h.lattice) h.reading)
        rw [Rat.zero_mul] at this
        exact (Rat.lt_iff_le_and_not_ge.mp pos).2 this
      exact closed hit.1 (ih grounded _ _ amount)
    · exact absurd Rat.le_refl (Rat.lt_iff_le_and_not_ge.mp pos).2

structure Send (Resident P W L : Type) where
  channel : Channel P W L
  propose : Book P → Claim P
  listener : Resident
  identified : Bool
  cite : L → Reading P

def send (s : Send R P W L) (e : Evidence R P W L) : Dist (Evidence R P W L) :=
  let u := s.propose (e.licensed sem)
  if auditAllCitable sem s.channel (e.licensed sem) u then
    (s.channel.receive u).map fun l =>
      .hear e ⟨s.channel, u, s.listener, s.identified, l, s.cite l⟩ none
  else .pure (.refused e s.listener)

def replay : List (Send R P W L) → RowStochastic (Evidence R P W L) (Evidence R P W L)
  | [], e => .pure e
  | s :: ss, e => (send sem s e).bind (replay ss)

def Clean (e : Evidence R P W L) := Admitted sem (auditAllCitable sem) e ∧ e.auditLog = []

theorem send_clean (s : Send R P W L) (e : Evidence R P W L) (he : Clean sem e) :
    ∀ t ∈ (send sem s e).support, Clean sem t := by
  unfold send
  dsimp only
  split
  · rename_i gate
    intro t ht
    obtain ⟨l, hl, h⟩ := (Dist.bind_support ..).mp ht
    simp only [Dist.support, List.mem_singleton] at h
    subst t
    exact ⟨⟨he.1, hl, Or.inr gate⟩, he.2⟩
  · intro t ht
    simp only [Dist.support, List.mem_singleton] at ht
    subst t
    exact ⟨he.1, he.2⟩

theorem replay_clean (steps : List (Send R P W L)) (e : Evidence R P W L) (he : Clean sem e) :
    ∀ t ∈ (replay sem steps e).support, Clean sem t := by
  induction steps generalizing e with
  | nil => simpa [replay, Dist.support] using he
  | cons s ss ih =>
    intro t ht
    obtain ⟨m, hm, ht⟩ := (Dist.bind_support ..).mp ht
    exact ih m (send_clean sem s e he m hm) t ht

variable (s : SensoryProjection R World Stimulus Percept) (facts : Percept → List P)

def experiment (r : R) (steps : List (Send R P W L)) : RowStochastic World (Evidence R P W L) :=
  Dist.comp (observeKernel s r) (fun x => replay sem steps (.seen r (facts x)))

/-- Quantifies over gated sends only: `send` never writes a lie receipt. -/
theorem honest_replay_warrant_bound (r : R) (w : World) (steps : List (Send R P W L)) (p : P) (d : Depth) :
    (experiment sem s facts r steps w).expect (fun t => t.licensed sem p d) ≤
    (experiment sem s facts r steps w).expect (fun t => t.physical sem p d) := by
  apply Dist.expect_mono_on
  intro t ht
  obtain ⟨x, _, ht⟩ := (Dist.bind_support ..).mp ht
  have clean := replay_clean sem steps (.seen r (facts x)) ⟨trivial, rfl⟩ t ht
  exact honest_chain_non_escalation sem t clean.1 clean.2 p d

theorem physical_channel_lr (r : R) (a b : World) (ratio : Rat)
    (h : Dist.LRBound (observeKernel s r a) (observeKernel s r b) ratio) (steps : List (Send R P W L)) :
    Dist.LRBound (experiment sem s facts r steps a) (experiment sem s facts r steps b) ratio :=
  Dist.postprocess_lr h _

theorem listener_decision_dpi [DecidableEq Percept] (r : R) (a b : Dist World) (steps : List (Send R P W L))
    (ratio : Rat)
    (input : ∀ x, (a.bind (observeKernel s r)).mass x ≤ ratio * (b.bind (observeKernel s r)).mass x)
    (decision : Evidence R P W L → Bool) :
    (a.bind (experiment sem s facts r steps)).expect (fun e => if decision e then 1 else 0) ≤
    ratio * (b.bind (experiment sem s facts r steps)).expect (fun e => if decision e then 1 else 0) := by
  let k (x : Percept) := replay sem steps (.seen r (facts x))
  have physicalLR := Dist.lr_of_atoms _ _ ratio input
  have transported := Dist.postprocess_lr physicalLR k
  have result := transported (fun e => if decision e then 1 else 0)
    (fun _ => by split <;> decide)
  simpa only [Dist.expect_bind, experiment, Dist.comp, k] using result

end Gorodok
