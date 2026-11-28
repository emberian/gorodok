import Gorodok.Lexicon

/-! The whole weakening relation over two predicates and two names, as text.
The Rust test `weakening_table` compares `weakening::entails` with it pair by pair. -/

namespace Gorodok
namespace Lexicon

private def names : List (Option Bool) := [none, some false, some true]

def tableFrames : List (Frame Bool Bool) :=
  [true, false].flatMap fun pol => names.flatMap fun s => [false, true].flatMap fun pr =>
  [Aspect.imperfective, .perfective].flatMap fun a => names.flatMap fun o =>
  names.flatMap fun i => names.map fun l => ⟨s, pr, a, o, i, l, pol⟩

private def slotCode : Option Bool → String
  | none => "_" | some false => "a" | some true => "b"

/-- polarity, subject, predicate, aspect, object, instrument, place -/
def code (f : Frame Bool Bool) : String :=
  (if f.polarity then "+" else "-") ++ slotCode f.subject ++ (if f.predicate then "Q" else "P") ++
  (match f.aspect with | .imperfective => "i" | .perfective => "p") ++
  slotCode f.object ++ slotCode f.instrument ++ slotCode f.place

/-- One line per claim: the claim, then every distinct consequence over the lexicon {a, b}. -/
def tableText : String :=
  String.join (tableFrames.map fun p =>
    String.intercalate " " (code p :: ((consequences [false, true] p).eraseDups.map code)) ++ "\n")

end Lexicon
end Gorodok
