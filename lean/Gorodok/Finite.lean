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

theorem postprocess_lr {a b : Dist α} {c : Rat} (h : LRBound a b c) (k : RowStochastic α β) :
    LRBound (a.bind k) (b.bind k) c := by
  intro f hf
  simp only [expect_bind]
  exact h _ (fun x => (k x).expect_nonneg hf)

end Dist
end Gorodok
