/- Op. 125 · Henry Litolff 2773 · OpenScore CC0.
   Run from crate root: lean proofs/Ninth.lean
   Computable statements use Lean's native_decide trust boundary.
   The final structural theorems require no native computation. -/
namespace Ninth
def src1 := include_str "source1.hex"
def src2 := include_str "source2.hex"
def src3 := include_str "source3.hex"
def src4 := include_str "source4.hex"
def rust1 := include_str "rust1.hex"
def rust2 := include_str "rust2.hex"
def rust3 := include_str "rust3.hex"
def rust4 := include_str "rust4.hex"

-- Two encodings: the MusicXML projection and the data emitted by the compiled Rust score.
theorem transcription :
    rust1 = src1 ∧ rust2 = src2 ∧ rust3 = src3 ∧ rust4 = src4 := by native_decide

abbrev Bytes := ByteArray
def digit (s : Bytes) (i : Nat) : Nat :=
  let v := s[i]?.getD 255 |>.toNat
  if 48 ≤ v && v ≤ 57 then v-48 else if 97 ≤ v && v ≤ 102 then v-87 else 256

def byte (s : Bytes) (i : Nat) := 16 * digit s (2*i) + digit s (2*i+1)
def word (s : Bytes) (i : Nat) := 256 * byte s i + byte s (i+1)

-- Each exception gives the ACTUAL length, in 24ths of a quarter.
def expected (m b normal : Nat) : Nat :=
 match m,b with
 | 2,436 | 2,437 | 2,506 => 48
 | 4,1 => 24
 | 4,596 => 48
 | 4,657 => 72
 | _,_ => normal

-- Scan every part independently. Chord members, grace notes and extra voices
-- cannot lengthen a primary line. Additional voices may contain written gaps.
def check (raw : String) (m bars parts records : Nat) : Bool := Id.run do
 let s := raw.toUTF8
 if s.size != 2 * (7*bars + 6*records) then return false
 let mut i := 0
 for b in [1:bars+1] do
  let num := byte s i
  let den := byte s (i+1)
  let len := byte s (i+2)
  let bpm := word s (i+3)
  let count := word s (i+5)
  if num == 0 || den == 0 || 96*num % den != 0 || bpm == 0 || len == 0 then return false
  if len != expected m b (96*num/den) || len > 96*num/den then return false
  i := i+7
  if 2*(i+6*count) > s.size then return false
  let mut clock := Array.replicate parts 0
  for _ in [:count] do
   let p := byte s i
   let t := byte s (i+1)
   let d := byte s (i+2)
   let k := byte s (i+3)
   let flags := byte s (i+4)
   let dyn := byte s (i+5)
   if p >= parts || t+d > len || k > 127 || dyn > 127 || flags > 255 then return false
   if flags % 8 == 0 then
    if clock[p]? != some t then return false
    clock := clock.set! p (t+d)
   i := i+6
  if !clock.all (· == len) then return false
 return 2*i == s.size

theorem allegro : check rust1 1 547 20 36114 = true := by native_decide
theorem scherzo : check rust2 2 575 23 25807 = true := by native_decide
theorem adagio : check rust3 3 157 20 13696 = true := by native_decide
theorem finale : check rust4 4 943 36 78449 = true := by native_decide

def spanBars (a b : Nat) := (List.range (b+1-a)).map (· + a)
def visit (s : String) :=
 let bytes := s.toUTF8
 (List.range (bytes.size/4)).map fun i => word bytes (i*2)

def reprise : List Nat :=
 spanBars 1 8 ++ spanBars 9 150 ++ spanBars 9 150 ++ spanBars 151 158 ++
 spanBars 159 399 ++ spanBars 159 387 ++ spanBars 400 427 ++
 spanBars 428 435 ++ spanBars 428 433 ++ spanBars 436 436 ++
 spanBars 437 506 ++ spanBars 437 505 ++ spanBars 507 546 ++
 spanBars 1 387 ++ spanBars 400 407 ++ spanBars 547 575

theorem itinerary :
    visit (include_str "route1.hex") = spanBars 1 547 ∧
    visit (include_str "route2.hex") = reprise ∧
    visit (include_str "route3.hex") = spanBars 1 157 ∧
    visit (include_str "route4.hex") = spanBars 1 943 := by native_decide

theorem noBarLeftBehind :
    reprise.length = 1416 ∧ (spanBars 1 575).all (fun n => reprise.contains n) = true ∧
    reprise.all (fun n => 1 ≤ n && n ≤ 575) = true := by native_decide

structure Tone where
  onset : Nat
  length : Nat
  key : Nat
  deriving DecidableEq, Repr

-- Order is preserved. Ignore velocity, rests, hidden noteheads and non-primary voices.
def line (part first count up : Nat) : List (List Tone) := Id.run do
 let s := rust4.toUTF8
 let mut i := 0
 let mut out := #[]
 for b in [1:first+count] do
  let size := word s (i+5)
  i := i+7
  if b < first then
   i := i+6*size
   continue
  let mut events := #[]
  for _ in [:size] do
   if byte s i == part then
    let key := byte s (i+3)
    let flags := byte s (i+4)
    if key != 0 && flags % 4 == 0 && flags / 64 % 2 == 0 then
     events := events.push (Tone.mk (byte s (i+1)) (byte s (i+2)) (key+up))
   i := i+6
  out := out.push events.toList
 return out.toList

def changed (xs ys : List (List Tone)) : List Nat :=
 ((xs.zip ys).zipIdx 1).filterMap fun ((x,y),i) => if x == y then none else some i

theorem bassOctaves : line 35 93 24 12 = line 34 93 24 0 := by native_decide
theorem firstViolins : line 34 93 23 24 = line 31 141 23 0 := by native_decide
theorem exceptionsInCellos :
    changed (line 34 93 24 12) (line 34 117 24 0) = [4,24] := by native_decide
theorem rhythmInBar120 :
    (line 34 96 1 12).map (List.map Tone.key) = (line 34 120 1 0).map (List.map Tone.key) ∧
    (line 34 96 1 12).map (List.map Tone.length) = [[36,12,48]] ∧
    (line 34 120 1 0).map (List.map Tone.length) = [[24,24,48]] := by native_decide

def entrance (part : Nat) : Nat :=
 ((line part 1 943 0).findIdx (fun notes => !notes.isEmpty)) + 1
theorem chorusCall : [27,28,29,30].map entrance = [286,258,258,239] := by native_decide

-- General semantics of performance. Start times translate, note payloads never do.
abbrev Event := Nat × Tone
def place (t : Nat) (xs : List Event) : List Event := xs.map fun (x,n) => (x+t,n)
def notes (xs : List Event) := xs.map Prod.snd
theorem unchanged (t : Nat) (xs : List Event) : notes (place t xs) = notes xs := by
  simp [notes,place,Function.comp_def]

theorem fourTogether (a b c d : List Event) (x y z : Nat) :
    notes (a ++ place x b ++ place (x+y) c ++ place (x+y+z) d) =
    notes (a ++ b ++ c ++ d) := by
  simp [notes,place,Function.comp_def]

theorem duration (a b c d : Nat) : max (max a b) (max c d) ≤ a+b+c+d := by omega
-- The experimental reading (IV, 93) alters pitch only.  For arbitrary
-- simultaneous voices, duration is the supremum of the sounding endpoints.
def finish (xs : List Tone) : Nat :=
  (xs.map (fun t => t.onset + t.length)).foldl max 0
def repitch (f : Tone → Nat) (xs : List Tone) : List Tone :=
  xs.map fun t => { t with key := f t }
theorem pitchPreservesExtent (xs : List Tone) (f : Tone → Nat) :
    finish (repitch f xs) = finish xs := by
  simp [finish, repitch, Function.comp_def]

theorem damage (e : Tone) : notes [(0,e),(1,e)] = notes [(0,e),(0,e)] ∧
    ([(0,e),(1,e)] : List Event) ≠ [(0,e),(0,e)] := by simp [notes]
end Ninth


-- 原作者意见考。区分拟就、寄达与答复。托梦与书面答复同列，俱以入卷者为限。
namespace Correspondence
inductive Stage | drafted | dispatched | delivered
inductive Channel | letter | dream
inductive Position | assent | objection | reserved
structure Reply where
  channel : Channel
  position : Position
def editorialLetter := Stage.drafted
def received : List Reply := []
def onRecord (p : Position) (archive : List Reply) :=
  ∃ r ∈ archive, r.position = p

theorem «未见原作者本人提出异议之记录» :
    ¬ onRecord .objection received := by
  simp [onRecord, received]

theorem «亦未见原作者认可本次校订之记录» :
    ¬ onRecord .assent received := by
  simp [onRecord, received]

theorem «未见异议不足为同意之据» :
    ¬ (∀ archive, ¬ onRecord .objection archive → onRecord .assent archive) := by
  intro inferAssent
  exact «亦未见原作者认可本次校订之记录»
    (inferAssent received «未见原作者本人提出异议之记录»)
end Correspondence
-- Appendix III.  A note on the means of consulting the composer.
-- The dates are historical premises. The travel order belongs to the fiction.
namespace Consultation

-- Only the fields transcribed from the Vienna register (entry 32A/29).
structure Entry where
  sectionName : String
  graveNo : Nat
  deathYear : Nat
  email : Option String

def register : Entry := ⟨"32A", 29, 1827, none⟩
def issueYear : Nat := 2026
def networkMailYear : Nat := 1971

theorem particulars :
    register.sectionName = "32A" ∧ register.graveNo = 29 ∧
    register.email = none := by decide

-- A catalogue may omit an address, but any address it does list must exist.
def accurate (entry : Entry) (addresses : List String) :=
  ∀ a, entry.email = some a → a ∈ addresses

theorem omissionIsNotAbsence :
    ¬ (∀ e addresses, accurate e addresses → e.email = none → addresses = []) := by
  intro inferEmpty
  have faithful : accurate register ["editor@example.invalid"] := by
    simp [accurate, register]
  have h := inferEmpty register _ faithful rfl
  contradiction

-- For greater latitude the composer is allowed the entire year of his death.
def personalUse (y : Nat) := networkMailYear ≤ y ∧ y ≤ register.deathYear

theorem composerAndNetworkMail :
    (¬ ∃ y, personalUse y) ∧ networkMailYear - register.deathYear = 144 := by
  unfold personalUse networkMailYear register
  simp
  <;> omega

inductive Disposition | authorised | deferred
structure MotorVisit where
  departure : Nat
  arrival : Nat
  decision : Disposition
  chronology : departure ≤ arrival

-- The editorial office has deferred this expedition. No claim about actual roads.
def canDispatch (v : MotorVisit) := v.decision = .authorised

theorem travelOrder (v : MotorVisit) (h : v.decision = .deferred) :
    ¬ canDispatch v := by
  simp [canDispatch, h]

-- Merely necessary conditions. Even a punctual arrival would not guarantee an audience.
def inTime (v : MotorVisit) :=
  issueYear ≤ v.departure ∧ v.arrival ≤ register.deathYear

theorem lateness (v : MotorVisit) (h : issueYear ≤ v.departure) :
    register.deathYear + 199 ≤ v.arrival := by
  have forward := v.chronology
  change 2026 ≤ v.departure at h
  change 1827 + 199 ≤ v.arrival
  omega

theorem evenIfAuthorised :
    (∃ v : MotorVisit, canDispatch v ∧ v.departure = issueYear ∧ v.arrival = v.departure) ∧
    ¬ (∃ v : MotorVisit, canDispatch v ∧ inTime v) := by
  constructor
  · exact ⟨⟨issueYear, issueYear, .authorised, Nat.le_refl _⟩, rfl, rfl, rfl⟩
  · rintro ⟨v, _, startAfter, endBefore⟩
    have late := lateness v startAfter
    omega

-- Admitting a mode of reply does not compel the author to reply.
def dreamFiled (inbox : List Correspondence.Reply) :=
  ∃ r ∈ inbox, r.channel = .dream
theorem dreamNotCompulsory :
    ¬ ((¬ ∃ y, personalUse y) → (¬ ∃ v, canDispatch v ∧ inTime v) →
        dreamFiled Correspondence.received) := by
  intro oblige
  have h := oblige composerAndNetworkMail.1 evenIfAuthorised.2
  simp [dreamFiled, Correspondence.received] at h

-- During any given night, a dream requires at least one sleeping recipient.
def receivable (asleep : Nat → Prop) (appearsTo : Nat → Prop) :=
  ∃ editor, asleep editor ∧ appearsTo editor

theorem nightDuty (asleep : Nat → Prop) :
    (∃ appearsTo, receivable asleep appearsTo) ↔ (∃ editor, asleep editor) := by
  constructor
  · rintro ⟨_, e, h, _⟩
    exact ⟨e,h⟩
  · rintro ⟨e,h⟩
    exact ⟨fun who => who = e, e, h, rfl⟩
end Consultation
