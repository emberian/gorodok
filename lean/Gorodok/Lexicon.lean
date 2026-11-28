import Gorodok.ChannelDPI

/-! The claim frame the town speaks, what it means, and which claims follow from which.

A claim is the seven slots the Russian parser fills. A world is a list of event
records. `Entails` is the syntactic relation the running gate uses (the Rust
function `weakening::entails`); `Entails.sound` proves it against the records.
`weakening lex` is that relation, enumerated over a finite lexicon, as the
`Weakening` the non-escalation theorem quantifies over. -/

namespace Gorodok
namespace Lexicon

inductive Aspect where
  | imperfective | perfective
  deriving DecidableEq, Repr

/-- Subject, object, instrument and place are optional. An absent slot says nothing. -/
structure Frame (Pred E : Type) where
  subject : Option E
  predicate : Pred
  aspect : Aspect
  object : Option E
  instrument : Option E
  place : Option E
  polarity : Bool
  deriving DecidableEq, Repr

/-- One thing that happened: somebody tried, and perhaps finished. -/
structure Event (Pred E : Type) where
  actor : E
  predicate : Pred
  object : Option E
  instrument : Option E
  place : Option E
  completed : Bool

variable {Pred E : Type}

/-- A slot of a claim is silent, or names what the other side has. -/
def Fits (claim other : Option E) : Prop := claim = none ∨ claim = other

theorem Fits.trans {a b c : Option E} (h : Fits a b) (k : Fits b c) : Fits a c := by
  unfold Fits at *
  rcases h with h | h
  · exact .inl h
  · exact h ▸ k

/-- The perfective says the act was finished. The imperfective says it was at least tried. -/
def Describes (f : Frame Pred E) (e : Event Pred E) : Prop :=
  f.predicate = e.predicate ∧ Fits f.subject (some e.actor) ∧ Fits f.object e.object ∧
  Fits f.instrument e.instrument ∧ Fits f.place e.place ∧
  (f.aspect = .perfective → e.completed = true)

/-- A positive claim says some record fits it. A negative claim says none does. -/
def Holds (w : List (Event Pred E)) (f : Frame Pred E) : Prop :=
  f.polarity = true ↔ ∃ e ∈ w, Describes f e

/-- `general` says no more than `specific` about any record. -/
def Covers (specific general : Frame Pred E) : Prop :=
  general.predicate = specific.predicate ∧ Fits general.subject specific.subject ∧
  Fits general.object specific.object ∧ Fits general.instrument specific.instrument ∧
  Fits general.place specific.place ∧
  (general.aspect = .perfective → specific.aspect = .perfective)

theorem Covers.describes {p q : Frame Pred E} (h : Covers p q) {e : Event Pred E}
    (d : Describes p e) : Describes q e := by
  obtain ⟨hp, hs, ho, hi, hl, ha⟩ := h
  obtain ⟨dp, ds, dob, di, dl, da⟩ := d
  exact ⟨hp.trans dp, hs.trans ds, ho.trans dob, hi.trans di, hl.trans dl, fun x => da (ha x)⟩

/-- Dropping a slot or the claim of completion weakens a positive claim and
    strengthens a negative one: «не открывал» entails «не открыл ключом». -/
def Entails (p q : Frame Pred E) : Prop :=
  p.polarity = q.polarity ∧ (if p.polarity then Covers p q else Covers q p)

theorem Entails.sound {p q : Frame Pred E} (h : Entails p q) (w : List (Event Pred E))
    (hp : Holds w p) : Holds w q := by
  obtain ⟨pol, cov⟩ := h
  unfold Holds at *
  cases hpol : p.polarity with
  | false =>
    have cov : Covers q p := by simpa [hpol] using cov
    have hq : q.polarity = false := by rw [← pol]; exact hpol
    have nobody : ¬ ∃ e ∈ w, Describes p e := fun ex => by
      have := hp.mpr ex
      rw [hpol] at this
      cases this
    constructor
    · intro h
      rw [hq] at h
      cases h
    · intro ⟨e, he, d⟩
      exact absurd ⟨e, he, cov.describes d⟩ nobody
  | true =>
    have cov : Covers p q := by simpa [hpol] using cov
    have hq : q.polarity = true := by rw [← pol]; exact hpol
    obtain ⟨e, he, d⟩ := hp.mp hpol
    exact ⟨fun _ => ⟨e, he, cov.describes d⟩, fun _ => hq⟩

/-- A positive slot may be kept or dropped. A silent negative slot may be
    filled with any name in the lexicon; a filled one stays. -/
def slotChoices (lex : List E) (positive : Bool) (s : Option E) : List (Option E) :=
  if positive then [s, none]
  else match s with
    | none => none :: lex.map some
    | some x => [some x]

def aspectChoices (positive : Bool) (a : Aspect) : List Aspect :=
  if positive then [a, .imperfective] else [a, .perfective]

theorem slot_refl (lex : List E) (b : Bool) (s : Option E) : s ∈ slotChoices lex b s := by
  unfold slotChoices
  cases b <;> cases s <;> simp

theorem slot_trans {lex : List E} {b : Bool} {s t u : Option E}
    (h : t ∈ slotChoices lex b s) (k : u ∈ slotChoices lex b t) : u ∈ slotChoices lex b s := by
  unfold slotChoices at *
  cases b <;> cases s <;> cases t <;> cases u <;> simp_all

theorem slot_positive {lex : List E} {s t : Option E} (h : t ∈ slotChoices lex true s) :
    Fits t s := by
  unfold slotChoices at h
  unfold Fits
  cases s <;> cases t <;> simp_all

theorem slot_negative {lex : List E} {s t : Option E} (h : t ∈ slotChoices lex false s) :
    Fits s t := by
  unfold slotChoices at h
  unfold Fits
  cases s <;> cases t <;> simp_all

theorem aspect_refl (b : Bool) (a : Aspect) : a ∈ aspectChoices b a := by
  unfold aspectChoices
  cases b <;> simp

theorem aspect_trans {b : Bool} {a c d : Aspect}
    (h : c ∈ aspectChoices b a) (k : d ∈ aspectChoices b c) : d ∈ aspectChoices b a := by
  unfold aspectChoices at *
  cases b <;> cases a <;> cases c <;> cases d <;> simp_all

theorem aspect_positive {a c : Aspect} (h : c ∈ aspectChoices true a) :
    c = .perfective → a = .perfective := by
  unfold aspectChoices at h
  cases a <;> cases c <;> simp_all

theorem aspect_negative {a c : Aspect} (h : c ∈ aspectChoices false a) :
    a = .perfective → c = .perfective := by
  unfold aspectChoices at h
  cases a <;> cases c <;> simp_all

/-- Every claim that follows from `p` and names nothing new outside the lexicon. -/
def consequences (lex : List E) (p : Frame Pred E) : List (Frame Pred E) :=
  (slotChoices lex p.polarity p.subject).flatMap fun s =>
  (aspectChoices p.polarity p.aspect).flatMap fun a =>
  (slotChoices lex p.polarity p.object).flatMap fun o =>
  (slotChoices lex p.polarity p.instrument).flatMap fun i =>
  (slotChoices lex p.polarity p.place).map fun l =>
    ⟨s, p.predicate, a, o, i, l, p.polarity⟩

theorem mem_consequences (lex : List E) (p q : Frame Pred E) : q ∈ consequences lex p ↔
    q.predicate = p.predicate ∧ q.polarity = p.polarity ∧
    q.subject ∈ slotChoices lex p.polarity p.subject ∧
    q.aspect ∈ aspectChoices p.polarity p.aspect ∧
    q.object ∈ slotChoices lex p.polarity p.object ∧
    q.instrument ∈ slotChoices lex p.polarity p.instrument ∧
    q.place ∈ slotChoices lex p.polarity p.place := by
  obtain ⟨qs, qp, qa, qo, qi, ql, qpol⟩ := q
  simp only [consequences, List.mem_flatMap, List.mem_map, Frame.mk.injEq]
  constructor
  · rintro ⟨s, hs, a, ha, o, ho, i, hi, l, hl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
    exact ⟨rfl, rfl, hs, ha, ho, hi, hl⟩
  · rintro ⟨rfl, rfl, hs, ha, ho, hi, hl⟩
    exact ⟨_, hs, _, ha, _, ho, _, hi, _, hl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem consequences_entails {lex : List E} {p q : Frame Pred E}
    (h : q ∈ consequences lex p) : Entails p q := by
  obtain ⟨hp, hpol, hs, ha, ho, hi, hl⟩ := (mem_consequences ..).mp h
  refine ⟨hpol.symm, ?_⟩
  cases hb : p.polarity with
  | false =>
    rw [hb] at hs ha ho hi hl
    have cov : Covers q p := ⟨hp.symm, slot_negative hs, slot_negative ho, slot_negative hi,
      slot_negative hl, aspect_negative ha⟩
    simpa using cov
  | true =>
    rw [hb] at hs ha ho hi hl
    have cov : Covers p q := ⟨hp, slot_positive hs, slot_positive ho, slot_positive hi,
      slot_positive hl, aspect_positive ha⟩
    simpa using cov

/-- A name is new in `t` when `s` was silent there. -/
def Known (lex : List E) (s t : Option E) : Prop := s = none → ∀ x, t = some x → x ∈ lex

theorem fits_slot_positive {lex : List E} {s t : Option E} (h : Fits t s) :
    t ∈ slotChoices lex true s := by
  unfold slotChoices
  unfold Fits at h
  cases s <;> cases t <;> simp_all

theorem fits_slot_negative {lex : List E} {s t : Option E} (h : Fits s t) (k : Known lex s t) :
    t ∈ slotChoices lex false s := by
  unfold slotChoices
  unfold Fits at h
  unfold Known at k
  cases s <;> cases t <;> simp_all

/-- The enumeration misses nothing: every entailed claim whose new names are
    in the lexicon is listed. Positive claims never need new names. -/
theorem entails_mem_consequences {lex : List E} {p q : Frame Pred E} (h : Entails p q)
    (names : p.polarity = false → Known lex p.subject q.subject ∧ Known lex p.object q.object ∧
      Known lex p.instrument q.instrument ∧ Known lex p.place q.place) :
    q ∈ consequences lex p := by
  obtain ⟨pol, cov⟩ := h
  apply (mem_consequences ..).mpr
  cases hb : p.polarity with
  | false =>
    obtain ⟨ks, ko, ki, kl⟩ := names hb
    have cov : Covers q p := by simpa [hb] using cov
    obtain ⟨cp, cs, co, ci, cl, ca⟩ := cov
    refine ⟨cp.symm, by rw [← pol]; exact hb, fits_slot_negative cs ks, ?_,
      fits_slot_negative co ko, fits_slot_negative ci ki, fits_slot_negative cl kl⟩
    unfold aspectChoices
    revert ca
    cases p.aspect <;> cases q.aspect <;> simp
  | true =>
    have cov : Covers p q := by simpa [hb] using cov
    obtain ⟨cp, cs, co, ci, cl, ca⟩ := cov
    refine ⟨cp, by rw [← pol]; exact hb, fits_slot_positive cs, ?_,
      fits_slot_positive co, fits_slot_positive ci, fits_slot_positive cl⟩
    unfold aspectChoices
    revert ca
    cases p.aspect <;> cases q.aspect <;> simp

/-- The running relation as the `Weakening` of the channel development. -/
def weakening (lex : List E) : Weakening (Frame Pred E) where
  consequences := consequences lex
  refl p := (mem_consequences ..).mpr ⟨rfl, rfl, slot_refl .., aspect_refl .., slot_refl ..,
    slot_refl .., slot_refl ..⟩
  trans hpq hqr := by
    obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := (mem_consequences ..).mp hpq
    obtain ⟨b1, b2, b3, b4, b5, b6, b7⟩ := (mem_consequences ..).mp hqr
    rw [a2] at b3 b4 b5 b6 b7
    exact (mem_consequences ..).mpr ⟨b1.trans a1, b2.trans a2, slot_trans a3 b3,
      aspect_trans a4 b4, slot_trans a5 b5, slot_trans a6 b6, slot_trans a7 b7⟩

/-- What a speaker's words commit to, as the parser reads them. -/
inductive Marker where
  /-- Unmarked assertion. -/
  | direct
  /-- «оказывается»: the speaker's own fresh evidence. -/
  | okazyvaetsya
  /-- «мол» with or without a named source in the clause. -/
  | mol (named : Bool)
  /-- «говорят». -/
  | govoryat
  /-- «якобы». -/
  | yakoby
  deriving DecidableEq, Repr

def Marker.depth : Marker → Depth
  | .direct | .okazyvaetsya => .direct
  | .mol true => .namedReport
  | .mol false | .govoryat => .anonymousReport
  | .yakoby => .dubitative

variable [DecidableEq Pred] [DecidableEq E]

/-- The non-escalation theorem at the relation the gate runs. -/
theorem honest_chain_non_escalation (lex : List E) (e : Evidence R (Frame Pred E) W L)
    (ok : Admitted (weakening lex) (auditAllCitable (weakening lex)) e)
    (honest : e.auditLog = []) (p : Frame Pred E) (d : Depth) :
    e.licensed (weakening lex) p d ≤ e.physical (weakening lex) p d :=
  Gorodok.honest_chain_non_escalation (weakening lex) e ok honest p d

/-- If every seen claim is true of the records, then in an admitted chain with
    no logged lie every claim that anyone is licensed to make, at any positive
    confidence and any depth, is true of the same records. -/
theorem honest_grounded_chain_is_true (lex : List E) (w : List (Event Pred E))
    (e : Evidence R (Frame Pred E) W L)
    (ok : Admitted (weakening lex) (auditAllCitable (weakening lex)) e)
    (honest : e.auditLog = []) (grounded : e.Grounded (Holds w))
    (p : Frame Pred E) (d : Depth) (pos : 0 < e.licensed (weakening lex) p d) : Holds w p := by
  have bound := Gorodok.honest_chain_non_escalation (weakening lex) e ok honest p d
  have physical : 0 < e.physical (weakening lex) p d := by
    apply Classical.byContradiction
    intro no
    exact (Rat.lt_iff_le_and_not_ge.mp pos).2 (Rat.le_trans bound (Rat.not_lt.mp no))
  exact physical_positive_true (weakening lex) (Holds w)
    (fun hq hp => (consequences_entails hq).sound w hp) e grounded p d physical

end Lexicon
end Gorodok
