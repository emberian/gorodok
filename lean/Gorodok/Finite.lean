import Std

namespace Gorodok

/-- A finite probability tree. Different paths to the same outcome add mass.
    Each internal node carries its exact row-normalization certificate. -/
structure Split where
  left : Rat
  right : Rat
  nonnegL : 0 ≤ left
  nonnegR : 0 ≤ right
  total : left + right = 1

inductive Dist (α : Type) where
  | pure (x : α)
  | mix (w : Split) (l r : Dist α)

abbrev RowStochastic (α β : Type) := α → Dist β

namespace Dist

def expect : Dist α → (α → Rat) → Rat
  | .pure x, f => f x
  | .mix w l r, f => w.left * l.expect f + w.right * r.expect f

def bind : Dist α → RowStochastic α β → Dist β
  | .pure x, k => k x
  | .mix w l r, k => .mix w (l.bind k) (r.bind k)

def map (d : Dist α) (f : α → β) := d.bind (fun x => .pure (f x))

def comp (k : RowStochastic α β) (l : RowStochastic β γ) : RowStochastic α γ :=
  fun x => (k x).bind l

@[simp] theorem expect_const (d : Dist α) (c : Rat) : d.expect (fun _ => c) = c := by
  induction d with
  | pure => rfl
  | mix w l r hl hr =>
    simp only [expect, hl, hr, ← Rat.add_mul, w.total, Rat.one_mul]

@[simp] theorem expect_bind (d : Dist α) (k : RowStochastic α β) (f : β → Rat) :
    (d.bind k).expect f = d.expect (fun x => (k x).expect f) := by
  induction d <;> simp_all [expect, bind]

@[simp] theorem expect_map (d : Dist α) (g : α → β) (f : β → Rat) :
    (d.map g).expect f = d.expect (fun x => f (g x)) := expect_bind ..

def mass [DecidableEq α] (d : Dist α) (x : α) := d.expect (fun y => if y = x then 1 else 0)

theorem expect_mono (d : Dist α) {f g : α → Rat} (h : ∀ x, f x ≤ g x) :
    d.expect f ≤ d.expect g := by
  induction d with
  | pure x => exact h x
  | mix w l r hl hr =>
    exact Rat.le_trans (Rat.add_le_add_right.mpr (Rat.mul_le_mul_of_nonneg_left hl w.nonnegL))
      (Rat.add_le_add_left.mpr (Rat.mul_le_mul_of_nonneg_left hr w.nonnegR))

theorem expect_nonneg (d : Dist α) {f : α → Rat} (h : ∀ x, 0 ≤ f x) : 0 ≤ d.expect f :=
  d.expect_const 0 ▸ d.expect_mono h

theorem mass_nonneg [DecidableEq α] (d : Dist α) (x : α) : 0 ≤ d.mass x :=
  d.expect_nonneg (fun y => by split <;> decide)

theorem mass_le_one [DecidableEq α] (d : Dist α) (x : α) : d.mass x ≤ 1 := by
  rw [← expect_const d 1]
  exact expect_mono d (fun y => by split <;> decide)

-- Equality of laws ignores the shape of the sampler and the ordering of leaves.
def SameLaw (a b : Dist α) := ∀ f : α → Rat, a.expect f = b.expect f

theorem SameLaw.bind {a b : Dist α} (h : SameLaw a b) (k : RowStochastic α β) :
    SameLaw (a.bind k) (b.bind k) := fun f => by simp only [expect_bind]; apply h

/-- Division-free likelihood-ratio bound, including observations of zero probability. -/
def LRBound (a b : Dist α) (c : Rat) :=
  ∀ f : α → Rat, (∀ x, 0 ≤ f x) → a.expect f ≤ c * b.expect f

/-- A basis of point tests suffices for the ratio bound on any finite alphabet.
    This gives the input hypothesis directly in terms of matrix entries. -/
private def sumAt (keys : List α) (f : α → Rat) : Rat :=
  match keys with
  | [] => 0
  | x :: xs => f x + sumAt xs f

private theorem sum_scale (keys : List α) (f : α → Rat) (c : Rat) :
    sumAt keys (fun x => c * f x) = c * sumAt keys f := by
  induction keys <;> simp_all [sumAt, Rat.mul_add]

private theorem sum_mono (keys : List α) {f g : α → Rat} (h : ∀ x, f x ≤ g x) :
    sumAt keys f ≤ sumAt keys g := by
  induction keys with
  | nil => exact Rat.le_refl
  | cons x xs ih => exact Rat.le_trans (Rat.add_le_add_right.mpr (h x)) (Rat.add_le_add_left.mpr ih)

private theorem expect_add (d : Dist α) (f g : α → Rat) :
    d.expect (fun x => f x + g x) = d.expect f + d.expect g := by
  induction d <;> simp_all [expect, Rat.mul_add] <;> grind

/-- Two different outcomes share at most the whole mass. -/
theorem mass_pair_le_one [DecidableEq α] (d : Dist α) {x y : α} (h : x ≠ y) :
    d.mass x + d.mass y ≤ 1 := by
  have bound : d.expect (fun z => (if z = x then (1 : Rat) else 0) + (if z = y then 1 else 0)) ≤
      d.expect (fun _ => 1) := by
    apply expect_mono
    intro z
    split <;> split
    · exact absurd (‹z = x›.symm.trans ‹z = y›) h
    · decide +kernel
    · decide +kernel
    · decide +kernel
  rw [expect_add, expect_const] at bound
  exact bound

/-- Strictly more than half the mass belongs to at most one outcome. One half
    is the smallest cut with this property: at any lower cut a two-way split
    just above it makes both outcomes pass. -/
theorem majority_is_unique [DecidableEq α] (d : Dist α) {x y : α}
    (hx : 1/2 < d.mass x) (hy : 1/2 < d.mass y) : x = y := by
  apply Classical.byContradiction
  intro ne
  have := d.mass_pair_le_one ne
  grind

private theorem expect_scale (d : Dist α) (f : α → Rat) (c : Rat) :
    d.expect (fun x => f x * c) = d.expect f * c := by
  induction d <;> simp_all [expect, Rat.add_mul, Rat.mul_assoc]

private theorem sum_point [DecidableEq α] (keys : List α) (uniq : keys.Nodup) (f : α → Rat) (x : α) :
    sumAt keys (fun y => (if x = y then (1 : Rat) else 0) * f y) =
    (if x ∈ keys then f x else 0) := by
  induction keys with
  | nil => simp [sumAt]
  | cons y ys ih =>
    obtain ⟨fresh, tail⟩ := List.nodup_cons.mp uniq
    by_cases h : x = y
    · subst y; simp [sumAt, ih tail, fresh, Rat.add_zero]
    · simp [sumAt, ih tail, h, Rat.zero_add]

private theorem expand (d : Dist α) [DecidableEq α] (keys : List α) (f : α → Rat) :
    d.expect (fun x => sumAt keys (fun y => (if x = y then (1 : Rat) else 0) * f y)) =
    sumAt keys (fun y => d.mass y * f y) := by
  induction keys with
  | nil => simp [sumAt]
  | cons y ys ih => simp only [sumAt, expect_add, expect_scale, ih, mass]

private def leaves : Dist α → List α
  | .pure x => [x]
  | .mix _ l r => leaves l ++ leaves r

private theorem expect_congr_leaves (d : Dist α) (f g : α → Rat)
    (h : ∀ x ∈ leaves d, f x = g x) : d.expect f = d.expect g := by
  induction d with
  | pure x => exact h x (by simp [leaves])
  | mix w l r hl hr =>
    have left := hl (fun x hx => h x (List.mem_append_left _ hx))
    have right := hr (fun x hx => h x (List.mem_append_right _ hx))
    simp [expect, left, right]

private theorem finite_basis [DecidableEq α] (xs : List α) :
    ∃ keys : List α, keys.Nodup ∧ ∀ x ∈ xs, x ∈ keys := by
  induction xs with
  | nil => exact ⟨[], by simp, by simp⟩
  | cons x xs ih =>
    obtain ⟨keys, uniq, covers⟩ := ih
    by_cases hx : x ∈ keys
    · exact ⟨keys, uniq, by grind⟩
    · exact ⟨x :: keys, List.nodup_cons.mpr ⟨hx, uniq⟩, by grind⟩

theorem lr_of_atoms [DecidableEq α] (a b : Dist α) (c : Rat)
    (h : ∀ x, a.mass x ≤ c * b.mass x) : LRBound a b c := by
  intro f hf
  obtain ⟨keys, uniq, covers⟩ := finite_basis (leaves a ++ leaves b)
  have decompose (d : Dist α) (hd : ∀ x ∈ leaves d, x ∈ keys) :
      d.expect f = sumAt keys (fun y => d.mass y * f y) := by
    rw [← expand]
    apply expect_congr_leaves
    intro x hx
    simp [sum_point keys uniq, hd x hx]
  rw [decompose a (fun x hx => covers x (List.mem_append_left _ hx)),
      decompose b (fun x hx => covers x (List.mem_append_right _ hx)), ← sum_scale]
  exact sum_mono keys fun x => Rat.mul_assoc .. ▸ Rat.mul_le_mul_of_nonneg_right (h x) (hf x)

theorem atom_bound [DecidableEq α] {a b : Dist α} {c : Rat} (h : LRBound a b c) (x : α) :
    a.mass x ≤ c * b.mass x := h _ (fun y => by split <;> decide)

theorem postprocess_lr {a b : Dist α} {c : Rat} (h : LRBound a b c) (k : RowStochastic α β) :
    LRBound (a.bind k) (b.bind k) c := by
  intro f hf
  simp only [expect_bind]
  exact h _ (fun x => (k x).expect_nonneg hf)

end Dist
end Gorodok
