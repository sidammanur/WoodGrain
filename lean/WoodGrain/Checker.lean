/-!
# The layout checker

Whole numbers only, no Mathlib. `WoodGrain/Soundness.lean` proves what a `true` answer means.

Two sets of points are shown to be at least `t` apart by a direction `n`: every point of the
first lies further along `n` than every point of the second, by enough. The proof holds
whatever directions are tried, so the code that proposes them does not have to be trusted.

A wire's distance from itself is not checked, only that it does not cross itself or bend
sharply.
-/

namespace WoodGrain

/-- A point, or a direction, in nanometres. `y` grows downwards. -/
structure Pt where
  x : Int
  y : Int
  deriving DecidableEq, Repr, Inhabited

/-- The convex hull of `points`, grown by `radius`. A disc is one point with a radius. A
polygon that is not convex is given as several obstacles. -/
structure Obstacle where
  points : List Pt
  radius : Int
  deriving Repr

structure Problem where
  width : Int
  height : Int
  /-- Smallest distance between the centre lines of two wires. -/
  pitch : Int
  wireWidth : Int
  /-- Smallest distance from the side of a wire to an obstacle. -/
  obstacleClearance : Int
  /-- Smallest distance from the side of a wire to the top or bottom edge. -/
  edgeClearance : Int
  left : List Int
  right : List Int
  obstacles : List Obstacle
  deriving Repr

/-- Smallest distance from the centre line of a wire to an obstacle. -/
def Problem.d (q : Problem) : Int := q.obstacleClearance + (q.wireWidth + 1) / 2

/-- Smallest distance from the centre line of a wire to the top or bottom edge. -/
def Problem.e (q : Problem) : Int := q.edgeClearance + (q.wireWidth + 1) / 2

/-- The corners of one wire, in order. -/
abbrev Wire := List Pt

def dot (n p : Pt) : Int := n.x * p.x + n.y * p.y

/-- Smallest value of `f` on a list. -/
def least (f : Pt → Int) : List Pt → Int
  | [] => 0
  | [p] => f p
  | p :: q :: l => min (f p) (least f (q :: l))

/-- Largest value of `f` on a list. -/
def most (f : Pt → Int) : List Pt → Int
  | [] => 0
  | [p] => f p
  | p :: q :: l => max (f p) (most f (q :: l))

/-- Does direction `n` show that the hulls of `a` and `b` are at least `t` apart? -/
def separates (t : Int) (a b : List Pt) (n : Pt) : Bool :=
  let gap := least (dot n) a - most (dot n) b
  decide (0 < gap) && decide (t * t * dot n n ≤ gap * gap)

/-- Proposes directions for two lists of points. -/
abbrev Finder := List Pt → List Pt → List Pt

def apart (find : Finder) (t : Int) (a b : List Pt) : Bool :=
  (find a b).any (separates t a b)

/-- The segments of a wire, each as its two ends. -/
def segments : Wire → List (Pt × Pt)
  | p :: q :: l => (p, q) :: segments (q :: l)
  | _ => []

/-- Cuts a wire into runs of at most `n + 1` segments. Neighbouring runs share a corner. -/
def runs (n : Nat) (w : Wire) : List Wire :=
  match w with
  | [] => []
  | p :: l =>
    if h : l.length ≤ n + 1 then [p :: l]
    else (p :: l.take (n + 1)) :: runs n (l.drop n)
  termination_by w.length
  decreasing_by simp only [List.length_drop, List.length_cons]; omega

/-- Directions along the axes. They settle most distant pairs. -/
def axes : Finder := fun _ _ => [⟨1, 0⟩, ⟨-1, 0⟩, ⟨0, 1⟩, ⟨0, -1⟩]

def runsApart (find : Finder) (t : Int) (a b : Wire) : Bool :=
  apart axes t a b ||
    (segments a).all fun s => (segments b).all fun u => apart find t [s.1, s.2] [u.1, u.2]

def wiresApart (find : Finder) (t : Int) (a b : Wire) : Bool :=
  let rb := runs 15 b
  (runs 15 a).all fun x => rb.all fun y => runsApart find t x y

/-- Every wire is at least `t` from every later one. -/
def allApart (find : Finder) (t : Int) : List Wire → Bool
  | [] => true
  | w :: l => l.all (wiresApart find t w) && allApart find t l

def clears (find : Finder) (d : Int) (o : Obstacle) (w : Wire) : Bool :=
  (segments w).all fun s => apart find (o.radius + d) [s.1, s.2] o.points

def insideChip (q : Problem) (p : Pt) : Bool :=
  decide (0 ≤ p.x) && decide (p.x ≤ q.width) &&
    decide (q.e ≤ p.y) && decide (p.y ≤ q.height - q.e)

/-- Each wire has at least two corners, starts at its left pin and ends at its right pin. -/
def pinsMatch (width : Int) : List Wire → List Int → List Int → Bool
  | [], [], [] => true
  | w :: ws, l :: ls, r :: rs =>
    decide (2 ≤ w.length) && decide (w.head? = some ⟨0, l⟩) &&
      decide (w.getLast? = some ⟨width, r⟩) && pinsMatch width ws ls rs
  | _, _, _ => false

/-! ## House rules

These match the Rust checker. The soundness theorem says nothing about them. -/

def cross (o a b : Pt) : Int := (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)

def bendsOk : Wire → Bool
  | a :: b :: c :: l =>
    decide ((a.x - b.x) * (c.x - b.x) + (a.y - b.y) * (c.y - b.y) < 0) && bendsOk (b :: c :: l)
  | _ => true

def onSegment (a b p : Pt) : Bool :=
  cross a b p == 0 && decide (min a.x b.x ≤ p.x) && decide (p.x ≤ max a.x b.x) &&
    decide (min a.y b.y ≤ p.y) && decide (p.y ≤ max a.y b.y)

def meet (s u : Pt × Pt) : Bool :=
  let (a, b) := s
  let (c, d) := u
  (decide ((cross a b c).sign * (cross a b d).sign < 0) &&
      decide ((cross c d a).sign * (cross c d b).sign < 0)) ||
    onSegment a b c || onSegment a b d || onSegment c d a || onSegment c d b

def noSelfCrossing : List (Pt × Pt) → Bool
  | s :: u :: l => l.all (fun v => !meet s v) && noSelfCrossing (u :: l)
  | _ => true

def houseRules (w : Wire) : Bool :=
  (segments w).all (fun s => s.1 != s.2) && bendsOk w && noSelfCrossing (segments w)

/-- The problem itself makes sense: wires fit in their pitch, no clearance is negative, there
is a pin, and no obstacle is empty. -/
def sensible (q : Problem) : Bool :=
  decide (0 < q.width) && decide (0 < q.height) && decide (0 < q.wireWidth) &&
    decide (q.wireWidth ≤ q.pitch) && decide (0 ≤ q.obstacleClearance) &&
    decide (0 ≤ q.edgeClearance) && decide (0 < q.left.length) &&
    q.obstacles.all fun o => decide (0 ≤ o.radius) && decide (0 < o.points.length)

/-- The whole check, for any way of proposing directions. -/
def check (find : Finder) (q : Problem) (wires : List Wire) : Bool :=
  sensible q && pinsMatch q.width wires q.left q.right &&
    wires.all (fun w => w.all (insideChip q)) &&
    wires.all houseRules &&
    wires.all (fun w => q.obstacles.all fun o => clears find q.d o w) &&
    allApart find q.pitch wires

/-! ## Proposing directions -/

/-- Both directions square to each side of a closed outline. -/
def normals (l : List Pt) : List Pt :=
  match l with
  | [] => []
  | p :: rest => (List.zip l (rest ++ [p])).flatMap fun (a, b) =>
      [⟨a.y - b.y, b.x - a.x⟩, ⟨b.y - a.y, a.x - b.x⟩]

/-- Two convex shapes are closest at a side of one of them or at two corners, so these
directions include the best one, with no rounding. -/
def directions : Finder := fun a b =>
  axes a b ++ normals a ++ normals b ++ a.flatMap fun p => b.map fun q => ⟨p.x - q.x, p.y - q.y⟩

end WoodGrain
