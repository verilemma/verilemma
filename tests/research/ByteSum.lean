import Init

namespace Verilemma

def widened (x y : Fin 256) : Fin 65536 :=
  ⟨(x.val + y.val) % 65536, Nat.mod_lt _ (by decide)⟩

theorem exactSum (x y : Fin 256) : (widened x y).val = x.val + y.val := by
  unfold widened
  exact Nat.mod_eq_of_lt (by omega)

end Verilemma

#print axioms Verilemma.exactSum
