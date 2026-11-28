import Gorodok.WeakeningTable

/-! Fails the build when the checked-in table is not what `tableText` computes.
Regenerate with `lake exe weakening-table > ../fixtures/weakening/table.txt`. -/

open Gorodok.Lexicon

#guard (include_str "../../fixtures/weakening/table.txt") == tableText
