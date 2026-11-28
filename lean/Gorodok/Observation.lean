import Gorodok.Finite

namespace Gorodok

/-- Only the cone can inspect the world. Detection noise may depend on the resident
    and the in-cone stimulus. A single-time query returns 'miss' outside the cone;
    the history projection omits such events altogether. -/
structure SensoryProjection (Resident World Stimulus Percept : Type) where
  cone : Resident → World → Option Stimulus
  sensor : Resident → RowStochastic Stimulus Percept
  miss : Percept

structure ResidentEndowment (Resident : Type) where
  acquaintances : List Resident
  deriving DecidableEq

structure LocalBelief (Resident PropSym : Type) where
  acquaintances : List Resident
  observations : List PropSym
  deriving DecidableEq

def memoryFold (facts : Percept → List PropSym) (e : ResidentEndowment Resident)
    (ps : List Percept) : LocalBelief Resident PropSym :=
  ps.foldl (fun m p => {m with observations := m.observations ++ facts p}) ⟨e.acquaintances, []⟩

variable (s : SensoryProjection Resident World Stimulus Percept)

def observeKernel (r : Resident) : RowStochastic World Percept := fun w =>
  match s.cone r w with
  | none => .pure s.miss
  | some x => s.sensor r x

def sampleStream (r : Resident) : List Stimulus → Dist (List Percept)
  | [] => .pure []
  | x :: xs => (s.sensor r x).bind fun p => (sampleStream r xs).map (p :: ·)

def stimulusHistory (r : Resident) (ws : List World) := ws.filterMap (s.cone r)

def observeHistory (r : Resident) : List World → Dist (List Percept)
  | [] => .pure []
  | w :: ws => match s.cone r w with
    | none => observeHistory r ws
    | some _ => (observeKernel s r w).bind fun p => (observeHistory r ws).map (p :: ·)

theorem factor_observation (r : Resident) (ws : List World) :
    observeHistory s r ws = sampleStream s r (stimulusHistory s r ws) := by
  induction ws with
  | nil => rfl
  | cons w ws ih =>
    cases h : s.cone r w <;> simp [observeHistory, observeKernel, stimulusHistory,
      h, ih, sampleStream]

theorem history_noninterference (facts : Percept → List PropSym) (r : Resident)
    (e : ResidentEndowment Resident) (a b : Dist (List World))
    (h : Dist.SameLaw (a.map (stimulusHistory s r)) (b.map (stimulusHistory s r))) :
    Dist.SameLaw (a.bind (observeHistory s r)) (b.bind (observeHistory s r)) ∧
    Dist.SameLaw ((a.bind (observeHistory s r)).map (memoryFold facts e))
                 ((b.bind (observeHistory s r)).map (memoryFold facts e)) := by
  have hp : Dist.SameLaw (a.bind (observeHistory s r)) (b.bind (observeHistory s r)) := by
    intro f
    simpa only [Dist.expect_bind, Dist.expect_map, factor_observation] using
      h (fun ss => (sampleStream s r ss).expect f)
  exact ⟨hp, hp.bind _⟩

end Gorodok
