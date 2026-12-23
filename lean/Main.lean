import WoodGrain.Checker

/-!
Reads one layout per line as whole numbers and prints `1` or `0` for each. The order is:
width, height, pitch, wire width, obstacle clearance, edge clearance; then the left pins, the
right pins, the obstacles and the wires. Every list starts with its length. An obstacle is a
radius and a list of points. Reading the numbers is not covered by the proof.
A `1` does not say that a wire keeps its distance from itself; that is not checked.
-/

open WoodGrain

abbrev Reader := StateT (List Int) Option

def next : Reader Int := fun l => match l with
  | [] => none
  | v :: l => some (v, l)

def many {α : Type} (item : Reader α) : Reader (List α) := do
  let n ← next
  guard (0 ≤ n)
  (List.replicate n.toNat ()).mapM fun _ => item

def point : Reader Pt := do return ⟨← next, ← next⟩

def obstacle : Reader Obstacle := do
  let radius ← next
  return ⟨← many point, radius⟩

def case : Reader (Problem × List Wire) := do
  let width ← next
  let height ← next
  let pitch ← next
  let wireWidth ← next
  let obstacleClearance ← next
  let edgeClearance ← next
  let left ← many next
  let right ← many next
  let obstacles ← many obstacle
  let wires ← many (many point)
  return ({ width, height, pitch, wireWidth, obstacleClearance, edgeClearance, left, right,
            obstacles }, wires)

def answer (line : String) : Option Bool := do
  let numbers ← ((line.split (· == ' ')).toList.map (·.toString)).mapM String.toInt?
  let ((q, wires), rest) ← case numbers
  if rest.isEmpty then some (check directions q wires) else none

partial def loop (input output : IO.FS.Stream) : IO UInt32 := do
  let line ← input.getLine
  if line.isEmpty then return 0
  match answer line.trimAscii.toString with
  | some ok => output.putStrLn (if ok then "1" else "0"); loop input output
  | none => IO.eprintln "a line is not a layout"; return 2

def main : IO UInt32 := do loop (← IO.getStdin) (← IO.getStdout)
