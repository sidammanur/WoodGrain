import WoodGrain.Checker

/-! Small layouts with known answers. The build fails if one changes. -/

namespace WoodGrain.Examples

/-- Two straight wires, 5 apart, under a disc of radius 2 centred on (10, 3). -/
def q : Problem where
  width := 20
  height := 30
  pitch := 5
  wireWidth := 2
  obstacleClearance := 4
  edgeClearance := 1
  left := [10, 15]
  right := [10, 15]
  obstacles := [⟨[⟨10, 3⟩], 2⟩]

def wires : List Wire := [[⟨0, 10⟩, ⟨20, 10⟩], [⟨0, 15⟩, ⟨20, 15⟩]]

def ok (q : Problem) (w : List Wire) : Bool := check directions q w

#guard ok q wires
-- One nanometre too much, for each rule in turn.
#guard !ok { q with pitch := 6 } wires
#guard !ok { q with obstacleClearance := 5 } wires
#guard ok { q with edgeClearance := 9 } wires
#guard !ok { q with edgeClearance := 10 } wires
-- A point 2 below the second wire.
#guard ok { q with obstacles := [⟨[⟨10, 17⟩], 0⟩], obstacleClearance := 1 } wires
#guard !ok { q with obstacles := [⟨[⟨10, 17⟩], 0⟩], obstacleClearance := 2 } wires
-- A 3-4-5 gap.
#guard separates 5 [⟨0, 0⟩] [⟨3, 4⟩] ⟨-3, -4⟩
#guard !separates 6 [⟨0, 0⟩] [⟨3, 4⟩] ⟨-3, -4⟩
-- The direction points the wrong way, and a zero direction shows nothing.
#guard !separates 5 [⟨0, 0⟩] [⟨3, 4⟩] ⟨3, 4⟩
#guard !separates 0 [⟨0, 0⟩] [⟨3, 4⟩] ⟨0, 0⟩
-- Problems that make no sense: wires wider than their pitch, a negative radius, an obstacle
-- with no points, a negative clearance, and no pins at all.
#guard ok { q with wireWidth := 5, obstacleClearance := 2 } wires
#guard !ok { q with wireWidth := 6, obstacleClearance := 2 } wires
#guard !ok { q with obstacles := [⟨[⟨10, 3⟩], -1⟩] } wires
#guard !ok { q with obstacles := [⟨[], 2⟩] } wires
#guard !ok { q with obstacleClearance := -1 } wires
#guard !ok { q with left := [], right := [] } []
-- A missing wire, a wrong pin, a crossing and a wire that turns straight back.
#guard !ok q (wires.take 1)
#guard !ok { q with left := [10, 16] } wires
#guard !ok { q with right := [15, 10] } [[⟨0, 10⟩, ⟨20, 15⟩], [⟨0, 15⟩, ⟨20, 10⟩]]
#guard !ok q [[⟨0, 10⟩, ⟨12, 10⟩, ⟨9, 10⟩, ⟨20, 10⟩], [⟨0, 15⟩, ⟨20, 15⟩]]

end WoodGrain.Examples
