import Gorodok.Finite

namespace Gorodok

inductive Fact where
  | castle | lock | die (mark : Bool) | coat (dark : Bool)
  deriving DecidableEq, Repr

abbrev Resident := Bool

structure WorldState where
  site : Bool
  station : Resident → Bool
  inspecting : Resident → Bool
  met : Resident → Bool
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
def sensoryCone (r : Resident) (w : WorldState) : Option Stimulus := do
  guard (w.station r == w.site)
  return ⟨if w.castleVisible then .castle else .lock,
          if w.bright && w.inspecting r then some w.officialSealMark else none,
          if w.bright && w.met r then some w.darkCoat else none⟩

abbrev Percept := Option Stimulus

def sensor (s : Stimulus) : Dist Percept :=
  .mix ⟨3/4, 1/4, by decide +kernel, by decide +kernel, by decide +kernel⟩ (.pure (some s)) (.pure none)

def observeKernel (r : Resident) : RowStochastic WorldState Percept := fun w =>
  match sensoryCone r w with
  | none => .pure none
  | some s => sensor s

structure ResidentEndowment where
  acquaintances : List Resident
  deriving DecidableEq

structure LocalBelief where
  acquaintances : List Resident
  observations : List Fact
  deriving DecidableEq

def seenFacts : Percept → List Fact
  | none => []
  | some s => [s.object] ++ s.mark.toList.map Fact.die ++ s.coat.toList.map Fact.coat

def memoryFold (e : ResidentEndowment) (ps : List Percept) : LocalBelief :=
  ps.foldl (fun m p => {m with observations := m.observations ++ seenFacts p}) ⟨e.acquaintances, []⟩

def sampleStream : List Stimulus → Dist (List Percept)
  | [] => .pure []
  | s :: ss => (sensor s).bind fun p => (sampleStream ss).map (p :: ·)

def stimulusHistory (r : Resident) (ws : List WorldState) := ws.filterMap (sensoryCone r)

/-- Computed event by event, including silent omission of stimuli outside the cone. -/
def observeHistory (r : Resident) : List WorldState → Dist (List Percept)
  | [] => .pure []
  | w :: ws => match sensoryCone r w with
    | none => observeHistory r ws
    | some _ => (observeKernel r w).bind fun p => (observeHistory r ws).map (p :: ·)

theorem factor_observation (r : Resident) (ws : List WorldState) :
    observeHistory r ws = sampleStream (stimulusHistory r ws) := by
  induction ws with
  | nil => rfl
  | cons w ws ih =>
    cases h : sensoryCone r w <;> simp [observeHistory, observeKernel, stimulusHistory,
      h, ih, sampleStream]

theorem history_noninterference (r : Resident) (e : ResidentEndowment)
    (a b : Dist (List WorldState))
    (h : Dist.SameLaw (a.map (stimulusHistory r)) (b.map (stimulusHistory r))) :
    Dist.SameLaw (a.bind (observeHistory r)) (b.bind (observeHistory r)) ∧
    Dist.SameLaw ((a.bind (observeHistory r)).map (memoryFold e))
                 ((b.bind (observeHistory r)).map (memoryFold e)) := by
  have hp : Dist.SameLaw (a.bind (observeHistory r)) (b.bind (observeHistory r)) := by
    intro f
    simpa only [Dist.expect_bind, Dist.expect_map, factor_observation] using
      h (fun ss => (sampleStream ss).expect f)
  exact ⟨hp, hp.bind _⟩

def uninspected (mark : Bool) : WorldState :=
  ⟨true, fun _ => true, fun _ => false, fun _ => false, true, true, mark, !mark⟩

def worldInjectedMemory (w : WorldState) (e : ResidentEndowment) (ps : List Percept) :=
  (memoryFold e ps, w.officialSealMark)

theorem worldInjectedSealMark_leaks (r : Resident) (e : ResidentEndowment) :
    let a := uninspected false
    let b := uninspected true
    sensoryCone r a = sensoryCone r b ∧
    observeKernel r a = observeKernel r b ∧
    ¬ Dist.SameLaw ((observeKernel r a).map (fun p => worldInjectedMemory a e [p]))
                   ((observeKernel r b).map (fun p => worldInjectedMemory b e [p])) := by
  refine ⟨rfl, rfl, fun eq => ?_⟩
  have bad := eq (fun m => if m.2 then 1 else 0)
  simp only [Dist.expect_map, worldInjectedMemory, uninspected, Bool.false_eq_true,
    ite_false, ite_true, Dist.expect_const] at bad
  exact (by decide +kernel : (0 : Rat) ≠ 1) bad

end Gorodok
