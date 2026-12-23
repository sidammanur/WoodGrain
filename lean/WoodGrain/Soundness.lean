import Mathlib.Analysis.InnerProductSpace.PiL2
import Mathlib.Analysis.Convex.Combination
import WoodGrain.Checker

/-!
# What a `true` answer from the checker means

Distances are ordinary distances between real points of the plane, not only between corners.
The main results are `one_witness` and `soundness`. They cover different wires only: nothing
here, and nothing in the checker, says how close a wire may come to itself.
-/

namespace WoodGrain

noncomputable section

/-- The real plane. -/
abbrev Plane := EuclideanSpace ℝ (Fin 2)

/-- A whole-number point as a point of the real plane. -/
def Pt.real (p : Pt) : Plane := !₂[(p.x : ℝ), (p.y : ℝ)]

/-- Every real point on the centre line of a wire. -/
def Wire.line (w : Wire) : Set Plane :=
  {p | ∃ s ∈ segments w, p ∈ segment ℝ s.1.real s.2.real}

/-- The filled convex hull of a list of points. -/
def hull (l : List Pt) : Set Plane := convexHull ℝ (Pt.real '' {p | p ∈ l})

/-- Every real point of an obstacle, inside included. -/
def Obstacle.body (o : Obstacle) : Set Plane :=
  {p | ∃ c ∈ hull o.points, dist p c ≤ o.radius}

/-! ## One witness -/

theorem least_le (f : Pt → Int) : ∀ (l : List Pt), ∀ p ∈ l, least f l ≤ f p
  | [], _, h => by simp at h
  | [q], p, h => by simp at h; simp [least, h]
  | q :: r :: l, p, h => by
    rcases List.mem_cons.mp h with rfl | h
    · exact min_le_left _ _
    · exact (min_le_right _ _).trans (least_le f (r :: l) p h)

theorem le_most (f : Pt → Int) : ∀ (l : List Pt), ∀ p ∈ l, f p ≤ most f l
  | [], _, h => by simp at h
  | [q], p, h => by simp at h; simp [most, h]
  | q :: r :: l, p, h => by
    rcases List.mem_cons.mp h with rfl | h
    · exact le_max_left _ _
    · exact (le_most f (r :: l) p h).trans (le_max_right _ _)

theorem inner_real (n p : Pt) : inner ℝ n.real p.real = (dot n p : ℝ) := by
  simp [Pt.real, dot, PiLp.inner_apply, Fin.sum_univ_two]
  ring

theorem hull_ge (n : Pt) (l : List Pt) (p : Plane) (h : p ∈ hull l) :
    (least (dot n) l : ℝ) ≤ inner ℝ n.real p := by
  have hc : Convex ℝ {p : Plane | (least (dot n) l : ℝ) ≤ inner ℝ n.real p} :=
    convex_halfSpace_ge (innerSL ℝ n.real).toLinearMap.isLinear _
  refine convexHull_min ?_ hc h
  rintro _ ⟨q, hq, rfl⟩
  simp only [Set.mem_ofPred_eq, inner_real]
  exact_mod_cast least_le _ l q hq

theorem hull_le (n : Pt) (l : List Pt) (p : Plane) (h : p ∈ hull l) :
    inner ℝ n.real p ≤ (most (dot n) l : ℝ) := by
  have hc : Convex ℝ {p : Plane | inner ℝ n.real p ≤ (most (dot n) l : ℝ)} :=
    convex_halfSpace_le (innerSL ℝ n.real).toLinearMap.isLinear _
  refine convexHull_min ?_ hc h
  rintro _ ⟨q, hq, rfl⟩
  simp only [Set.mem_ofPred_eq, inner_real]
  exact_mod_cast le_most _ l q hq

/-- One direction that passes the test puts the two hulls at least `t` apart. -/
theorem one_witness (t : Int) (a b : List Pt) (n : Pt) (h : separates t a b n = true)
    (p q : Plane) (hp : p ∈ hull a) (hq : q ∈ hull b) : (t : ℝ) ≤ dist p q := by
  simp only [separates, Bool.and_eq_true, decide_eq_true_eq] at h
  obtain ⟨hpos, hsq⟩ := h
  set g := least (dot n) a - most (dot n) b with hg
  have hgap : (g : ℝ) ≤ inner ℝ n.real (p - q) := by
    rw [inner_sub_right, hg]
    push_cast
    linarith [hull_ge n a p hp, hull_le n b q hq]
  have hcs : inner ℝ n.real (p - q) ≤ ‖n.real‖ * dist p q := by
    rw [dist_eq_norm]
    exact real_inner_le_norm _ _
  have hg0 : (0 : ℝ) < g := by exact_mod_cast hpos
  have hnn : ‖n.real‖ * ‖n.real‖ = (dot n n : ℝ) := by
    rw [← inner_real, real_inner_self_eq_norm_mul_norm]
  have hsq' : (t : ℝ) * t * (‖n.real‖ * ‖n.real‖) ≤ g * g := by
    rw [hnn]
    exact_mod_cast hsq
  have hn0 : 0 < ‖n.real‖ := by
    rcases (norm_nonneg n.real).lt_or_eq with h | h
    · exact h
    · rw [← h] at hcs
      linarith
  by_contra hlt
  push Not at hlt
  have hd : (0 : ℝ) ≤ dist p q := dist_nonneg
  have h1 : (g : ℝ) < ‖n.real‖ * t :=
    lt_of_le_of_lt (hgap.trans hcs) (mul_lt_mul_of_pos_left hlt hn0)
  nlinarith [mul_self_lt_mul_self hg0.le h1]

theorem apart_sound {find : Finder} {t : Int} {a b : List Pt} (h : apart find t a b = true)
    {p q : Plane} (hp : p ∈ hull a) (hq : q ∈ hull b) : (t : ℝ) ≤ dist p q := by
  obtain ⟨n, -, hn⟩ := List.any_eq_true.mp h
  exact one_witness t a b n hn p q hp hq

/-! ## From segments to whole wires -/

theorem segment_subset_hull {s : Pt × Pt} {l : List Pt} (h1 : s.1 ∈ l) (h2 : s.2 ∈ l) :
    segment ℝ s.1.real s.2.real ⊆ hull l :=
  (convex_convexHull ℝ _).segment_subset
    (subset_convexHull ℝ _ ⟨s.1, h1, rfl⟩) (subset_convexHull ℝ _ ⟨s.2, h2, rfl⟩)

theorem ends_mem : ∀ {w : Wire} {s : Pt × Pt}, s ∈ segments w → s.1 ∈ w ∧ s.2 ∈ w
  | [], _, h => by simp [segments] at h
  | [_], _, h => by simp [segments] at h
  | p :: q :: l, s, h => by
    rcases List.mem_cons.mp h with rfl | h
    · simp
    · have := ends_mem h
      exact ⟨List.mem_cons_of_mem _ this.1, List.mem_cons_of_mem _ this.2⟩

/-- Cutting after `n + 1` segments loses none. -/
theorem split_segments : ∀ (n : Nat) (p : Pt) (l : List Pt) (s : Pt × Pt),
    s ∈ segments (p :: l) → s ∈ segments (p :: l.take (n + 1)) ∨ s ∈ segments (l.drop n)
  | _, _, [], _, h => by simp [segments] at h
  | 0, _, q :: l, s, h => by
    rcases List.mem_cons.mp h with rfl | h
    · left; simp [segments]
    · right; simpa using h
  | n + 1, p, q :: l, s, h => by
    rcases List.mem_cons.mp h with rfl | h
    · left; simp [segments]
    · rcases split_segments n q l s h with h | h
      · left
        simp only [List.take_succ_cons, segments, List.mem_cons]
        right
        simpa using h
      · right; simpa using h

theorem mem_runs (n : Nat) (w : Wire) (s : Pt × Pt) (h : s ∈ segments w) :
    ∃ r ∈ runs n w, s ∈ segments r := by
  fun_induction runs n w with
  | case1 => simp [segments] at h
  | case2 p l hl => exact ⟨p :: l, by simp, h⟩
  | case3 p l hl ih =>
    rcases split_segments n p l s h with h | h
    · exact ⟨_, List.mem_cons_self, h⟩
    · obtain ⟨r, hr, hs⟩ := ih h
      exact ⟨r, List.mem_cons_of_mem _ hr, hs⟩

theorem runsApart_sound {find : Finder} {t : Int} {a b : Wire}
    (h : runsApart find t a b = true) {s u : Pt × Pt} (hs : s ∈ segments a)
    (hu : u ∈ segments b) {p q : Plane} (hp : p ∈ segment ℝ s.1.real s.2.real)
    (hq : q ∈ segment ℝ u.1.real u.2.real) : (t : ℝ) ≤ dist p q := by
  rcases Bool.or_eq_true_iff.mp h with h | h
  · exact apart_sound h (segment_subset_hull (ends_mem hs).1 (ends_mem hs).2 hp)
      (segment_subset_hull (ends_mem hu).1 (ends_mem hu).2 hq)
  · have := List.all_eq_true.mp (List.all_eq_true.mp h s hs) u hu
    exact apart_sound this (segment_subset_hull (by simp) (by simp) hp)
      (segment_subset_hull (by simp) (by simp) hq)

theorem wiresApart_sound {find : Finder} {t : Int} {a b : Wire}
    (h : wiresApart find t a b = true) {p q : Plane} (hp : p ∈ a.line) (hq : q ∈ b.line) :
    (t : ℝ) ≤ dist p q := by
  obtain ⟨s, hs, hp⟩ := hp
  obtain ⟨u, hu, hq⟩ := hq
  obtain ⟨x, hx, hs⟩ := mem_runs 15 a s hs
  obtain ⟨y, hy, hu⟩ := mem_runs 15 b u hu
  exact runsApart_sound (List.all_eq_true.mp (List.all_eq_true.mp h x hx) y hy) hs hu hp hq

theorem allApart_sound {find : Finder} {t : Int} : ∀ {l : List Wire},
    allApart find t l = true → l.Pairwise fun a b => ∀ p ∈ a.line, ∀ q ∈ b.line, (t : ℝ) ≤ dist p q
  | [], _ => List.Pairwise.nil
  | w :: l, h => by
    rw [allApart, Bool.and_eq_true] at h
    refine List.Pairwise.cons (fun b hb p hp q hq => ?_) (allApart_sound h.2)
    exact wiresApart_sound (List.all_eq_true.mp h.1 b hb) hp hq

theorem clears_sound {find : Finder} {d : Int} {o : Obstacle} {w : Wire}
    (h : clears find d o w = true) {p q : Plane} (hp : p ∈ w.line) (hq : q ∈ o.body) :
    (d : ℝ) ≤ dist p q := by
  obtain ⟨s, hs, hp⟩ := hp
  obtain ⟨c, hc, hqc⟩ := hq
  have h1 := apart_sound (List.all_eq_true.mp h s hs)
    (segment_subset_hull (by simp) (by simp) hp) hc
  push_cast at h1
  linarith [dist_triangle p q c]

/-! ## Pins and the edge of the chip -/

theorem pinsMatch_sound (width : Int) : ∀ (ws : List Wire) (ls rs : List Int),
    pinsMatch width ws ls rs = true →
      ws.length = ls.length ∧ ws.length = rs.length ∧
      ∀ (i : Nat) (w : Wire) (l r : Int), ws[i]? = some w → ls[i]? = some l → rs[i]? = some r →
        2 ≤ w.length ∧ w.head? = some ⟨0, l⟩ ∧ w.getLast? = some ⟨width, r⟩
  | [], [], [], _ => by simp
  | w :: ws, l :: ls, r :: rs, h => by
    simp only [pinsMatch, Bool.and_eq_true, decide_eq_true_eq] at h
    obtain ⟨⟨⟨h1, h2⟩, h3⟩, h4⟩ := h
    obtain ⟨a, b, c⟩ := pinsMatch_sound width ws ls rs h4
    refine ⟨by simp [a], by simp [b], ?_⟩
    rintro (_ | i) w' l' r' hw hl hr
    · simp only [List.getElem?_cons_zero, Option.some.injEq] at hw hl hr
      subst hw hl hr
      exact ⟨h1, h2, h3⟩
    · exact c i w' l' r' (by simpa using hw) (by simpa using hl) (by simpa using hr)
  | [], [], _ :: _, h => by simp [pinsMatch] at h
  | [], _ :: _, _, h => by simp [pinsMatch] at h
  | _ :: _, [], _, h => by simp [pinsMatch] at h
  | _ :: _, _ :: _, [], h => by simp [pinsMatch] at h

/-- The part of the plane that centre lines must stay in. -/
def Problem.allowed (q : Problem) : Set Plane :=
  {p | 0 ≤ p 0 ∧ p 0 ≤ q.width ∧ q.e ≤ p 1 ∧ p 1 ≤ q.height - q.e}

theorem allowed_convex (q : Problem) : Convex ℝ q.allowed := by
  rintro p ⟨p1, p2, p3, p4⟩ r ⟨r1, r2, r3, r4⟩ a b ha hb hab
  have hb' : b = 1 - a := by linarith
  subst hb'
  refine ⟨?_, ?_, ?_, ?_⟩ <;>
    simp only [PiLp.add_apply, PiLp.smul_apply, smul_eq_mul] <;> nlinarith

theorem insideChip_sound {q : Problem} {p : Pt} (h : insideChip q p = true) :
    p.real ∈ q.allowed := by
  simp only [insideChip, Bool.and_eq_true, decide_eq_true_eq] at h
  obtain ⟨⟨⟨h1, h2⟩, h3⟩, h4⟩ := h
  simp only [Problem.allowed, Pt.real, Set.mem_ofPred_eq]
  refine ⟨?_, ?_, ?_, ?_⟩ <;> simp <;> exact_mod_cast ‹_›

/-! ## The whole layout -/

/-- What a problem must satisfy for the rules below to mean anything. -/
structure Sensible (q : Problem) : Prop where
  size : 0 < q.width ∧ 0 < q.height
  wire : 0 < q.wireWidth ∧ q.wireWidth ≤ q.pitch
  clearances : 0 ≤ q.obstacleClearance ∧ 0 ≤ q.edgeClearance
  pin : 0 < q.left.length
  obstacles : ∀ o ∈ q.obstacles, 0 ≤ o.radius ∧ o.points ≠ []

/-- What a correct layout is. Distances are between centre lines; see `copper` below for the
metal itself. How close a wire comes to itself is not covered. -/
structure Correct (q : Problem) (wires : List Wire) : Prop where
  sensible : Sensible q
  /-- There is one wire for each left pin and each right pin. -/
  count : wires.length = q.left.length ∧ wires.length = q.right.length
  /-- Wire `i` is a line of at least two corners from left pin `i` to right pin `i`. -/
  pins : ∀ (i : Nat) (w : Wire) (l r : Int),
    wires[i]? = some w → q.left[i]? = some l → q.right[i]? = some r →
      2 ≤ w.length ∧ w.head? = some ⟨0, l⟩ ∧ w.getLast? = some ⟨q.width, r⟩
  /-- Every point of a wire is on the chip and far enough from the top and bottom edges. -/
  chip : ∀ w ∈ wires, w.line ⊆ q.allowed
  /-- Every point of one wire is at least one pitch from every point of any other. -/
  spacing : ∀ (i j : Nat) (a b : Wire), i ≠ j → wires[i]? = some a → wires[j]? = some b →
    ∀ p ∈ a.line, ∀ r ∈ b.line, (q.pitch : ℝ) ≤ dist p r
  /-- Every point of a wire is at least `d` from every point of every obstacle. -/
  clearance : ∀ w ∈ wires, ∀ o ∈ q.obstacles,
    ∀ p ∈ w.line, ∀ r ∈ o.body, (q.d : ℝ) ≤ dist p r

theorem sensible_sound {q : Problem} (h : sensible q = true) : Sensible q := by
  simp only [sensible, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true] at h
  obtain ⟨⟨⟨⟨⟨⟨⟨h1, h2⟩, h3⟩, h4⟩, h5⟩, h6⟩, h7⟩, h8⟩ := h
  exact ⟨⟨h1, h2⟩, ⟨h3, h4⟩, ⟨h5, h6⟩, h7, fun o ho =>
    ⟨(h8 o ho).1, List.ne_nil_of_length_pos (h8 o ho).2⟩⟩

/-- **Soundness.** If the checker says `true`, the layout is correct. This holds for every
`find`, so nothing is assumed about where the directions came from. -/
theorem soundness (find : Finder) (q : Problem) (wires : List Wire)
    (h : check find q wires = true) : Correct q wires := by
  simp only [check, Bool.and_eq_true, List.all_eq_true] at h
  obtain ⟨⟨⟨⟨⟨hsane, hpins⟩, hchip⟩, -⟩, hclear⟩, hapart⟩ := h
  obtain ⟨h1, h2, h3⟩ := pinsMatch_sound _ _ _ _ hpins
  refine ⟨sensible_sound hsane, ⟨h1, h2⟩, h3, ?_, ?_, ?_⟩
  · rintro w hw p ⟨s, hs, hp⟩
    have := ends_mem hs
    exact (allowed_convex q).segment_subset (insideChip_sound (hchip w hw _ this.1))
      (insideChip_sound (hchip w hw _ this.2)) hp
  · intro i j a b hij ha hb p hp r hr
    have hpair := List.pairwise_iff_getElem.mp (allApart_sound hapart)
    obtain ⟨hi, rfl⟩ := List.getElem?_eq_some_iff.mp ha
    obtain ⟨hj, rfl⟩ := List.getElem?_eq_some_iff.mp hb
    rcases Nat.lt_or_gt_of_ne hij with hlt | hlt
    · exact hpair i j hi hj hlt p hp r hr
    · rw [dist_comm]
      exact hpair j i hj hi hlt r hr p hp
  · intro w hw o ho p hp r hr
    exact clears_sound (hclear w hw o ho) hp hr

/-- `d` leaves the full clearance beyond the side of a wire. -/
theorem d_covers (q : Problem) : (q.obstacleClearance : ℝ) + q.wireWidth / 2 ≤ q.d := by
  have h : 2 * q.obstacleClearance + q.wireWidth ≤ 2 * q.d := by unfold Problem.d; omega
  have h' : 2 * (q.obstacleClearance : ℝ) + q.wireWidth ≤ 2 * q.d := by exact_mod_cast h
  linarith

/-- `e` leaves the full clearance beyond the side of a wire. -/
theorem e_covers (q : Problem) : (q.edgeClearance : ℝ) + q.wireWidth / 2 ≤ q.e := by
  have h : 2 * q.edgeClearance + q.wireWidth ≤ 2 * q.e := by unfold Problem.e; omega
  have h' : 2 * (q.edgeClearance : ℝ) + q.wireWidth ≤ 2 * q.e := by exact_mod_cast h
  linarith

/-! ## The metal -/

/-- Every real point of a wire's metal, with round ends. -/
def Wire.copper (w : Wire) (width : Int) : Set Plane :=
  {p | ∃ c ∈ w.line, dist p c ≤ (width : ℝ) / 2}

/-- The metal of two different wires is at least the pitch minus one wire width apart. -/
theorem copper_spacing {q : Problem} {wires : List Wire} (h : Correct q wires) (i j : Nat)
    (a b : Wire) (hij : i ≠ j) (ha : wires[i]? = some a) (hb : wires[j]? = some b) :
    ∀ p ∈ a.copper q.wireWidth, ∀ r ∈ b.copper q.wireWidth,
      (q.pitch : ℝ) - q.wireWidth ≤ dist p r := by
  rintro p ⟨c, hc, hpc⟩ r ⟨e, he, hre⟩
  have h1 := h.spacing i j a b hij ha hb c hc e he
  have h2 := dist_triangle4 c p r e
  rw [dist_comm c p] at h2
  linarith

/-- The metal of every wire keeps the full clearance from every obstacle. -/
theorem copper_clearance {q : Problem} {wires : List Wire} (h : Correct q wires) :
    ∀ w ∈ wires, ∀ o ∈ q.obstacles, ∀ p ∈ w.copper q.wireWidth, ∀ r ∈ o.body,
      (q.obstacleClearance : ℝ) ≤ dist p r := by
  rintro w hw o ho p ⟨c, hc, hpc⟩ r hr
  have h1 := h.clearance w hw o ho c hc r hr
  have h2 := dist_triangle c p r
  rw [dist_comm c p] at h2
  linarith [d_covers q]

/-- The metal of every wire keeps the full clearance from the top and bottom edges. -/
theorem copper_edges {q : Problem} {wires : List Wire} (h : Correct q wires) :
    ∀ w ∈ wires, ∀ p ∈ w.copper q.wireWidth,
      (q.edgeClearance : ℝ) ≤ p 1 ∧ p 1 ≤ q.height - q.edgeClearance := by
  rintro w hw p ⟨c, hc, hpc⟩
  obtain ⟨-, -, h3, h4⟩ := h.chip w hw hc
  have h5 : |p 1 - c 1| ≤ dist p c := by
    rw [dist_eq_norm]
    simpa using PiLp.norm_apply_le (p - c) 1
  have h6 := abs_le.mp (h5.trans hpc)
  constructor <;> linarith [e_covers q, h6.1, h6.2]

end

end WoodGrain
