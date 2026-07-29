# Whetstone Question-Generation Quality Review — Post-v12

## Purpose

This is a fresh evidence log for questions generated after the review-driven
quality changes in engine cache version 12. The pre-v12 corpus and its
recommendations remain in `QUESTION_GENERATION_QUALITY_REVIEW.md`; they are not
carried forward as if they were defects in the new system.

The goal is not to criticize every generated question or propose changes for
the sake of activity. Each question is checked for:

- correctness;
- fidelity to the learner's actual notes;
- alignment with what the note is trying to teach;
- usefulness at the learner's current skill level;
- independent, plausible distractors;
- clear wording and presentation; and
- evidence that the new validation plumbing is behaving as designed.

Elapsed answer time is deliberately ignored. A correct or incorrect learner
response is context, not proof that the question itself is good or bad.

## Post-change baseline

Baseline engine commit:

`6db0b33 Review-driven quality batch: genuinely blind solving, consumed verdicts, bounded distractor repair`

The implemented baseline includes:

1. one genuinely optionless, stem-only solve per chunk;
2. removal of `target_skill` from the with-options solver;
3. direct consumption of reviewer acceptance;
4. blind-issue caps on rung and mastery weight;
5. a bounded wrong-option-only distractor repair;
6. lost-function checking for component-removal questions;
7. provenance checks for decisive language or framework rules;
8. per-lemma scrutiny of worked solutions;
9. a capability check that prevents a small-instance evaluation question from
   claiming an unjustifiably high assessment level; and
10. smaller wording, domain-classification, and reviewer-effort corrections.

The following remain hypotheses rather than accepted requirements:

- formal question blueprints;
- generating options from separate open solutions;
- richer seed metadata;
- a second standalone adversarial review call; and
- a general rendering-path repair.

They should be added only if post-v12 evidence supports them.

## Decision policy

Each reviewed item receives one of four decisions:

1. **Keep** — useful and sound as delivered.
2. **Keep with polish** — retain the item; make only a local wording,
   explanation, or option repair.
3. **Downgrade or reclassify** — correct, but its evidence weight,
   pedagogical role, or difficulty label overstates what answering it proves.
4. **Reject or regenerate** — wrong, materially under-specified, ungrounded, or
   aimed at the wrong instructional construct.

Architecture changes require repeated evidence unless the defect is an
objective correctness or plumbing failure.

---

## Q-001 — Full-duplex-capable cards attached to a shared hub

**Date:** 24 Jul 2026

**Decision:** **Keep with very small wording and distractor polish.**

### Live learner and source context

- Exact source: `Computer Networks/Full duplex vs half duplex.md`
- Persisted learner record for this exact note: not yet present
- Displayed result: correct
- Displayed answer time: intentionally ignored

Because this note has no persisted learner estimate yet, the review does not
invent one from nearby networking notes or from this single response. The item
is judged as an early application question.

### Delivered-system metadata

- Domain: `computer-science`
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 2
- Mastery weight: 0.7
- Blind answer index: 0
- Blind confidence: 0.96
- Blind issue: none
- Local, fidelity, construct, presentation, and novelty gates: all passed
- Reviewer summary: source-faithful, self-contained, key requires recognizing
  that the shared medium overrides endpoint capability

This is encouraging baseline behavior. The networking vocabulary was
classified correctly, the optionless probe reached the key without a reported
issue, and the final role and evidence weight are restrained rather than
inflated.

### Approximate assessment

- Correctness: 9.5/10
- Source grounding: 10/10
- Construct alignment: 9/10
- Learning value: 8.5/10
- Difficulty calibration without a persisted skill estimate: 8/10
- Distractor independence: 7/10
- Presentation: 9.5/10
- Overall quality as delivered: 8.6/10

### Correctness and source-fidelity audit

The source explicitly states:

- half duplex permits only one active direction at a time;
- collisions are possible on a shared medium;
- older hub-based Ethernet is half duplex;
- full duplex permits simultaneous two-way communication without collisions;
  and
- modern switched Ethernet is the full-duplex example.

The stem adds a self-contained mechanism: all attached wires feed one shared
medium, and stations may begin together after observing it idle. Endpoint
hardware being capable of simultaneous send and receive does not create
independent paths through that shared medium. The keyed conclusion—half-duplex
operation with possible collisions—is correct and directly grounded in the
note.

The new scenario does not import an unstated fact needed for the answer. Its
extra mechanism is declared in the stem and asks the learner to distinguish
device capability from the constraint imposed by topology. That is legitimate
transfer rather than trivia added around a recalled definition.

### What works particularly well

- The misleading fact is relevant: full-duplex-capable cards create a real
  temptation, but do not determine the segment's operating mode.
- The question tests which constraint dominates when local capability and
  shared infrastructure disagree.
- The source's hub-versus-switch distinction is converted into a causal
  scenario rather than repeated verbatim.
- The answer can be reached from the note plus the stated setup alone.
- Application/rung 2 is appropriate. It does not pretend to prove deep network
  design mastery.
- The explanation foregrounds the useful principle: topology can constrain
  what capable endpoints can actually do.

### Small technical wording tension

The keyed option says the shared conductor:

> “permits only one transmission at a time”

while the same option correctly says collisions are possible. During a
collision, two cards do attempt and briefly perform overlapping
transmissions—the problem is that the medium cannot carry both successfully.
The explanation has the same mild tension when it says only one device “may
transmit,” then immediately describes two devices transmitting together and
colliding.

The intended meaning is clear, so this is not a key error. A more precise
version is:

> It behaves as half duplex and collisions are possible, because the shared
> medium supports only one **successful** transmission at a time regardless of
> each card's full-duplex capability.

The explanation should similarly say “only one device can transmit
successfully at a time.”

### Distractor-independence audit

The wrong answers are plausible, but two are highly correlated:

- option B says full-duplex NIC capability guarantees full-duplex operation
  without collisions;
- option C says separate send/receive circuitry in each NIC makes collisions
  impossible.

Both are instances of the same misconception: endpoint hardware overrides the
shared medium. Option D adds the corresponding throughput consequence, so the
set still works, but B and C do not represent genuinely independent reasoning
failures.

A stronger C would test a different misconception:

> It is half duplex but collision-free, because sensing the conductor idle
> prevents two cards from starting together.

That specifically tests whether carrier sensing guarantees collision
avoidance, while:

- B continues to test endpoint capability;
- C tests simultaneous idle sensing; and
- D tests aggregate-throughput reasoning.

This is a bounded wrong-option repair. The stem, key, and solution need not be
regenerated.

### Post-v12 behavior audit

**What the new system got right**

- Correct networking-domain classification.
- Genuinely blind solve produced the key with high confidence and no issue.
- All source and construct gates passed on a genuinely grounded item.
- The question was retained as application/rung 2 rather than over-promoted.
- Mastery weight 0.7 is appropriately conservative.
- No unnecessary computational oracle was invented for a conceptual item.

**Residual signal**

The reviewer described the options as “distinct misconceptions,” but B and C
are close paraphrases at the causal level. This is not evidence for a new model
call. It is evidence that the existing in-call distractor audit should compare
wrong-option rationales pairwise and ask whether two options would be accepted
or rejected for the same underlying reason.

One example is insufficient to change the architecture. Track whether this
same false-positive pattern recurs.

### Architecture evidence contributed

- Positive evidence that the consumed reviewer verdict and blind-probe path
  work on a clean conceptual transfer question.
- Positive evidence that the networking vocabulary fix is active.
- Positive evidence for restrained role and mastery weighting.
- First post-v12 hint that distractor independence may need a pairwise
  misconception-overlap test, but not enough evidence yet to change the
  engine.

## Q-002 — Peak-search output before and after transposition

**Date:** 24 Jul 2026

**Decision:** **Keep the question. Correct two objective pipeline metadata
defects.**

### Live learner and source context

- Exact delivered source:
  `DSA/Binary search/Find Peak Element II.md`
- Current Whetstone skill estimate for that exact learner key: 3.0
- Recorded observations: 4
- Displayed result: incorrect
- Displayed answer time: intentionally ignored

The learner result does not lower the question-quality score. At skill 3, a
rung-3 transfer question that requires two traces and a distinction between
the set of valid peaks and the particular peak selected by an algorithm is a
reasonable stretch.

The learner file also contains a differently capitalized historical key,
`DSA/Binary Search/Find Peak Element II.md`, with a different estimate. This
review uses the exact source path carried by the delivered item rather than
merging those records silently.

### Delivered-system metadata

- Delivered domain: `physics`
- Actual domain: computer science / DSA / binary search
- Instructional purpose: `transfer`
- Pedagogical role: `transfer`
- Validated rung: 3
- Mastery weight: 0.7
- Blind answer index: 1
- Blind confidence: 0.95
- Blind issue: none
- Local, fidelity, construct, presentation, and novelty gates: all passed
- Verification kind: `sympy`
- Verification verdict: `unsupported`
- Verification detail: SymPy unavailable

The reviewer correctly validated the answer and construct. The domain and
verification metadata are objectively wrong and are discussed separately
below.

### Approximate assessment

- Mathematical and algorithmic correctness: 10/10
- Source grounding: 10/10
- Construct alignment: 9.5/10
- Learning value: 9.5/10
- Difficulty fit for the current learner: 9/10
- Distractor independence: 9.5/10
- Presentation: 9.5/10
- Overall question quality as delivered: 9.5/10

### Correctness audit

For the original grid, the first middle-column scan examines:

\[
[30,20,25].
\]

Its maximum is 30 in row 0. The horizontal neighbours in that row are 5 and
6, so 30 passes the procedure's peak test and is returned immediately.

After transposition:

\[
G^T=
\begin{bmatrix}
5&40&7\\
30&20&25\\
6&45&8
\end{bmatrix}.
\]

The new middle column is \([40,20,45]\). Its maximum is 45 in row 2, whose
horizontal neighbours are 6 and 8, so the procedure returns 45. The keyed pair
\((30,45)\) and the worked solution are correct.

The explanation's deeper statement is also correct: transposition preserves
the peak set with coordinates swapped, but the deterministic column-oriented
search need not select the same member of that set.

### Source-fidelity and instructional-center audit

The source's central material is the column-binary-search procedure:

1. choose the middle column;
2. find that column's maximum element;
3. compare it with its horizontal neighbours;
4. return it if it is a peak; otherwise move toward the larger neighbour.

The question uses exactly those mechanics. Transposition is defined in the
stem, so no external mathematical vocabulary is required. The new demand is
to compare the output of the same deterministic procedure under a
representation change.

This is a good small-instance question for a coding note. It is unlike a weak
“run the example once” exercise:

- the two traces form a counterexample to the assumption that the algorithm
  returns the global maximum;
- the learner must separate an invariant property (which cells are peaks) from
  a non-invariant choice (which peak this orientation-sensitive procedure
  encounters);
- the changed representation is causal rather than decorative; and
- the result teaches something about the algorithm beyond the two numbers.

The capability demonstrated is therefore more than evaluating one ordinary
input. Rung 3 and the `transfer` role are justified.

### Distractor audit

The four answers form a clean \(2\times2\) outcome grid:

- \((30,30)\): assumes the selected value is invariant;
- \((30,45)\): traces both orientations correctly;
- \((45,45)\): assumes the procedure always returns the global maximum; and
- \((45,30)\): reverses or mis-associates the two traces.

Unlike Q-001's partially overlapping B/C options, these wrong answers are
rejected for genuinely different reasons. They also share the same form and
do not reveal the key stylistically. This is strong positive evidence for the
current distractor-generation and review path.

### Minor content observations

- The recursive half of procedure \(P\) is fully stated but not exercised:
  both grids return on the first middle-column check. This is acceptable
  because the target is orientation dependence, not a complete multi-step
  binary-search trace.
- “Frame-dependence” is an unnecessary topic label for an algorithmic
  orientation question and likely contributed to the wrong domain
  classification. The learner-facing stem itself does not suffer from this.
- The worked solution is detailed without becoming circular: it shows the two
  scans before stating the invariant/non-invariant distinction.

No stem, key, option, or explanation repair is needed.

### Objective pipeline defect 1: wrong domain

The delivered item is marked `physics`, even though:

- its source path begins with `DSA/Binary search`;
- its source is an algorithm note containing C++ code;
- its procedure is binary search over matrix columns; and
- there is no physics construct in the stem.

This is not a subjective classification preference. It is an incorrect domain
label. The previous vocabulary patch fixed networking notes but did not make
classification robust for this case.

Low-risk correction direction:

- treat explicit high-confidence source-path signals such as `DSA`,
  `Algorithms`, `SQL`, `Operating Systems`, or a code-language subtree as
  stronger than metaphorical words in a generated topic;
- classify from source content/path before considering the generated topic
  label; and
- prevent terms such as “frame,” “peak,” “grid,” or “transpose” from pushing an
  algorithm question into physics without actual physics evidence.

Because the defect is objective and domain metadata can alter downstream
author/reviewer instructions, it does not need multiple examples before being
eligible for a small fix.

### Objective pipeline defect 2: verifier availability and routing

The item contains a deterministic verification script using only:

- lists;
- loops;
- regular expressions; and
- ordinary Python arithmetic.

It does not import or use SymPy. Its verification kind is nevertheless
`sympy`, and the final verdict is `unsupported` because SymPy is unavailable.
Q-003 subsequently showed that this is not merely one author's incorrect kind:
even an item marked `numeric` receives the same unsupported verdict. The
oracle's availability check currently requires `import sympy` before it will
run **any** script.

There is a second mismatch: this script imports `re`, while the AST sandbox's
allowed-import list does not include `re`. Even if SymPy were installed, the
script as generated would still be rejected by the harness.

The independent blind/reviewer pass found the correct answer, so this did not
damage the delivered key. It did, however, silently remove one intended layer
of verification while the item still reached rung 3.

Low-risk correction direction:

- make plain Python availability sufficient for `numeric` scripts and require
  SymPy only for `sympy` scripts;
- infer or validate the declared kind against actual imports/features rather
  than the question's mathematical appearance;
- either safely allow `re` in the sandbox or explicitly teach the author not
  to generate regex-based key parsing;
- make an unsupported intended verifier visible to acceptance or evidence
  weighting rather than treating it like a successful oracle.

### Post-v12 behavior audit

**What the new system got right**

- The optionless probe reached the correct ordered pair with high confidence.
- The reviewer correctly identified that both traces are necessary.
- The assessment-level capability check did not collapse this to
  understanding merely because the grids are small.
- Rung 3, transfer role, and 0.7 mastery weight are well calibrated.
- The reviewer correctly recognized the distractors as independent.
- All learner-facing mathematical rendering is clean.

**What remains wrong**

- Domain classification says physics.
- The intended verifier was not run due to incorrect backend selection.

These are plumbing/metadata defects, not reasons to reject or weaken the
question.

### Architecture evidence contributed

- Strong positive evidence for the lean optionless probe and capability
  calibration on a coding-note transfer question.
- Strong positive evidence for a structured misconception-grid option set.
- Objective evidence that domain classification should privilege strong
  source-path/content signals over ambiguous generated vocabulary.
- Objective evidence that numeric verification must not be globally blocked by
  missing SymPy, generated imports must match the sandbox whitelist, and
  `unsupported` should not be verification-equivalent to success.

## Q-003 — Tracing guarded account operations

**Date:** 24 Jul 2026

**Decision:** **Reject as evidence of encapsulation and replace.** It may survive
only as a very low-weight prerequisite tracing exercise.

### Live learner and source context

- Exact source: `Object Oriented Programming/Encapsulation.md`
- Current Whetstone skill estimate: 0.0
- Recorded observations: 6
- Displayed result: correct
- Displayed answer time: intentionally ignored

A beginner can reasonably receive a simple foundation question, so the
problem is not merely that the arithmetic is easy. The problem is that the
question does not test the concept for which it awards evidence.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: `Tracing a bank account through guarded deposit/withdraw calls`
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 3
- Mastery weight: 0.8
- Displayed difficulty: Stretch
- Blind confidence: 0.99
- Blind issue: none
- All review gates: passed
- Reviewer reason: guarded simulation verified; stem self-contained;
  distractors distinct
- Verification kind: `numeric`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The correctness gate worked, but the construct/capability judgment did not.

### Approximate assessment

- Arithmetic and execution correctness: 10/10
- Literal source-example grounding: 9/10
- Alignment with encapsulation: 2/10
- Learning value for the source note: 3/10
- Difficulty-label accuracy: 2/10
- Distractor quality for a tracing exercise: 8/10
- Presentation: 9.5/10
- Overall quality as an encapsulation question: 3.5/10
- Overall quality as a beginner `if`-trace exercise: about 7/10

### Correctness audit

The key and explanation are mechanically correct:

1. the first withdrawal is rejected, leaving 300;
2. the positive deposit raises the balance to 700; and
3. the final withdrawal reduces it to 500.

The distractor arithmetic is also coherent. There is no wrong answer-key or
worked-solution defect.

### Why it is a bad question for this note

The note's instructional center is encapsulation:

- private state;
- controlled public interfaces;
- prevention of arbitrary external mutation;
- validation at the boundary;
- hiding implementation details; and
- preserving a public interface while internals change.

The question removes all of those ideas. It does not say that the balance is
private, place the calls in a class/client relationship, compare direct access
with method access, ask about an invariant, or test whether an internal change
affects callers.

Everything needed is restated as two ordinary conditional arithmetic rules.
A learner with no knowledge of objects, classes, access control, or
encapsulation can answer perfectly. Removing the source concept changes
nothing about the solution.

The final paragraph tries to elevate the trace by observing that order matters.
That observation is true, but it is about stateful conditional execution, not
encapsulation. It does not rescue construct alignment.

### Why the new capability rule failed

The reviewer prompt asks:

> What capability emphasized by the source does a correct answer demonstrate?

The honest answer here is only:

> Evaluate three guarded operations on one small input.

The source section is not chiefly a procedural execution lesson. It is a
conceptual explanation that happens to contain a `BankAccount` example.
Therefore the implemented rule should have capped the item at understanding.
More importantly, the construct litmus should have assigned very low mastery
weight because no encapsulation knowledge is load-bearing.

Instead, two seed-extraction fields narrowed the task:

- `source_kind` became `procedure`; and
- `target_skill` became “Tracing balance through validated
  deposit/withdraw method calls.”

The candidate author does not control these values: the pipeline correctly
overwrites its declarations with the assigned seed. The failure occurs one
stage earlier. Seed extraction turned an example inside a conceptual note into
an isolated procedure, and the reviewer validated against that narrow seed
without restoring the note's actual instructional center.

This is still a self-justifying loop, but it is a **seed/reviewer** loop rather
than an author/reviewer loop: extraction defines the example trace as the
skill, and review approves the candidate for matching that extracted skill.

The optionless probe cannot catch this. It correctly solves the stem, but
blind solvability does not establish that the intended source concept was
needed.

### Appropriate disposition

Do not count this as rung-3/application evidence for encapsulation.

Possible handling:

- reject it and generate a replacement; or
- retain it only as a low-weight prerequisite trace at foundation level, with
  no meaningful increase to encapsulation mastery.

Given the learner's skill estimate of 0, a simple replacement is appropriate,
but it must actually test controlled access. For example:

> `balance` is private. Clients can call `deposit` and `withdraw`, both of
> which enforce the account's rules, but cannot assign to `balance` directly.
> Which design property prevents outside code from bypassing those checks?

A slightly stronger alternative:

> The class changes its private representation from rupees as a floating-point
> value to paise as an integer while keeping the same public methods and
> behavior. Why does correctly written client code not need to change?

Both remain accessible while testing the note rather than its arithmetic.

### Distractor audit

For the accidental tracing construct, the numeric alternatives are reasonable:

- unconditional signed summation;
- clamping the rejected withdrawal to zero;
- the correct guarded trace; and
- incorrectly rejecting the last withdrawal.

This is not a distractor failure. Good options cannot compensate for testing
the wrong capability.

### Repeated verifier defect

This item is declared `numeric`, yet its script is marked `unsupported` because
the oracle globally requires SymPy. It also imports `re`, which the current AST
whitelist disallows. Together with Q-002, this confirms that the verifier issue
is systemic rather than a one-item author-routing mistake.

The blind agreement prevented an unchecked key from slipping through here,
but a deterministic and inexpensive oracle was needlessly unavailable.

### Post-v12 behavior audit

**What worked**

- Correct key and explanation.
- Blind solver agreement.
- Self-contained wording.
- Distinct tracing-error alternatives.
- Correct computer-science domain.

**What failed**

- Construct gate passed although encapsulation was unnecessary.
- Capability cap did not reduce the assessment level.
- Rung 3, `application`, Stretch, and 0.8 mastery weight materially overstate
  the evidence.
- The example-level seed skill displaced the note's learning goal.
- Numeric verification was unavailable for the same SymPy/runtime reason seen
  previously.

### Architecture evidence contributed

- Direct post-v12 evidence that the cheap capability rule is not reliably
  consumed.
- Repeats the old instructional-center failure on a coding example inside a
  conceptual note.
- Supports carrying an independently extracted, immutable **note-level**
  instructional center alongside the narrower seed skill.
- Supports distinguishing “conceptual note containing example code” from a
  section chiefly about executing a procedure.
- Confirms the verifier-availability defect across both `sympy` and `numeric`
  items.

### Bounded correction direction

Before adding a large blueprint or seed-metadata system, strengthen the
existing reviewer contract with consumed structured fields:

- `source_emphasized_capability`;
- `demonstrated_capability`;
- `small_instance_only`;
- `source_chiefly_procedural`; and
- `target_skill_load_bearing`.

Acceptance should cap assessment level and mastery weight mechanically when:

- `small_instance_only=true`; or
- `target_skill_load_bearing=false`.

The source-emphasized capability should be extracted at the note/section level,
before individual example seeds are split out, or derived by the reviewer
directly from the full source envelope. The existing immutable seed skill can
remain useful, but it must not be the only construct standard when that seed is
merely an example subordinate to a conceptual note.

This example supplies concrete post-change evidence for that bounded
structural addition; it is no longer merely a speculative desire for richer
metadata.

## Q-004 — Dynamic-dispatch overhead threshold

**Date:** 24 Jul 2026

**Decision:** **Skip during core polymorphism practice.** Retain only as
optional quantitative performance enrichment with little or no polymorphism
mastery weight.

The numeric answer is deliberately not reproduced here because the learner
asked whether to skip before answering.

### Live learner and source context

- Exact source: `Object Oriented Programming/Polymorphism.md`
- Persisted learner record for this exact note: not yet present
- Question was still unanswered when reviewed
- Elapsed response time: not applicable and never used

Without a persisted estimate, the system should avoid claiming fine-grained
personal difficulty calibration. The more important issue is construct
alignment.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: binding timing and performance cost
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 4
- Mastery weight: 0.55
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Reviewer reason: the mathematics is correct; the stem supplies the per-call
  model; the skill is partly handed to the learner
- Verification kind: `numeric`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The reviewer noticed the central weakness but did not convert it into an
appropriate acceptance, rung, or mastery decision.

### Approximate assessment

- Mathematical correctness: 10/10
- Thematic connection to the note: 7/10
- Polymorphism construct alignment: 4/10
- Learning value for core polymorphism: 4.5/10
- Learning value as performance-modeling enrichment: 8/10
- Difficulty/rung calibration: 3/10
- Distractor quality for the algebraic construct: 8.5/10
- Presentation: 9.5/10
- Overall as a core polymorphism question: 4.5/10

### Is it genuinely connected to polymorphism?

Yes, but only weakly and indirectly.

The source teaches that:

- compile-time polymorphism is resolved early;
- run-time polymorphism uses dynamic method dispatch;
- the actual overridden method is selected at runtime; and
- late binding is slower than early binding.

The question takes that final qualitative statement and supplies a hypothetical
fixed per-call overhead. Quantifying when a fixed overhead becomes negligible
is a legitimate performance-analysis extension. It is not random decoration.

However, the stem supplies every dispatch fact needed for the calculation:

- dynamic dispatch adds a fixed cost to each call;
- direct dispatch adds no such cost;
- the body cost is given; and
- the required percentage bound is given.

After those statements, the learner only needs to compare two totals and solve
a percentage inequality. Replacing “dynamic dispatch” with logging,
instrumentation, bounds checking, or any other fixed per-call overhead leaves
the reasoning unchanged.

No knowledge of overriding, base references, actual versus reference type,
virtual dispatch semantics, or substitutability is required. Therefore the
question is related to polymorphism as an **application context**, but it does
not meaningfully assess polymorphism.

### Should the learner skip it?

**Yes, if the current goal is to practise and measure OOP/polymorphism
understanding.**

It is worth doing only if the learner also wants a small performance-modeling
exercise about fixed overhead and relative cost. If retained for that purpose,
it should be labelled enrichment and should contribute negligible evidence to
the source note's polymorphism mastery.

### Why rung 4 is not justified

The reviewer explicitly says the relevant skill is “partly handed by the
stem,” yet the item remains at rung 4. Its blind solution can be completed from
the stem's arithmetic model without retrieving the source concept.

The large call count and number of subclasses do not create deeper OOP
reasoning:

- the call count cancels from the relative comparison; and
- the subclass count does not affect the supplied fixed per-call cost.

Those values function as algebraic confounds and distractor generators. That
can make a good quantitative question, but it does not turn the item into
high-rung polymorphism transfer.

An honest capability statement is:

> Model the relative impact of a fixed per-operation overhead.

That is not the source note's principal capability. The appropriate handling
is enrichment outside mastery scoring, not rung-4 application.

### Distractor audit

The alternatives represent distinct mathematical mistakes:

- using the wrong percentage budget;
- applying the correct threshold relation;
- incorrectly multiplying overhead by the number of subclasses; and
- multiplying by the percentage instead of dividing.

They are well designed for the performance-algebra problem. As in Q-003, good
distractors do not fix construct mismatch.

### Better core-polymorphism directions

At an introductory level, prefer questions where the dynamic-dispatch rule is
the bottleneck:

- a base-class pointer refers to objects of several subclasses; determine
  which overridden method runs and why;
- compare overloading with overriding and identify when binding occurs;
- change only the actual object type while holding the reference type fixed
  and predict the call;
- determine which design permits one shared interface to invoke
  subtype-specific behavior; or
- find the smallest code change that accidentally converts dynamic dispatch
  into static binding.

A performance question can remain in the pool, but it should first require a
semantic design choice that only polymorphism knowledge resolves; the
percentage calculation should be secondary.

### Post-v12 behavior audit

**What worked**

- Correct computer-science domain.
- Mathematically coherent, self-contained item.
- Blind solve and reviewer both recognized the correct model.
- Reviewer noticed that the skill was partly supplied.
- Distinct algebraic distractors.
- Clean learner-facing rendering.

**What failed**

- `skill_bypassed`/construct logic did not reject or sufficiently demote an
  item solvable without polymorphism knowledge.
- Rung 4 materially overstates demonstrated capability.
- A 0.55 mastery weight is still too high for core polymorphism evidence.
- The reviewer's own warning (“skill partly handed by stem”) was not consumed
  strongly enough.
- Numeric verification is again unavailable.

### Architecture evidence contributed

- A second consecutive post-v12 construct example showing that correctness and
  thematic relation can still pass as mastery evidence when the source skill
  is not load-bearing.
- Demonstrates a different failure mode from Q-003: here the seed skill is
  genuinely note-related, but the stem supplies it and leaves only generic
  mathematics.
- Supports mechanically consuming `skill_bypassed` or a structured
  `target_skill_load_bearing` result, rather than relying on reviewer prose and
  a moderate weight reduction.
- Supports an explicit `enrichment` role for useful adjacent questions that
  should not update core note mastery.
- Repeats the numeric-verifier availability defect for a third computable item.

### Bounded correction direction

This example strengthens the Q-003 recommendation:

- require a structured `target_skill_load_bearing` boolean;
- when false, reject the item from mastery-bearing practice or route it to
  `enrichment`;
- cap mastery weight near zero for enrichment;
- prevent rung 3–4 when the source fact is supplied in the stem and all
  remaining work is a generic prerequisite; and
- display enrichment distinctly so the learner can choose whether to attempt
  or skip it.

This is narrower than adding a new adversarial call or a full blueprint system.
It makes the existing reviewer judgment operational.

## Q-005 — Per-query crossover between iterative and “closed-form” range XOR

**Date:** 24 Jul 2026

**Decision:** **Reject as mastery evidence for range XOR.** It may survive as
low-stakes generic algorithm-selection enrichment, but it should not update
mastery of `XOR of numbers in a given range.md`.

### Live learner and source context

- Exact source: `DSA/Bit manipulation/XOR of numbers in a given range.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The note's main optimal mechanism is:

1. recognize the four-case pattern for XOR from `1` through `n`, indexed by
   `n % 4`; and
2. compute range XOR as
   `prefixXor(R) ^ prefixXor(L - 1)`.

The note also labels brute force `O(N)` and the prefix formula `O(1)`. That
complexity contrast is genuinely present, so this item is not ungrounded.
However, it selects only the least domain-specific sentence in the note and
does not require the learner to understand or execute the algorithm that makes
the constant-time result possible.

With no learner estimate for this note, there is also no basis for treating an
adjacent cost-model exercise as a calibrated stretch question.

### Delivered-system metadata

- Domain: `mathematics`
- Topic: complexity of iterative versus closed-form range XOR
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 3
- Mastery weight: 0.6
- Blind confidence: 0.99
- Blind issue: none
- All reviewer gates: passed
- Reviewer reason: arithmetic and distractors are correct; the item
  “genuinely tests” the source's `O(N)`/`O(1)` contrast
- Verification kind: `numeric`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The delivered metadata is internally consistent with the extracted seed:
seed `s5` itself is “Comparing time complexity of iterative vs closed-form
range XOR.” This is therefore not an author drifting away from its assigned
seed. It is a larger instructional-center problem: the seed extractor and
acceptance path allow a minor complexity footnote to stand in for the note's
substantive learning objective.

The `mathematics` domain label is also weak. The source is a DSA/bit
manipulation note and the item is framed as algorithm selection. Even if kept
as enrichment, `computer-science` is the more useful routing label.

### Approximate assessment

- Correctness: 10/10
- Literal source grounding: 7/10
- Range-XOR construct alignment: 2.5/10
- Generic algorithm-selection value: 7.5/10
- Learning value for this source note: 3.5/10
- Difficulty/rung calibration: 3/10
- Explanation quality for the actual arithmetic task: 9/10
- Overall as a range-XOR mastery question: 3.5/10

### Why the learner's criticism is correct

The XOR operation appears only in the story. To solve the item, the learner
does not need to:

- compute a single XOR;
- know the `n % 4` prefix pattern;
- know why XOR cancellation yields the range formula;
- apply `prefixXor(R) ^ prefixXor(L - 1)`;
- implement either range-XOR method; or
- identify a boundary error such as using `L` instead of `L - 1`.

The stem directly supplies two exact costs, `N_i` and `25`. The remaining task
is simply:

> For each workload group, choose the smaller supplied number and multiply by
> the group count.

“Range XOR” can be replaced by searching, compression, logging, or any two
procedures with costs `N` and `25`; the solution route and answer remain
unchanged. This is the strongest possible sign that the source's distinctive
skill is not load-bearing.

### What is still good about the question

It is not nonsense and should not be judged as such:

- The arithmetic is correct.
- It accurately reflects the note's asymptotic contrast.
- It demonstrates that an asymptotically superior method need not have the
  lower supplied operation count for every tiny input.
- The two workload regimes make per-instance algorithm selection meaningful.
- The explanation cleanly distinguishes the mixed strategy from both pure
  strategies.

Those properties make it a reasonable introductory cost-model or hybrid
strategy exercise. They do not make it evidence that the learner understands
range XOR.

### The artificial constant is acceptable only as an explicit model

The note does not say that the closed-form method takes exactly 25 operations.
The question clearly introduces this as a hypothetical cost model, so it does
not create a correctness or grounding defect by itself. New givens are allowed
when the answer follows from those givens plus the source.

The problem is instead that the invented cost fully replaces the source
mechanism. Once “25 operations” is stated, the learner has no reason to know
what the formula is or how it works.

### Why rung 3 and 0.6 mastery weight are excessive

The item may involve a new workload, but its demonstrated capability is only:

> Minimize a sum when two per-item costs are explicitly provided.

That is generic arithmetic/application, not transfer of range-XOR knowledge.
The reviewer correctly saw that the source contains an `O(N)`/`O(1)` contrast,
but it treated literal overlap with one seed as sufficient construct
alignment. It did not ask whether success distinguishes a learner who studied
the range-XOR note from one who never saw it.

For core practice, the item should be rejected. If the product intentionally
supports adjacent enrichment, it should receive approximately zero
range-XOR mastery weight and an honest low-rung cost-model label.

### Better source-aligned directions

Keep the useful idea of many queries, but make the XOR mechanism necessary:

- give several concrete `[L, R]` queries and require both the range XORs and
  the total operation comparison;
- ask the learner to derive which `n % 4` branch each endpoint reaches before
  applying the prefix identity;
- present a wrong implementation using
  `prefixXor(R) ^ prefixXor(L)` and ask for the smallest counterexample;
- ask why the prefix-XOR sequence has period four, then use that result on a
  large range;
- compare brute force with the optimal method while withholding the
  constant-time output, so the learner must actually compute it; or
- give many queries whose widths are identical but whose answers differ,
  preventing width alone from solving the question.

The first or fifth direction preserves the cost-model lesson while making
range-XOR knowledge load-bearing.

### Post-v12 behavior audit

**What worked**

- The author stayed faithful to its assigned complexity seed.
- The question is correct, self-contained, and cleanly rendered.
- Blind solving and option rationales are accurate.
- The explanation is concise and internally consistent.
- No unsupported external fact is needed to answer it.

**What failed**

- The reviewer equated seed fidelity with note-level construct alignment.
- `construct_gate` passed although XOR is completely bypassable.
- The capability check did not demote a question whose answer demonstrates
  only selection between two explicitly supplied costs.
- Rung 3 and 0.6 mastery weight overstate evidence for the source note.
- The DSA item was routed to `mathematics`.
- Numeric verification was again unavailable.

### Architecture evidence contributed

- This is the clearest post-v12 example that **a faithful seed can still be a
  poor proxy for the note's instructional center**.
- Unlike Q-003, no example-level procedure was mistaken for the goal.
- Unlike Q-004, the source fact is not merely handed over; the item genuinely
  uses the complexity contrast. The failure is subtler: a secondary fact is
  used while the note's distinctive algorithm is absent.
- It therefore supports separating:
  1. source support,
  2. seed-skill use, and
  3. note-level mastery relevance.
- It is another false negative for `target_skill_load_bearing` in practical
  terms: the metadata calls the skill “range XOR,” but the load-bearing part is
  only generic cost comparison.
- It repeats the unavailable numeric-verifier defect.

### Bounded correction direction

Do not ban complexity questions from algorithm notes. Add a narrow distinction:

- establish one note-level `instructional_center` independently of individual
  seeds;
- let seeds carry `central`, `supporting`, or `enrichment` relevance;
- ask the reviewer for both `seed_skill_load_bearing` and
  `instructional_center_load_bearing`;
- allow a supporting-seed question into core practice only when its result is
  explicitly low weight or when it also exercises the central mechanism; and
- apply a substitution test: if the source topic can be replaced by an
  unrelated process without changing the solution route, route the item to
  enrichment.

This is compatible with the already recommended structured capability fields.
It does not require blueprints or another model call.

## Q-006 — Scheduling three frames over a half-duplex radio link

**Date:** 24 Jul 2026

**Decision:** **Keep.** This is a sound application question. Calibrate it as
approximately rung 3 rather than rung 4; the 0.7 mastery weight is defensible
but slightly generous without a learner record.

### Live learner and source context

- Exact source: `Computer Networks/Full duplex vs half duplex.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The note's instructional center is the distinction:

- half duplex permits both directions, but only one direction at a time;
- devices must take turns and may wait; and
- full duplex permits simultaneous two-way traffic.

This question takes that central rule and adds a clearly stated turnaround
cost. Unlike Q-005, it does not select a minor complexity footnote while
discarding the topic's mechanism.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: duplex communication
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 4
- Mastery weight: 0.7
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Reviewer reason: half-duplex serialization is load-bearing; the introduced
  turnaround rule is defined in the stem; key and distractors are correct
- Verification kind: `sympy`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The author used the central half-duplex seed rather than a peripheral example:
“both directions supported, but only one active at a time.”

### Approximate assessment

- Correctness: 10/10
- Source faithfulness: 9/10
- Construct alignment: 8.5/10
- Application/transfer value: 8.5/10
- Difficulty calibration: 7/10
- Explanation quality: 9/10
- Presentation: 9.5/10
- Overall: 8.7/10

### Why this is genuinely source-connected

The added scheduling layer does not replace the source concept. It asks for a
consequence of that concept:

- because only one direction can be active, all three frame durations must be
  serialized;
- because both directions have queued traffic, at least one direction change
  is unavoidable; and
- grouping the same-direction frames avoids an unnecessary extra turnaround.

If the link were full duplex, the two directional workloads could overlap and
the makespan model would change. Therefore duplex mode is causally relevant,
not decorative vocabulary.

The question also reflects the note's statement that half duplex has lower
performance because devices take turns and wait. The 2 ms turnaround is new,
but it is explicitly defined and used together with the note; introduced
conditions of this kind are legitimate transfer.

### Does stating the half-duplex rule make the skill bypassable?

The stem says the link carries traffic in only one direction at a time. That
means it does not test recall of the definition or recognition from an
unstated scenario.

That is acceptable here because the intended capability is application:
propagate the serialization constraint through a new scheduling problem. A
self-contained transfer question may state the governing rule and test its
consequences.

This is an important counterexample to an overly harsh load-bearing test. The
right distinction is:

- **retrieval bypassed:** the learner need not recall the definition; versus
- **application bypassed:** the learner can ignore the rule entirely.

Only the second is fatal to construct alignment. In this item, retrieval is
supplied but application is indispensable.

### Why it is stronger than Q-004 and Q-005

- Q-004 supplied the entire dispatch cost model and left generic percentage
  algebra; polymorphism semantics never affected the calculation.
- Q-005 supplied two costs and left `min` plus multiplication; no XOR
  mechanism affected the calculation.
- Q-006 supplies a new turnaround cost, but the source's one-direction-at-a-
  time rule determines whether durations sum or overlap. The source rule and
  the new condition jointly determine the schedule.

The scheduling structure could be abstracted to other single-server systems,
but that alone does not invalidate the question. Many genuine applications
share mathematical structure. What matters is that the source's central rule
maps correctly onto that structure and remains causally necessary.

### Rung and mastery calibration

Rung 4 is somewhat inflated. There are only three frames and two sender
classes. Once serialization is recognized:

1. sum three equal airtimes;
2. observe that one reversal is unavoidable; and
3. group the two same-direction frames.

This is a clean multi-step application, but it does not require a difficult
search, a hidden networking edge case, or synthesis across multiple source
concepts. Rung 3 is more honest.

A 0.7 mastery weight is not absurd because the central half-duplex rule is
used correctly. In the absence of a persisted estimate, approximately
0.55–0.65 would be more conservative. It should contribute evidence of
applying half-duplex serialization, not of recalling all comparison-table
facts such as collisions or hub behavior.

### Distractor audit

The hidden alternatives represent distinct mistakes:

- the correct serialized schedule with one turnaround;
- alternating senders and paying two turnarounds;
- serializing correctly but omitting turnaround; and
- treating the two directions as simultaneous full-duplex loads.

These are unusually clean distractors. The `10 ms` alternative directly tests
the duplex distinction; `15 ms` versus `19 ms` separates recognition of
serialization from optimization of the schedule.

### Explanation audit

The explanation is correct and well ordered:

- establishes the serialized airtime;
- isolates the number of reversals as the optimization variable;
- compares grouped and alternating schedules; and
- contrasts the full-duplex model.

“Airtime” is reasonable radio terminology, though “link occupancy time” would
be slightly more neutral given that the stem calls it a link. No correction is
necessary.

### Post-v12 behavior audit

**What worked**

- Correct domain and central source seed.
- Source rule is causally used in a novel but understandable application.
- Added assumptions are explicit rather than smuggled in.
- Blind solve and reviewer correctly distinguish serialization from overlap.
- Strong, non-duplicative distractors.
- Clear explanation and clean rendering.

**What could improve**

- Rung 4 slightly overstates the search and inference burden.
- Mastery weight is a little aggressive without learner history.
- `sympy` verification is marked unsupported even though the script is a
  small finite enumeration using only standard-library `itertools` and `re`.

### Architecture evidence contributed

- Positive evidence that post-v12 can generate a faithful application rather
  than an instance trace or generic arithmetic wrapper.
- Shows that a source rule may be stated for self-containment while its
  application remains load-bearing.
- Supports splitting `target_skill_load_bearing` into retrieval and
  application judgments so a strict anti-giveaway rule does not reject good
  transfer.
- Supports a small rung reduction based on the honest demonstrated capability,
  without rejecting the question.
- Provides another concrete verifier-routing defect: a standard-library finite
  enumeration is unnecessarily classified behind the unavailable SymPy
  prerequisite.

### Bounded correction direction

- Retain the item.
- Lower validated rung from 4 to approximately 3.
- Slightly reduce mastery weight when no learner estimate exists.
- Keep the reviewer rule that explicit introduced conditions are allowed.
- Add separate structured judgments for `retrieval_required` and
  `application_required`; accept self-contained transfer when application is
  genuinely required.
- Route scripts that do not import SymPy through the ordinary numeric Python
  harness rather than globally requiring SymPy.

## Q-007 — Minimum coloring of a triangle-free 5-cycle

**Date:** 24 Jul 2026

**Decision:** **Keep.** This is a good conceptual application of the source as
it currently exists. Rung 3 and 0.7 mastery weight are reasonable.

### Live learner and source context

- Exact source: `DSA/Recursion/M coloring problem.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The current source is brief: it contains the M-coloring problem statement and
two examples, including a triangle that cannot be colored with two colors. It
does not currently contain a substantive backtracking implementation or
algorithm analysis after its malformed `## Solution{` heading.

Therefore, judging this item against the note that actually exists—not against
the fuller coding lesson its filename might imply—the conceptual coloring
question is well aligned.

### Delivered-system metadata

- Domain: `general`
- Topic: graph coloring, minimum colors, and the triangle-free trap
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 3
- Mastery weight: 0.7
- Blind confidence: 0.99
- Blind issue: none
- All reviewer gates: passed
- Reviewer reason: graph is fully specified; triangle-freeness is a genuine
  lure; odd-cycle reasoning and all distractors are valid
- Verification kind: `sympy`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

### Approximate assessment

- Correctness: 10/10
- Faithfulness to the current source: 9/10
- Construct alignment: 9/10
- Learning value: 8.8/10
- Difficulty calibration: 8.5/10
- Diagram usefulness: 9/10
- Explanation quality: 9/10
- Overall: 8.9/10

### Why this is more than a copied instance

The source example uses a triangle and two colors. A weak mutation would merely
rename the vertices or ask the same triangle question again.

This item instead changes the decisive structure:

- the new graph has no triangle;
- it still cannot use only two colors because it contains an odd cycle; and
- the learner must distinguish “triangle-free” from “bipartite.”

That is a useful conceptual generalization from the source's local
“third vertex sees both colors” argument. Walking two colors around the ring
recreates the same obstruction at the closing vertex without requiring the
learner to know the bipartite theorem by name.

The triangle-free sentence is not irrelevant decoration. It deliberately
removes the most obvious reason from the source example and tests whether the
learner overgeneralized “a triangle is what forces three colors.”

### Source-faithfulness boundary

The note does not explicitly state:

> A graph is two-colorable exactly when it has no odd cycle.

The explanation mentions that theorem, but it also proves the needed special
case directly by alternating colors around the five vertices. The answer is
therefore derivable from:

- the source's adjacency-coloring rule;
- the fully specified graph; and
- elementary case propagation shown in the solution.

This satisfies the established grounding policy: new terminology is
acceptable when the decisive result follows from the stem plus the note rather
than depending on an unstated specialized fact.

### Fit with the learner's “coding-note instance” concern

This particular item is acceptable even though it asks about one finite graph:

- the current note does not actually teach a backtracking implementation;
- the instance is selected to expose a general misconception;
- the explanation extracts the reusable odd-cycle principle; and
- the learner must prove both insufficiency of two colors and sufficiency of
  three.

If the source later gains a full recursive coloring algorithm, this item
should remain as conceptual foundation rather than being treated as evidence
of tracing, implementing, or analyzing that algorithm.

### Diagram audit

The diagram faithfully renders the five-cycle and materially reduces parsing
load. It does not reveal a coloring or the answer. The text fully specifies the
graph, so the question also remains accessible if the figure fails.

This is a good use of an optional diagram: supportive, accurate, and
non-essential.

### Distractor audit

The numeric alternatives are clean:

- `2`: the intended “triangle-free implies two-colorable” misconception;
- `3`: correct;
- `4`: overcounting local conflicts; and
- `5`: assigning a unique color to every vertex and ignoring reuse.

Although the learner-facing format is integer response, these alternatives
give the verifier and explanation meaningful misconception anchors.

### Metadata issues

Two small plumbing defects remain:

- `domain: general` should be `computer-science` or a graph-theory category,
  given the DSA source path and generated topic; and
- `source_name: DSA/Recursion (1 notes)` is a grouped-source display label even
  though the exact source path is one note.

Neither harms the question itself, but both can weaken routing, analytics, and
provenance display.

### Post-v12 behavior audit

**What worked**

- A worked-example seed was transformed into a genuinely different structural
  case rather than a number swap.
- The central adjacency-coloring constraint is load-bearing.
- The author created a useful false heuristic and then defeated it.
- Rung, role, and mastery weight are broadly honest.
- The diagram and text agree.
- Blind solve, reviewer, distractors, and explanation are all correct.

**What could improve**

- Correct the `general` domain classification.
- Preserve the exact note title instead of a grouped one-note source label.
- Route the standard-library exhaustive-coloring script without requiring
  SymPy; it imports only `itertools`.

### Architecture evidence contributed

- Positive evidence that example-derived seeds should not be categorically
  demoted: a good mutation can expose a reusable misconception.
- Demonstrates the desired difference between a mere small instance and a
  deliberately diagnostic instance.
- Supports judging against the source content actually present, not the
  expected curriculum implied by a filename.
- Supports allowing a concise direct proof when the explanation introduces a
  theorem name not explicitly present in the note.
- Repeats domain/provenance metadata and verifier-routing defects without
  undermining question quality.

### Bounded correction direction

- Keep the item unchanged.
- Fix domain routing from `general`.
- Store the exact source title for a one-note item.
- Classify the verification script by its actual imports/capabilities rather
  than the author's broad `sympy` label.
- If algorithmic content is later added to the note, tag this as conceptual
  foundation so it does not overclaim implementation mastery.

## Q-008 — Invariance of distinct XOR-triplet counts under transformations

**Date:** 24 Jul 2026

**Decision:** **Keep, with a small worked-solution repair.** The question is a
strong transfer item. The key and all four option judgments are correct, but
one general lemma in the explanation is overstated.

### Live learner and source context

- Exact source:
  `DSA/Bit manipulation/Number of Unique XOR Triplets II.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The current note contains the problem definition and two examples. Its
distinctive ingredients are:

- triplet values use XOR;
- indices satisfy `i <= j <= k`; and
- repeated indices are allowed.

The item extends those ingredients into a question about which transformations
preserve the cardinality of the reachable XOR-value set.

### Delivered-system metadata

- Domain: `physics`
- Topic: bit manipulation
- Instructional purpose: `transfer`
- Pedagogical role: `transfer`
- Validated rung: 3
- Mastery weight: 0.75
- Blind confidence: 0.96
- Blind issue: none
- All reviewer gates: passed
- Reviewer reason: the three invariances and the addition counterexample were
  verified; repeated-index behavior was judged load-bearing
- Verification kind: `numeric`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The item came from the `[6,7,8,9]` worked-example seed, but it does much more
than ask for the example's recorded output.

### Approximate assessment

- Key correctness: 10/10
- Source connection: 9/10
- Construct alignment: 9/10
- Transfer value: 9/10
- Difficulty calibration: 8/10
- Distractor quality: 9/10
- Worked-solution precision: 7/10
- Overall question quality: 8.7/10
- Overall delivered package after the explanation flaw: 8.3/10

### Why the question is genuinely good

The learner must reason about the set of values generated by XOR triplets, not
merely trace another small instance:

- permutation preserves the available index/value multisets;
- XORing every element with the same constant translates every three-element
  XOR output by that constant because it occurs an odd number of times;
- doubling shifts every output left by one bit, preserving equality and
  inequality when there is no wrap-around; and
- ordinary addition can introduce carries, so it has no corresponding
  XOR-output translation.

The options are close on the surface—especially `x XOR 5` versus ordinary
`x + 5`—but separate under the algebra the note is about. This is a legitimate
false-symmetry question.

Unlike Q-005, replacing XOR with an unrelated operation destroys the
invariance arguments. The source operation is load-bearing.

### Correctness verification

The specific claims are correct:

- For a permutation, every triple of indices in the permuted array corresponds
  to the same multiset of values in the original array. XOR is commutative, so
  the reachable value set is unchanged.
- For `T(x) = x XOR 5`,
  `T(a) XOR T(b) XOR T(c) = (a XOR b XOR c) XOR 5`.
  The output set is translated by an XOR constant, a bijection.
- For `T(x) = 2x` with nonnegative integers and no overflow,
  `T(a) XOR T(b) XOR T(c) = 2(a XOR b XOR c)`.
  Left shift is injective, so distinct output counts are preserved.
- Ordinary `x + 5` does not commute with XOR because carries couple bit
  positions. The supplied array is a valid counterexample: its count differs
  after the transformation.

The question's singular “not guaranteed” is therefore valid.

### Worked-solution lemma defect

The explanation says:

> XOR is linear over the GF(2) bits, so bit-linear maps only relabel values
> bijectively.

That statement is false as written:

- a linear map over GF(2) need not be injective or bijective; projection and
  the zero map are immediate counterexamples; and
- `x -> x XOR 5` is an **affine translation**, not a linear map, because it
  does not map zero to zero.

The introductory screenshot summary similarly calls both XOR-by-constant and
doubling “bit-linear.” The answer remains correct because the two specific
maps have the required cardinality-preserving properties:

- XOR-by-constant is a bijective affine translation of the triplet-output set;
  and
- doubling is an injective left shift under the stated no-wrap condition.

This is exactly the kind of false intermediate generalization the post-v12
per-lemma review was supposed to catch. It should be repaired locally without
regenerating the item.

### Suggested local wording repair

Replace the broad lemma with:

> Each preserving operation induces an injective relabeling of the complete
> triplet-output set: permutation leaves the set unchanged, XOR-by-5 translates
> every output by XOR 5, and doubling left-shifts every output. Ordinary
> addition has no such relation because of carries.

This is both correct and easier to understand than invoking “bit-linear maps”
in general.

### Role of repeated indices

Repeated indices make every original value reachable through
`x XOR x XOR x = x`, which connects the transformed example to the source.
However, the universal invariance proofs for permutation, constant XOR, and
doubling primarily rely on applying the same transformation to every selected
triple.

The reviewer says the counterexample “relies on repeated-index singles.” That
is stronger than necessary as an architectural claim. Repeated indices are
part of the problem definition and help explain the reachable set, but the
core transfer skill here is invariance of the full XOR-triplet output set.
The accepted target skill should reflect that more directly.

### Calibration

Rung 3 is appropriate: the learner must test four transformations and identify
a false algebraic analogy. The item is substantially more conceptual than a
routine enumeration.

A 0.75 mastery weight is plausible but slightly aggressive without a learner
record and given that the note itself does not teach GF(2) language. Around
0.65–0.7 would be safer while retaining strong evidence that the learner can
reason about XOR triplets.

### Metadata and verifier issues

- `domain: physics` is objectively wrong; this is a DSA/bit-manipulation item.
- `source_name: DSA/Bit manipulation (1 notes)` should retain the exact note
  title for a single source.
- The verification script uses only standard-library
  `itertools.combinations_with_replacement`, yet verification is again blocked
  by the global SymPy availability requirement.
- The stored author/delivered representation contains both
  `correct_indices` and `answer_index` with different apparent index
  conventions. The app displayed the shuffled answer correctly, but this
  field contract should remain under observation to prevent downstream
  analytics errors.

### Post-v12 behavior audit

**What worked**

- Genuinely creative transfer from a thin worked-example note.
- XOR algebra is load-bearing.
- Correct key and strong false-symmetry distractors.
- Appropriate rung and role.
- Counterexample verifies the non-invariance rather than merely asserting it.
- Clear learner-facing stem and option wording.

**What could improve**

- Repair the false general lemma in the explanation.
- Narrow the target skill from repeated-index reachability to output-set
  invariance under transformations.
- Correct the physics domain and grouped source label.
- Slightly temper mastery weight without learner history.
- Fix numeric verifier routing.

### Architecture evidence contributed

- Positive evidence that thin source notes can support creative, meaningful
  transfer when the source operation remains indispensable.
- Another example-derived seed that becomes a real invariant question rather
  than a routine instance.
- A direct post-v12 recurrence of the Q-020 failure class: correct key, false
  intermediate lemma.
- Demonstrates why “worked solution is correct” must include quantifier and
  scope checking for general statements, not just recomputing the final key.
- Adds another strong wrong-domain example and another standard-library script
  blocked behind SymPy.

### Bounded correction direction

- Keep the stem, options, key, and counterexample.
- Rewrite only the two overbroad “bit-linear” sentences.
- In per-lemma review, flag universal claims containing words such as “all,”
  “only,” or an unrestricted class of maps unless injectivity/surjectivity
  assumptions are present.
- Prefer direct transformation equations over unnecessary abstract
  terminology when the source is introductory.
- Correct domain/provenance plumbing and verifier capability detection.

## Q-009 — Connector round trips under a rotary-turn budget

**Date:** 24 Jul 2026

**Decision:** **Reject as coaxial-cable mastery evidence.** It is a valid small
running-total exercise, but the stem explicitly supplies every connector's
locking style, eliminating the source skill the metadata claims to assess.

### Live learner and source context

- Exact source: `Computer Networks/Coaxial cables.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The source table teaches:

- BNC / Bayonet Neill-Concelman: twist-lock;
- F-Type: threaded / screw-on;
- N-Type: threaded;
- SMA: threaded; and
- TNC / Threaded Neill-Concelman: threaded.

It also teaches cable structure, shielding, transmission properties, uses, and
selection trade-offs. The delivered question attempts to use the connector
locking-style row.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: coaxial connector locking-style discrimination under a rotation
  budget
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 2
- Mastery weight: 0.6
- Blind confidence: 0.82
- Blind issue: “Requires domain knowledge to classify F/N/SMA as threaded vs
  bayonet”
- All reviewer gates: passed
- Reviewer reason: F/N being threaded is load-bearing because their names do
  not reveal it
- Verification kind: `numeric`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The non-empty blind issue appears to have triggered the implemented cap:
author rung 4 was delivered as rung 2 with weight 0.6. The cap therefore works
mechanically. The semantic judgment feeding it is wrong, and the cap is far
too weak for complete construct bypass.

### Approximate assessment

- Arithmetic correctness: 10/10
- Literal source grounding: 8/10
- Coaxial-connector construct alignment: 2/10
- Generic tally/budget value: 6/10
- Learning value for the source note: 2.5/10
- Difficulty calibration: 4/10
- Explanation correctness: 8/10
- Overall as coaxial-cable practice: 2.5/10

### The decisive defect is visible in the stem

The delivered list is:

- Bayonet Neill-Concelman **(bayonet)**;
- F-Connector **(threaded)**;
- N-Connector **(threaded)**;
- SubMiniature Version-A **(threaded)**; and
- Threaded Neill-Concelman **(threaded)**.

Consequently, the learner does not need the source table, connector names, or
networking knowledge. The remaining procedure is:

1. use the supplied per-way turn count for each supplied category;
2. double it for a round trip;
3. add in order; and
4. stop when the next item exceeds the supplied cap.

The connectors can be renamed A through E and their parenthetical categories
kept; the solution is unchanged. This is complete construct bypass.

### Validator contradiction

The delivered validation says:

> Requires domain knowledge to classify F/N/SMA as threaded vs bayonet.

The reviewer then says:

> F/N being threaded (names don't reveal it) is load-bearing source recall.

Both claims contradict the exact stem presented to the blind solver and
learner. The category is not merely inferable from a name; it is explicitly
written after every connector.

The metadata fields repeat the same false premise:

- `where_used` says the learner must classify the connectors;
- `why_necessary` says connector-style judgment is load-bearing; and
- `decisive_insight` foregrounds remembering which family is threaded.

This is an objective cross-field consistency failure, not a subjective
pedagogical preference.

### Explanation issue

The solution begins:

> First classify each family by locking style from its full name.

That is also misleading. The learner does not classify from the names; the
stem supplies the classifications parenthetically. Moreover, names such as
`F-Connector`, `N-Connector`, and `SubMiniature Version-A` do not independently
encode “threaded.”

The arithmetic that follows is correct. A local explanation for the delivered
question should simply say “Use the supplied locking-style labels.” That
repair would make the explanation honest but would not restore source
alignment.

### New givens versus destructive scaffolding

The invented turn counts and rotation budget are acceptable new conditions.
They could create a useful application if the learner first had to retrieve or
infer each connector's locking style from the note.

The problem is not that the stem adds data. It adds the **answers to the
source-dependent classification step**. This distinction should be explicit:

- providing operational costs and a budget enables transfer;
- providing the target fact itself can erase the construct.

### A stronger version with minimal change

Remove only the parenthetical locking-style labels:

> ... in order—Bayonet Neill-Concelman, F-Connector, N-Connector,
> SubMiniature Version-A, Threaded Neill-Concelman ...

Then the learner must use the source table to map the five names to the two
turn-cost classes before applying the budget. To avoid relying on the two
self-revealing full names alone, retain F, N, and SMA early enough that their
classification affects the stopping point.

An even more source-rich version could ask which connector order maximizes the
number completed under a budget, or combine locking style with one stated
application constraint. But the local deletion above is sufficient; no full
regeneration is necessary.

### Rung and mastery calibration

For the delivered stem, even rung 2 is generous. It is a one-dimensional
running-total exercise with all categories supplied. It should carry zero
coaxial mastery weight.

After removing the labels, rung 2 and a moderate weight would be reasonable:
the task would require connector classification plus a simple capacity
calculation. It still would not assess shielding, signal properties, or cable
selection.

### Post-v12 behavior audit

**What worked**

- Arithmetic, stopping condition, and keyed result are correct.
- Exact source table is cited.
- Distractors correspond to one-way versus round-trip and classification
  mistakes.
- The non-empty blind issue was consumed enough to reduce author rung 4 to
  delivered rung 2 and cap weight at 0.6.
- Domain and exact source title are correct.

**What failed**

- Blind issue and reviewer rationale contradict the delivered stem.
- `construct_gate` passes despite complete source-skill bypass.
- Structured `where_used` and `why_necessary` are not checked against the
  actual words of the stem.
- The rung/weight cap treats a questionable item as moderate evidence instead
  of distinguishing partial scaffolding from total giveaway.
- Numeric verification is again unavailable.

### Architecture evidence contributed

- First direct proof that post-v12 structured acceptance can faithfully consume
  an **incorrect** blind issue and still deliver a badly classified item.
- Demonstrates that consuming a field is insufficient unless the field is
  cross-checked against the actual stem.
- Shows a clean total-giveaway pattern: the stem contains parenthetical values
  for every member of the target classification.
- Supports separate outcomes for:
  - partial cueing,
  - retrieval supplied but application required, and
  - complete construct bypass.
- Provides an example where local deletion, not regeneration, restores the
  intended question.

### Bounded correction direction

- Before acceptance, ask whether every source-dependent classification named
  in `where_used` is already explicitly supplied in the stem.
- Add a deterministic or reviewer-level consistency check:
  `why_necessary` must identify a fact the learner actually has to derive,
  retrieve, or apply—not one shown parenthetically.
- When the target fact is fully supplied and the residual task is generic,
  set source mastery weight to zero rather than merely capping it at 0.6.
- Preserve the existing cap for genuine partial uncertainty.
- For this item, delete the five parenthetical style labels and re-review;
  leave the rest unchanged.
- Fix standard-library numeric verifier routing.

## Q-010 — Does the missing method body cause the override obligation?

**Date:** 24 Jul 2026

**Decision:** **Keep the concept, but repair the causal claim before treating
the item as reliable mastery evidence.** This is genuinely about abstract
versus concrete methods and is much better aligned than the generic OOP
arithmetic items. The defect is precision, not relevance.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored

The source explicitly teaches:

- abstract methods are declared without a body;
- their implementation must be supplied by a subclass or implementing class;
- concrete methods have a complete body; and
- concrete methods may be inherited without being overridden.

It therefore supports contrasting `render()` with `log()` and testing why a
concrete subclass must implement one but may inherit the other.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: `Abstraction: abstract vs concrete methods`
- Instructional purpose: `transfer`
- Pedagogical role: `foundation`
- Validated rung: 1
- Mastery weight: 0.6
- Blind confidence: 0.95
- Blind issue: none
- All reviewer gates: passed
- Verification kind: `none`
- Seed: `s2`, concept seed from “Key Features of Abstraction”
- Move: `causal-direction`

The metadata is mostly honest. The item really does require the source
distinction, and the target skill is not replaceable by generic arithmetic or
logic. The problem is that the generation move sharpens a descriptive
relationship into a stronger causal claim than the source establishes.

### Approximate assessment

- Literal source grounding: 9/10
- Construct alignment: 9/10
- Conceptual usefulness: 7.5/10
- Wording clarity: 8/10
- Language-semantic precision: 5/10
- Difficulty calibration: 7/10
- Explanation reliability: 5.5/10
- Overall as delivered: 6.5/10
- Overall after a small wording repair: 8/10

### What is good

This is not merely an instance trace. It directly tests the distinction the
note is teaching:

- a bodyless/abstract operation is an obligation left to concrete subclasses;
- a concrete operation already has inherited behavior; and
- optional overriding is different from required implementation.

The contrast with `log()` is useful rather than decorative. It isolates the
relevant difference while keeping the stem self-contained. The distractors
also represent recognizable misconceptions: reversed explanation,
cause/effect collapse, and an irrelevant comparison with the concrete method.

The item is therefore genuinely connected to the learner's abstraction note.
It should not be skipped merely because it is a foundation question.

### The causal conclusion is stronger than the evidence

The source says that abstract methods have no body and that subclasses must
provide the implementation. It does **not** explicitly establish the
metaphysical or language-design claim:

> The missing body is the cause; the override obligation is its effect.

That phrasing is pedagogically plausible in a simplified Java-style model, but
it is not a language-independent truth about OOP. Normally, an *abstract
declaration* or equivalent language rule establishes the contract. The lack
of an ordinary body and the obligation on a concrete subclass are both
consequences of that declaration/rule.

This matters especially because the note mixes Java terminology with C++
examples. In C++, purity is designated by the pure-specifier; “has no body”
is not by itself a complete definition of the mechanism. The delivered stem
tries to avoid a named language by saying “In an OOP language,” but then the
worked solution universalizes its simplified semantics:

> A method is abstract by virtue of having no implementation.

The stem's observed facts alone also do not prove which fact is causally
prior. They show a reliable relationship. To ask causal direction fairly, the
language rule must be stated or the answer should refer to the abstract
declaration rather than raw absence.

### Bounded repair

Keep the setup, contrast, and misconception, but change the question from
“which fact causes the other?” to “which language rule explains both facts?”
For example:

> `render()` is declared abstract, while `log()` is concrete. Which statement
> correctly explains the consequence for a concrete subclass?

The key can then say:

> Declaring `render()` abstract leaves no inherited concrete implementation,
> so a concrete subclass must provide one; `log()` already has inheritable
> behavior and need not be overridden.

This preserves everything useful:

- abstract versus concrete remains load-bearing;
- the student's reversed intuition can remain a distractor;
- no advanced language edge case is required; and
- the explanation becomes faithful to both the source and ordinary
  language-specific semantics.

If the author wants to retain a causal-direction question, the stem should
explicitly define the hypothetical language rule:

> In this language, any method declared `abstract` has no ordinary body, and
> a class is concrete only after all such methods are implemented.

Then the answer should identify the `abstract` declaration as the common
source of both consequences, not claim that textual body absence alone
creates the rule.

### Post-v12 behavior audit

**What worked**

- Exact source fact and target skill are load-bearing.
- The source label, domain, rung, and pedagogical role are appropriate.
- The item tests a real misconception rather than generic arithmetic.
- The stem is self-contained without giving away the distinction.
- The optionless solver and reviewer agree on the intended key.

**What could improve**

- The `causal-direction` move should not manufacture causality from a source
  that states only co-occurring properties and obligations.
- Fidelity review should distinguish “the source states A and B” from “the
  source states A causes B.”
- Worked-solution review should catch language-universal formulations such as
  “a method is abstract by virtue of having no implementation.”
- The note's Java/C++ mixture should prompt language-neutral wording or an
  explicit language model.
- Until repaired, mastery weight should be reduced because the intended key is
  defensible only under an unstated simplified semantics.

### Architecture evidence contributed

- First post-v12 example where the target construct is excellent but the
  selected reasoning move overstates the source.
- Shows that source-faithful facts do not automatically make a generated
  causal relation source-faithful.
- Adds a needed distinction between:
  - descriptive co-occurrence;
  - logical implication under an explicit rule; and
  - causal or definitional priority.
- Demonstrates that a high-confidence blind solve can confirm the intended
  classroom answer without validating the language-semantic generalization.

### Bounded correction direction

- For `causal-direction`, require the source or an explicit stem rule to state
  the direction; otherwise reframe as contrast, consequence, or common cause.
- Ask the reviewer: “Does the source support the arrow, or only both endpoint
  facts?”
- Treat words such as `because`, `forces`, `precisely what`, and `by virtue of`
  as claims requiring directional evidence.
- Prefer “declared abstract” over “has no body” when explaining why a concrete
  subclass must implement a method.
- Apply a local stem/key/solution rewrite; no new generation architecture or
  extra model call is needed for this item.

## Q-011 — Counting concrete classes in a branched pure-virtual hierarchy

**Date:** 24 Jul 2026

**Decision:** **Keep.** This is a strong, source-aligned application question
and a useful remedial near-transfer for this learner.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored
- Conversation-level history: the learner previously missed the closely
  related `Media → A → B → C → D` pure-virtual-chain question, then answered
  this branched `Widget` hierarchy correctly

The source explicitly teaches:

- an abstract class cannot be instantiated directly;
- abstract methods must eventually be implemented by a concrete subclass;
- an abstract subclass may leave inherited abstract methods unimplemented;
- a concrete subclass may inherit implementations supplied by an intermediate
  base class; and
- a single remaining unimplemented abstract method keeps the class abstract.

The question applies all of these points rather than merely repeating their
definitions.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: pure virtual methods and instantiability
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 2
- Mastery weight: 0.82
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Seed: `s5`
- Move: `limiting-case`
- Verification kind: `sympy`
- Verification verdict: `unsupported`
- Verification detail: Python with SymPy unavailable

The metadata is substantially accurate. Rung 2 is appropriate: the task
requires several small inheritance-state updates but no difficult
representation change or language edge case.

### Approximate assessment

- Source grounding: 9.5/10
- Construct alignment: 9.5/10
- Correctness: 10/10
- Learning value for this learner: 9/10
- Difficulty calibration: 8.5/10
- Explanation quality: 9/10
- Novelty in isolation: 8/10
- Overall: 8.5/10

### Why the source skill is genuinely load-bearing

The stem states the rule that a class becomes concrete only after every pure
virtual method has an implementation. That does supply the retrieval fact,
but it does not erase the application.

The learner must still:

1. track three separate method obligations;
2. distinguish direct overrides from inherited overrides;
3. propagate `Panel`'s implementations into `Button`;
4. recognize that implementing only some methods is insufficient; and
5. evaluate a branch (`Icon`) independently from the `Panel → Button` chain.

Renaming the methods or classes would not change the solution, but replacing
the abstract-method contract with an unrelated topic would. This is legitimate
application of the note's mechanism, not generic counting disguised with OOP
nouns.

### Repetition versus useful near-transfer

The item is structurally related to the earlier question in which four pure
virtual methods were implemented one at a time down a single inheritance
chain. That similarity is not automatically a defect here.

The earlier response exposed a real misconception: the learner counted a
partially implemented subclass as concrete or failed to propagate the full
set of inherited obligations correctly. This question tests the same rule
again with meaningful changes:

- three obligations instead of four;
- a branch as well as a chain;
- an intermediate class implementing two methods;
- a descendant completing the inherited contract; and
- the direction of the count reversed from “cannot be instantiated” to “can
  be instantiated.”

That is a good remedial progression. It would become undesirable only if
several more questions repeated the same implemented-method ledger without
adding a new misconception, hierarchy shape, or design consequence.

### Explanation quality

The worked solution is concise and reliable. Its 0/3, 2/3, 3/3, and 1/3
ledger exposes exactly where each class stands and makes inherited overrides
visible. The opening sentence also states the decisive rule without the
overbroad causal language seen in Q-010.

One minor wording improvement would be to say “provides a final overrider for
all inherited pure virtual functions” in strict C++ terminology. That level
of precision is unnecessary for the learner's current note, however, and the
existing explanation is pedagogically clearer.

### Small caveats

- `mastery_weight: 0.82` is defensible because this is direct construct
  evidence, although repeated variants of the same ledger should not each
  contribute independent full-strength evidence.
- The stem again equates pure virtual methods with “no bodies.” That matches
  the source's simplified model and is not used to create the causal error
  from Q-010, so it does not damage this item.
- The verifier script imports only `re` and uses ordinary set operations, yet
  it is routed through `kind: sympy` and blocked by the global SymPy
  requirement. This is another verifier-capability classification defect, not
  a question defect.

### Post-v12 behavior audit

**What worked**

- Exact abstraction mechanism remains necessary after self-containment.
- The capability check correctly allows application level: this is more than
  evaluating one trivial call or doing generic arithmetic.
- Rung, role, domain, source, key, and explanation are aligned.
- The hierarchy produces meaningful near-transfer from a previously missed
  concept.
- No unsupported external language rule determines the answer.

**What could improve**

- Learner history should identify this as targeted reinforcement rather than
  entirely novel evidence.
- Evidence aggregation should reduce correlation between near-duplicate skill
  probes.
- Standard-library verification should not require the SymPy environment.

### Architecture evidence contributed

- Positive evidence that supplying a central rule for self-containment can
  preserve construct validity when the learner must still propagate it
  through a nontrivial structure.
- Demonstrates a good use of near-transfer after an observed misconception.
- Suggests that novelty review should consider pedagogical purpose: deliberate
  remediation is different from accidental repetition.
- Adds another standard-library verification script incorrectly blocked by
  the SymPy capability gate.

### Bounded correction direction

- Keep the item unchanged.
- Tag it as reinforcement of the “all inherited abstract obligations must be
  satisfied” misconception if prior-attempt history is available.
- Correlate its mastery evidence with closely related hierarchy-ledger items
  rather than treating each as fully independent proof.
- Stop generating the same pattern after the learner answers one or two
  varied follow-ups correctly; then move to design consequences, interface
  evolution, or diagnosing a concrete/abstract compilation failure.
- Route this verifier through a generic Python/standard-library executor.

## Q-012 — Instantiating a subclass with one pure virtual left unimplemented

**Date:** 24 Jul 2026

**Decision:** **Good item in isolation; defer or reject in the current
sequence.** It immediately repeats the exact decisive rule already demonstrated
in Q-011, in an easier form, yet passes novelty review and is assigned a higher
rung.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored
- Immediate session evidence: the learner answered Q-011 correctly; that item
  already required tracking the same “one pure virtual left means abstract”
  rule through a more complex branched hierarchy

The source supports the item directly: a concrete implementing class must
provide all inherited abstract methods, while an abstract subclass may leave
some unimplemented.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: interfaces as contracts of abstract methods
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 3
- Mastery weight: 0.6
- Blind confidence: 0.97
- Blind issue: none
- Cue visibility: `low`
- Novelty gate: passed
- Verification kind: `none`
- Moves: `hidden-assumption`, `consistency-check`

The key and explanation are correct, but the rung, cue visibility, target skill,
and novelty judgment are all questionable.

### Approximate assessment

- Correctness: 10/10
- Source grounding: 9/10
- Construct alignment in isolation: 9/10
- Wording and distractors: 8/10
- Difficulty calibration: 4/10
- Novelty in the current session: 2.5/10
- Learning value in isolation: 8/10
- Incremental learning value after Q-011: 3.5/10
- Overall in isolation: 8/10
- Overall in this sequence: 4.5/10

### Why it is a good standalone foundation item

The learner must recognize that:

- implementing two of three pure virtual functions is insufficient;
- the derived class therefore remains abstract;
- a base pointer does not make construction of an abstract derived object
  legal; and
- the failure occurs when attempting instantiation, not only if the missing
  method is later called.

The three wrong choices encode distinct novice models: phantom default
implementation, silent omission, and delayed runtime failure. This is a useful
diagnostic question for someone who has just learned abstract classes and
interface-style contracts.

### Why it is weak immediately after Q-011

Q-011 already required the learner to track three pure virtual methods across
four classes, including inherited implementations and an incomplete branch.
The learner answered that richer question correctly.

Q-012 then asks only whether a class that implements two of the same three
obligations remains abstract. It does not introduce:

- a new hierarchy behavior;
- a new edge case;
- a design trade-off;
- a different representation;
- an interface-evolution consequence; or
- a misconception not already resolved by Q-011.

It is therefore not useful remedial simplification: remediation was no longer
needed after the stronger item was answered correctly. It would have been a
reasonable **precursor** to Q-011 or a delayed retention probe, but not the next
question.

### Metadata problems

`validated_rung: 3` is clearly excessive. The decisive fact is almost stated
verbatim:

- three pure virtuals exist;
- two are implemented;
- one is explicitly described as untouched.

This is rung 1 or low rung 2. Cue visibility is high, not low.

The target skill is listed as “Distinguishing interfaces from abstract
classes,” but no such comparison occurs. `Storage` is simply a C++ abstract
class with pure virtual functions. The actual skill is:

> Determining whether a derived class remains abstract when an inherited pure
> virtual function lacks an override.

The `novelty_gate` also appears item-local. It passes despite Q-011 being an
immediately preceding, strictly richer probe of the same rule.

### Explanation quality

The explanation is accurate and appropriately distinguishes compile-time
failure from runtime behavior. One sentence is unnecessarily absolute:

> A pure virtual left unoverridden has no inheritable body.

For this stem, the functions are explicitly stated to have no bodies, so the
sentence is harmless. The more general and precise reason is that the class
has no final overrider satisfying the pure virtual obligation, regardless of
whether a pure virtual function has a separately provided definition.

That is a small terminology refinement, not a reason to reject the standalone
item.

### Post-v12 behavior audit

**What worked**

- Correct, fair, self-contained standalone question.
- Source mechanism is genuinely necessary.
- Distractors represent distinct novice failure models.
- Explanation correctly locates failure at instantiation/compile time.

**What failed**

- Cross-question novelty and learner-state adaptation.
- Difficulty and cue-visibility calibration.
- Target-skill labeling.
- Evidence correlation: another 0.6 is assigned to a rule just tested more
  strongly.

### Architecture evidence contributed

- Direct proof that the current novelty gate does not adequately compare a
  candidate against the delivered session sequence.
- Shows why question quality and scheduling quality must be assessed
  separately.
- Demonstrates an order-sensitive judgment: Q-012 before Q-011 is a sensible
  progression; Q-012 immediately after a correct Q-011 is regression.
- Supports semantic skill-state tracking at the misconception/rule level,
  rather than only note-level scheduling.

### Bounded correction direction

- Keep this item in the bank as a foundation diagnostic or delayed retention
  probe.
- Do not deliver it immediately after a correct Q-011.
- If Q-011 were answered incorrectly, Q-012 could be selected as a simpler
  remedial item before retrying a branched hierarchy.
- Compare candidate `decisive_insight` and `target_skill` against recent
  delivered items, not only against other candidates in its author chunk.
- After a correct richer probe, require the next same-note item to add a new
  misconception, context, or consequence.
- Reclassify as rung 1–2, high cue visibility, and abstract-class
  instantiability—not interface-versus-abstract-class distinction.
- Give it little or no *additional* mastery weight when delivered adjacent to
  Q-011.

## Q-013 — Evolving a shipped Java interface with a default method

**Date:** 24 Jul 2026

**Decision:** **Keep with one precision edit.** This is a strong application of
the source's default-method/backward-compatibility section and advances to a
new concept after the repetitive Q-012.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored
- Immediate sequence: follows two questions about incomplete pure-virtual
  contracts, but now tests interface evolution rather than repeating
  instantiability

The source explicitly says Java 8 default methods were introduced so a new
method can be added to an interface without breaking existing implementing
classes. It also contrasts:

- abstract interface methods with no implementation;
- default methods carrying an implementation; and
- static methods belonging to the interface rather than an instance.

Those facts are all used meaningfully.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: interfaces as contracts; default methods and backward compatibility
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 4
- Mastery weight: 0.7
- Blind confidence: 0.97
- Blind issue: none
- Cue visibility: `low`
- Novelty gate: passed
- Verification kind: `none`
- Moves: `edge-case`, `approximation-breakdown`
- Bridge: true

The target skill is recorded as “Distinguishing interfaces from abstract
classes.” That is adjacent, but too broad. The actual skill is using Java
default methods for backward-compatible interface evolution.

### Approximate assessment

- Source grounding: 10/10
- Construct alignment: 9.5/10
- Scenario usefulness: 9/10
- Distractor quality: 8.5/10
- Core keyed conclusion: 9/10
- Binary-compatibility precision: 7/10
- Difficulty calibration: 6.5/10
- Overall as delivered: 8.5/10
- Overall after one sentence is tightened: 9/10

### Why this is a good question

The problem turns the note's motivation for default methods into a realistic
library-evolution decision:

1. version 1 publishes an interface;
2. a downstream implementation is compiled independently;
3. version 2 needs a new operation;
4. the downstream implementation cannot be edited; and
5. the new operation needs behavior that old implementers can inherit.

This is better than asking “What is a default method?” The learner has to
compare four mechanisms by what happens to an existing implementation.

The distractors test distinct misconceptions:

- assuming an abstract method automatically has an empty body;
- treating an interface static method as inherited instance behavior; and
- assuming conversion from interface to abstract class preserves an existing
  `implements` relationship and binary.

The source mechanism is indispensable, and the scenario cannot be reduced to
generic arithmetic or superficial OOP vocabulary.

### Binary-compatibility wording caveat

The stem emphasizes that `PdfReport` is an already-shipped binary that cannot
be recompiled. That introduces a technical distinction the explanation
currently flattens.

Adding an abstract method to an interface does not necessarily prevent an old
implementing class from loading or continuing to execute its old methods.
The decisive failure occurs when code tries to invoke the newly added method
on an old implementation that has no implementation for it. A default method
provides behavior for that call.

The intended answer remains the correct design for the scenario, but the
requirement should state this explicitly:

> The new library must be able to call `summary()` successfully on both future
> report classes and the already-shipped `PdfReport`.

Then the default method is uniquely required. Without that sentence, “must
keep running” could be read weakly as “the old binary must still load and its
old `render()` calls must work,” which does not fully specify what happens to
the new operation.

The explanation should likewise replace:

> it no longer fulfils the contract and breaks

with:

> it supplies no implementation for `summary()`; invoking that new operation
> on the old binary cannot succeed, while a default method supplies inherited
> behavior.

This is a bounded precision repair, not a change to the question's concept.

### Difficulty and evidence calibration

Rung 4 is too high. The source states the backward-compatibility purpose of
default methods almost verbatim, and the correct option names the feature
directly. The scenario requires application and comparison, so rung 2 or low
rung 3 is reasonable.

Cue visibility is medium rather than low: the phrase “already-shipped binary”
does require interpretation, but “default method with a body” appears plainly
among the options. A mastery weight of 0.7 is acceptable after the wording
repair because this probes a new note section, though it should not inherit
the inflated rung.

### Sequence quality

Unlike Q-012, this is not another implementation-ledger question. It moves
from satisfying an existing abstract contract to evolving that contract
without breaking old implementations. That is a productive progression:

> abstract obligation → inherited/default implementation → API compatibility

It should remain in the sequence.

### Post-v12 behavior audit

**What worked**

- Strong source-dependent application.
- New concept relative to the immediately preceding questions.
- Realistic scenario and distinct distractors.
- Domain, source, pedagogical role, and keyed design are aligned.
- Default-method motivation from the note remains load-bearing.

**What could improve**

- Make successful invocation of `summary()` on the old binary explicit.
- Distinguish source compatibility, binary loading, and behavior of the newly
  added operation in the explanation.
- Lower the rung and raise cue visibility.
- Narrow the target skill to backward-compatible interface evolution.

### Architecture evidence contributed

- Positive evidence that the engine can progress within one note instead of
  endlessly restating the same abstract-method rule.
- Shows a good supporting fact becoming a practical design question.
- Also shows that introducing deployment/binary language requires the
  reviewer to verify the stronger technical semantics that wording implies.
- Supports a review question: “What exact behavior must remain compatible:
  loading, recompilation, existing calls, or the newly added call?”

### Bounded correction direction

- Add one clause requiring `summary()` to work on the old `PdfReport`
  instance.
- Repair the abstract-method distractor explanation to identify invocation of
  the new method as the decisive failure.
- Keep the scenario, options, key, and default-method explanation.
- Reclassify as rung 2–3 with medium cue visibility.
- Rename the target skill to “Using Java default methods for
  backward-compatible interface evolution.”
- When prompts mention binaries or already-compiled clients, require the
  reviewer to distinguish source compatibility from binary and behavioral
  compatibility.

## Q-014 — Completing inherited pure virtuals while declaring a new one

**Date:** 24 Jul 2026

**Decision:** **Keep, but discount for correlated repetition and lower its
difficulty/evidence calibration.** It adds a real conceptual twist beyond
Q-011/Q-012, although most of the procedure is the same pending-method ledger.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored
- Recent sequence: the learner has already answered multiple questions about
  pure-virtual obligations, including the richer Q-011 correctly

The source supports both parts of the item:

- an abstract class remains non-instantiable while any abstract method lacks
  an implementation; and
- an abstract subclass can inherit from another abstract class, implement some
  inherited abstract methods, or remain abstract with outstanding methods.

The stem then adds a self-contained, legitimate extension: the intermediate
subclass introduces a new pure virtual after satisfying the parent's two.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: abstract classes and pure virtual functions
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 3
- Mastery weight: 0.75
- Blind confidence: 0.98
- Blind issue: none
- Cue visibility: `low`
- Novelty gate: passed
- Verification kind: `sympy`
- Verification verdict: `unsupported`
- Verification script: ordinary Python sets, counting, and `re`; no SymPy use
- Moves: `capacity-limit`, `limiting-case`

### Approximate assessment

- Correctness: 10/10
- Source grounding: 9/10
- Construct alignment: 9/10
- New conceptual content: 7.5/10
- Sequence novelty: 6/10
- Difficulty calibration: 5.5/10
- Explanation quality: 9/10
- Overall: 7.5/10

### What the question adds

This is not identical to Q-012. The tempting mistake is no longer merely “two
of three inherited methods are insufficient.” `TempSensor` implements **all**
of `Sensor`'s obligations, which could make a learner prematurely label it
concrete. It then creates a new obligation of its own.

The learner must therefore maintain a changing pending set:

1. the base introduces two obligations;
2. the intermediate class removes both inherited obligations;
3. the same intermediate class adds a new obligation; and
4. the leaf removes that final obligation.

That teaches a useful rule:

> Abstractness depends on the complete current contract, not merely on whether
> the parent class's contract has been satisfied.

This is a meaningful extension and deserves to remain in the bank.

### Why its evidence should still be discounted

The core procedure—track unimplemented pure virtuals down an inheritance
chain—has already appeared several times in the session. The novel step is
only the intermediate addition of `toCelsius()`.

Consequently:

- it should not contribute another independent 0.75 mastery weight;
- it should be tagged as a related extension of the same misconception family;
- future questions should now leave the ledger format behind; and
- novelty should be credited only for the “new obligation introduced by a
  subclass” subskill.

This is different from Q-012, which added no new rule at all. Q-014 earns its
place, but it should probably close this cluster.

### Difficulty calibration

Rung 3 and `cue_visibility: low` are too generous. The first sentence states
the governing rule, and each class description explicitly identifies which
methods are pure and which receive bodies. The only hidden step is carrying
the pending set through the chain.

Rung 2 with medium-to-high cue visibility is more credible. The explanation's
set-ledger framing is excellent and should be retained.

### Metadata and verifier issues

The target skill “Implementing all abstract methods of an interface contract”
is close but imprecise. This is a C++ abstract-class hierarchy, and the new
skill is cumulative contract tracking when a subclass introduces additional
pure virtuals.

The verifier is another ordinary Python program mislabeled `sympy`. It uses
sets, a count, and `re`, yet is rejected because the generic path requires
SymPy. This strengthens the existing verifier-routing evidence.

### Post-v12 behavior audit

**What worked**

- Correct and source-dependent.
- Adds a genuine misconception beyond the immediately simpler duplicate.
- Clear stem, reliable ledger explanation, and honest distractors.
- Correct domain, source, role, and broad topic.

**What could improve**

- Lower rung and raise cue visibility.
- Discount mastery evidence shared with Q-011/Q-012.
- Narrow the target skill to cumulative pure-virtual obligations.
- Stop this question family after the new twist is demonstrated correctly.
- Route standard-library verification without SymPy.

### Architecture evidence contributed

- Useful middle case between true novelty and exact repetition.
- Shows that novelty should be decomposed by subskill: the ledger is repeated,
  but “a subclass adds a new abstract obligation” is new.
- Supports misconception-family evidence rather than binary
  novel/not-novel labels.
- Adds another proof that verifier kind is inferred too broadly.

### Bounded correction direction

- Keep the item and solution.
- Reclassify as rung 2 with medium/high cue visibility.
- Reduce incremental mastery weight because recent questions already establish
  the base ledger skill.
- Credit only the new subskill: satisfying inherited obligations does not stop
  a subclass from declaring new abstract obligations.
- After this item, diversify to object design, default-method conflict,
  substitutability, or API-evolution consequences.
- Route its set-based verification through generic Python.

## Q-015 — Adding `exportPdf()` to an interface with sealed implementers

**Date:** 24 Jul 2026

**Decision:** **Keep as the canonical default-method evolution question, but
do not deliver it in addition to Q-013.** It is the cleaner formulation of the
same skill and should replace, not supplement, that item.

### Live learner and source context

- Exact source: `Object Oriented Programming/Abstraction.md`
- Persisted learner record for this exact note: not yet present
- Elapsed response time: deliberately ignored
- Immediate learner evidence: Q-013 already tested the same Java
  default-method compatibility rule and was answered correctly

The source directly states that default methods let interfaces gain new
functionality without breaking existing implementations. This question uses
that fact exactly as intended.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: evolving an interface safely
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 2
- Mastery weight: 0.6
- Blind confidence: 0.9
- Blind issue: condition (ii) is “best read” as existing classes retaining
  their own behavior
- Cue visibility: `low`
- Novelty gate: passed
- Verification kind: `none`
- Seed: `s6`
- Move: `edge-case`

Q-013 uses the same note, seed `s6`, interface name `Report`, default-method
mechanism, principal distractors, and edge-case move. Passing novelty for both
is therefore a clear cross-item failure rather than a subtle similarity
judgment.

### Approximate assessment

- Correctness: 10/10
- Source grounding: 10/10
- Construct alignment: 10/10
- Requirement precision: 9.5/10
- Distractor quality: 8.5/10
- Difficulty calibration: 7.5/10
- Standalone learning value: 9/10
- Incremental value after Q-013: 2/10
- Overall standalone: 9/10
- Overall as an additional delivered question: 3/10

### Why this is the better of the two versions

Q-013 refers to an already-shipped binary that must “keep running,” which
leaves a small ambiguity between:

- continuing to load;
- continuing to execute old methods; and
- successfully supporting the newly added method.

Q-015 makes the behavioral requirement explicit:

1. every `Report` value can invoke `exportPdf()`;
2. existing classes remain unchanged and already obtain a working
   implementation; and
3. implementations may override the behavior.

Those constraints uniquely and cleanly identify a default method with a body.
There is no need to rely on subtle binary-compatibility terminology.

It also tests the note well. The learner must distinguish:

- an abstract method, which adds an obligation;
- a default method, which contributes inherited instance behavior;
- a static interface method or separate abstract interface, which would not
  meet the instance-behavior requirement; and
- conversion to an abstract class, which changes the type relationship and
  requires edits.

### Why it should not follow Q-013

Changing `summary()` to `exportPdf()` and replacing “shipped binary” with “five
untouchable classes” does not create a new reasoning task. Both ask:

> How can Java add an overridable interface operation with inherited behavior
> without editing existing implementers?

The correct feature, failure modes, causal explanation, and source evidence
are the same. The learner already answered Q-013 correctly, so Q-015 provides
almost no additional evidence or teaching.

The system should consolidate these candidates before delivery. If both exist,
prefer Q-015 because its three explicit requirements make the key more
watertight.

### Metadata observations

Rung 2 is more credible than Q-013's rung 4. Cue visibility is still better
described as medium: the feature name appears in the options, and the three
requirements strongly constrain the answer.

The target skill remains overly broad as “Distinguishing interfaces from
abstract classes.” The specific skill is backward-compatible Java interface
evolution with default methods.

The blind issue is confused:

> “already have a working exportPdf()” is best read as classes retaining their
> own behavior

The classes did not previously have `exportPdf()`. Condition (ii) means they
must **inherit newly supplied default behavior** after the interface change.
This bad gloss does not alter the key, but it shows that the blind issue was
not semantically reconciled with the timeline.

### Post-v12 behavior audit

**What worked**

- Excellent standalone question and precise requirements.
- Correct source-dependent mechanism.
- Better compatibility wording than Q-013.
- Sensible rung and mastery weight in isolation.
- Distinct wrong mechanisms and clear explanation.

**What failed**

- Session-aware/cross-chunk novelty.
- Candidate consolidation despite identical seed, move, type name, source,
  feature, and decisive insight.
- Blind-issue interpretation of newly inherited versus pre-existing behavior.
- Correlated mastery evidence.

### Architecture evidence contributed

- Strongest duplicate-generation evidence in the post-v12 sample: the two
  items share explicit structured identifiers, not merely semantic similarity.
- Shows that novelty must compare across author chunks and the final assembled
  session.
- Demonstrates a useful replacement policy: when two items test the same rule,
  retain the one with the more explicit behavioral contract.
- Confirms that a good question can still be a bad delivery decision.

### Bounded correction direction

- Keep Q-015 in the bank and suppress Q-013 when both are candidates for one
  session.
- Alternatively, retain Q-013 only after applying Q-015's explicit “new method
  must work” requirement; do not retain both.
- Add near-duplicate checks using:
  - `seed_id`;
  - `move_keys`;
  - normalized `decisive_insight`;
  - normalized target API/type names;
  - source path; and
  - misconception/distractor families.
- Run deduplication after all author chunks are combined and again against the
  recent delivered-session history.
- Assign zero additional mastery evidence if an accidental duplicate reaches
  the learner.
- Correct the blind issue: the classes inherit new default behavior; they do
  not retain a pre-existing `exportPdf()` implementation.

## Q-016 — Which consequence belongs to encapsulation itself?

**Date:** 24 Jul 2026

**Decision:** **Keep as a useful diagnostic, but repair the guarantee language
before using it as strong mastery evidence.** The construct and distractors are
excellent for this learner; the key overstates what fixed method signatures
alone guarantee.

### Live learner and source context

- Exact source: `Object Oriented Programming/Encapsulation.md`
- Persisted learner skill: `0.0`
- Persisted observations: `6`
- Persisted interval: `1 day`
- Elapsed response time: deliberately ignored
- Learner response selected the inheritance/code-reuse distractor

The source explicitly distinguishes encapsulation from other OOP mechanisms.
Its “Flexibility and Maintenance” bullet says internal representation may be
changed without affecting external code as long as the public interface
remains the same.

Given the low persisted skill and observed confusion with inheritance, a
foundation-level principle-discrimination question is appropriate.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: encapsulation benefits versus other OOP principles
- Instructional purpose: `transfer`
- Pedagogical role: `foundation`
- Validated rung: 2
- Mastery weight: 0.7
- Blind confidence: 0.97
- Blind issue: none
- Cue visibility: `medium`
- All reviewer gates: passed
- Verification kind: `none`
- Seed: `s3`
- Move: `consistency-check`

The target skill, domain, role, and distractor rationales are well aligned.
Unlike several earlier examples, this is also correctly adapted to an actual
weak learner state.

### Approximate assessment

- Source fidelity: 9/10
- Construct alignment: 9.5/10
- Learner targeting: 9.5/10
- Distractor quality: 9/10
- Technical/modal precision: 5.5/10
- Difficulty calibration: 8/10
- Overall as delivered: 7/10
- Overall after a local wording repair: 9/10

### What works especially well

The question directly separates four commonly conflated claims:

- representation hiding and maintenance flexibility;
- implementation reuse through inheritance;
- dynamic dispatch through polymorphism; and
- an unrelated memory-layout claim.

The learner's selected answer is informative. It does not indicate inability
to trace arithmetic or syntax; it reveals that inheritance's code-reuse
benefit is being attributed to encapsulation. That is precisely the kind of
misclassification a foundation question should diagnose.

The stem's private fields, getters, validating setters, and fixed public
surface also keep the topic anchored in the exact note rather than merely
using an OOP label.

### The key overstates “allows” as “guarantees”

The note says encapsulation **allows** internal implementation changes without
affecting external code. The delivered question asks what the design
“by itself—guarantees,” and the key says:

> The internal data representation may be reworked without editing any caller,
> provided the public method signatures stay unchanged.

Unchanged signatures alone are not sufficient. A representation change can
still require caller changes or break callers if it changes:

- observable behavior or method semantics;
- validation rules and accepted values;
- exception behavior;
- object identity or lifetime assumptions;
- serialization/persistence formats; or
- references/views exposed by getters.

Encapsulation creates a boundary that **permits** representation changes to be
localized when the public contract remains compatible. It does not guarantee
that every internal rewrite is invisible merely because method names and
parameter types remain unchanged.

This is a modal escalation:

> source: “allows / can”  
> generated item: “by itself guarantees / any caller”

The reviewer confirms literal phrase alignment but does not check that the
strength of the claim has increased.

### Bounded wording repair

The cleanest stem is:

> Which benefit is most directly supported by this encapsulation design?

And the key should be:

> Internal representation changes can often be localized without editing
> callers, provided the public API's signatures **and observable behavior**
> remain compatible.

This retains the exact pedagogical distinction and removes the technical
overclaim.

If the author wants to retain “guarantees,” the guaranteed consequence should
be narrower:

> External code cannot directly name or mutate the private fields through
> ordinary member access; it must use the exposed public operations.

That is a true access-control guarantee, but it tests data hiding rather than
the maintenance benefit.

### Secondary explanation precision

The solution says a private access modifier:

> does not change object memory layout.

The distractor's actual claim—that marking fields private **guarantees a
smaller footprint by packing them more compactly**—is plainly false. The
explanation only needs to reject that guarantee. Saying access control never
changes layout is broader than necessary, especially in language/ABI edge
cases.

A safer sentence is:

> Marking a field private does not guarantee denser packing or a smaller
> object.

### Difficulty and mastery calibration

Rung 2, foundation role, medium cue visibility, and weight 0.7 are reasonable
for the learner's current state. The task is not difficult in the abstract,
but it probes an observed category confusion and should count after the modal
wording is repaired.

This is a case where a learner's incorrect response does **not** make the
question bad. It makes the question diagnostically useful, while independent
review still catches an avoidable overstatement in the key.

### Post-v12 behavior audit

**What worked**

- Excellent adaptation to persisted low skill.
- Source mechanism is central and cannot be replaced by generic reasoning.
- Distinct, educational distractors across OOP principles.
- Correct role, rung, domain, source, and broad mastery weight.
- Learner response exposes a meaningful misconception.

**What could improve**

- Prevent `allows` from becoming `guarantees`.
- Require observable contract compatibility, not signatures alone.
- Reject only the memory-footprint guarantee rather than asserting an
  unnecessarily universal layout rule.

### Architecture evidence contributed

- Strong positive evidence for learner-state targeting.
- Demonstrates that a diagnostically effective question may still contain a
  modal overclaim.
- Adds a new fidelity dimension: matching facts is insufficient if generation
  strengthens possibility into necessity.
- Shows that reviewer comparison should track modal verbs and quantifiers
  between source evidence, stem, key, and solution.

### Bounded correction direction

- Keep the question and misconception structure.
- Replace “by itself guarantees” with “most directly supports” or “is intended
  to enable.”
- Add “observable behavior/public contract remains compatible” to the key.
- Rewrite the memory explanation as “privacy does not guarantee a smaller
  footprint.”
- Add source-to-item modal checks for transformations such as:
  - may/can → must;
  - supports/enables → guarantees;
  - some/often → every/always; and
  - compatible interface → unchanged signatures only.

## Q-017 — Non-virtual `eat()` through an `Animal*`

**Date:** 24 Jul 2026

**Decision:** **Keep after three bounded repairs.** The dispatch distinction is
excellent transfer and finally diversifies away from abstract-class ledgers,
but the stem mislabels a counterfactual as an unstated premise, provenance is
incomplete, and the worked solution contains an objective true/false error.

### Live learner and source context

- Cited source: `Object Oriented Programming/Abstraction.md`
- Additional load-bearing source:
  `Object Oriented Programming/Polymorphism.md`
- Persisted learner record for either exact note: not yet present
- Elapsed response time: deliberately ignored

`Abstraction.md` supplies the near-exact code pattern:

- a plain concrete `eat()` in `Animal`;
- a virtual/pure-virtual `sound()`;
- an `Animal*` pointing to a `Dog`; and
- a call through that base pointer.

`Polymorphism.md` explicitly teaches:

- runtime/dynamic dispatch;
- the C++ `virtual` mechanism;
- a base pointer referring to a derived object; and
- choosing the derived method at runtime for a virtual call.

Together, the notes support the contrast. `Abstraction.md` alone shows the
syntax but does not explicitly explain the non-virtual static-binding rule.

### Delivered-system metadata

- Domain: `computer-science`
- Topic: abstraction—virtual dispatch and hidden premises
- Instructional purpose: `transfer`
- Pedagogical role: `application`
- Validated rung: 1
- Mastery weight: 0.8
- Blind confidence: 0.96
- Blind issue: none
- Cue visibility: `high`
- All reviewer gates: passed
- Source paths: only `Abstraction.md`
- Seed: `s3`
- Move: `hidden-assumption`
- Verification kind: `none`

The rung and high cue visibility are reasonable. The 0.8 weight is too strong
until the cross-note provenance and explanation contradiction are repaired.

### Approximate assessment

- Core concept: 9.5/10
- Correct key: 10/10
- Cross-note learning value: 9/10
- Distractor design: 8.5/10
- Stem precision: 6.5/10
- Explanation consistency: 4/10
- Provenance quality: 5.5/10
- Overall as delivered: 7/10
- Overall after local repairs: 9/10

### Why the concept is strong

The question cleanly separates:

- the dynamic type of the object;
- the static type of the pointer;
- name hiding/same-signature redeclaration; and
- actual virtual dispatch.

The virtual `sound()` call acts as a useful control condition: the learner can
see that one method dispatches dynamically while the otherwise similar
non-virtual method does not. This is much more educational than asking for a
definition of polymorphism.

The three wrong alternatives express real misconceptions:

- same signature automatically means runtime overriding;
- derived name hiding changes base-pointer dispatch; and
- allocating a derived object makes every call use its runtime type.

This is a good application question, not a generic trace.

### The “unstated premise” is explicitly contradicted

The stem asks:

> That claim ... is correct only if which unstated premise holds?

But the code visibly declares:

```cpp
void eat() { ... } // (no 'virtual')
```

The intended premise—`eat()` is virtual—is not merely unstated; it is
inconsistent with the shown program. Under the displayed code, the student's
claim is false.

A clearer question is:

> Which single change to the program would make the student's claimed output
> correct?

The corresponding option can remain:

> Declare `Animal::eat()` virtual so the call through `Animal*` dispatches to
> `Dog::eat()`.

This preserves the hidden-assumption lesson without asking the learner to
pretend a contradicted premise “holds.”

### Objective worked-solution contradiction

The stored solution says:

> B, C, D are true statements, but none changes which `eat()` body runs.  
> Only premise A makes `dog eating` print.

In the displayed order, A is the correct virtual-method condition and B/C/D
are the false distractors. They are not true statements. Each incorrectly
predicts dynamic dispatch for a non-virtual method.

The sentence should read:

> B, C, and D are false explanations of non-virtual dispatch; only A describes
> the change that would make `dog eating` print.

This is not cosmetic. The feedback currently tells a learner that three
incorrect C++ propositions are true immediately before rejecting them.
`presentation_gate` and worked-solution review both passed despite the direct
contradiction.

### Cross-note provenance

The reviewer says virtual/static binding is “core to the source's polymorphism
topic,” yet the item cites only `Abstraction.md`. That statement effectively
acknowledges the missing source.

The decisive inference is not merely ordinary background knowledge here; it
is the target skill itself. The item should either:

- cite both `Abstraction.md` and `Polymorphism.md`; or
- state the static-binding rule in the stem and lower the mastery claim.

Using both notes is preferable because the question naturally combines the
abstraction example with the polymorphism mechanism. It is a legitimate bridge
item and should be marked `bridge: true`, not false.

### Minor wording

The stem refers to the “first word,” but the output fragment `dog eating` is
two words. “First output phrase” or “the `eat()` output” is clearer.

### Post-v12 behavior audit

**What worked**

- Strong cross-note transfer and a real C++ misconception.
- Correct keyed condition and useful virtual/non-virtual contrast.
- Good diversification after a cluster of abstract-class items.
- Appropriate low rung and high cue visibility.

**What failed**

- Worked-solution proposition/label consistency.
- Hidden-premise framing for an explicitly contradicted condition.
- Decisive-inference provenance and bridge classification.
- Presentation review despite an obvious “distractors are true” sentence.

### Architecture evidence contributed

- Direct post-v12 recurrence of solution text contradicting its own option
  classification.
- Shows that option-label review must occur after final display ordering.
- Demonstrates a valid multi-note bridge that is currently stored as a
  single-source non-bridge item.
- Adds a hidden-assumption boundary: a missing premise is different from a
  counterfactual change to an explicitly stated fact.

### Bounded correction direction

- Change the prompt to “Which single change would make the claimed output
  correct?”
- Replace “first word” with “`eat()` output” or “first output phrase.”
- Change “B, C, D are true” to “B, C, D are false.”
- Cite both `Abstraction.md` and `Polymorphism.md`; mark it as a bridge.
- Re-run solution validation after option shuffling and require every
  referenced letter to match the displayed option's truth status.
- Add a deterministic scan for patterns such as:
  - “B/C/D are true” alongside a single-select key;
  - “only A” after calling other options true; and
  - option letters whose referenced claims changed during shuffle/repair.

## Q-018: exact hash-map entries for `Single Number III`

### Verdict

**A correct, source-faithful supporting question, but not a strong test of the
note's main algorithm. Keep it as an occasional foundation/complexity probe;
do not treat it as stretch work or as evidence that the learner understands
the XOR partition solution.**

This is not as disconnected as the rejected range-XOR cost arithmetic. The
hash map and its one-entry-per-distinct-value behavior are explicitly part of
the note's brute-force approach, and the question makes that representation
fact load-bearing. However, it tests only a secondary property of the
discarded approach. The learner can answer without knowing why the two unique
values can be recovered in constant auxiliary space.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/DSA/Bit manipulation/Single number III.md`

The note has two clear instructional layers:

1. a brute frequency-map approach, with `O(N)` auxiliary space; and
2. the optimal `O(1)`-space approach:
   - XOR all elements to obtain the XOR of the two singletons;
   - isolate a set bit on which those two values differ;
   - partition by that bit; and
   - XOR within each bucket.

The delivered question exercises only the first layer. The learner record is:

- skill: 3.0
- observations: 4
- interval: 3 days

That makes a foundation probe defensible, but repeated foundation arithmetic
would underuse the learner's current state and crowd out the distinctive
rightmost-set-bit argument.

### Delivered metadata

- Instructional purpose: `transfer`
- Target skill: “Using a hash map to tally frequencies and filter singletons”
- Source kind: `procedure`
- Validated rung: 2
- Mastery weight: 0.55
- Pedagogical role: `foundation`
- Cue visibility: `medium`
- Move: `resource-minimality`
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Verification verdict: `unsupported`
- Stored domain: `physics`

The foundation role and rung 2 are honest. “Transfer” is inflated: this is
direct resource counting within the brute implementation. The UI's “Stretch”
label is also inconsistent with the actual item and persisted rung. The
`physics` domain is another objective routing error.

### Approximate assessment

- Correctness: 10/10
- Source fidelity: 9/10
- Wording and self-containment: 9/10
- Value as a supporting complexity probe: 7/10
- Value as `Single Number III` mastery evidence: 4/10
- Difficulty for this learner: 4.5/10
- Overall in a varied session: 6.5/10
- Overall if used as the note's main question: 4.5/10

### What it does well

The question tests one real misconception:

> a hash map stores one entry per distinct key, not one entry per occurrence.

Its arithmetic is correct and the explanation cleanly distinguishes:

- the 49,999 values occurring in pairs;
- the two singleton values; and
- the 50,001 distinct keys stored at the end.

The large value of `n` also prevents visual enumeration and asks the learner
to generalize the count. The distractor ideas—forgetting the singletons,
blindly using `n/2`, or assuming one entry per array element—are coherent.

### Why it still “does not fully read the room”

The note is a coding/algorithm note whose distinctive learning payoff is how
XOR replaces the hash map. This question stops at bookkeeping for the brute
solution. Once “one entry per distinct value” is recognized, the rest is
elementary pair counting; no algorithmic choice, invariant, or bit
partitioning remains.

The number `100000` makes the calculation look more substantial without
making the reasoning deeper. The same question at symbolic `n` would expose
the reusable relation more directly:

`(n - 2) / 2 + 2 = n/2 + 1`.

Even better, a supporting question could ask both:

1. how many entries the frequency map needs under the problem's multiplicity
   constraint; and
2. why this is still `Theta(n)` auxiliary space, motivating the XOR method.

That would connect the calculation to the actual reason the note introduces
the optimal approach.

### Post-v12 behavior audit

**What worked**

- Correct answer and explanation.
- Genuine source grounding in the brute-force section.
- Honest low rung, foundation role, and moderate weight.
- Capability cap appears to have prevented an inflated application rung.

**What remains weak**

- The reviewer equates a secondary implementation detail with “transfer.”
- It does not ask whether the learner can reconstruct the note's optimal
  mechanism.
- The UI difficulty label disagrees with the stored assessment.
- Domain routing again stores a DSA item as `physics`.
- The numeric verifier remains unavailable despite requiring no symbolic
  mathematics.

### Bounded correction direction

Do not reject this kind of item outright. Route it as **supporting foundation
coverage** and limit its mastery contribution. Prefer the symbolic/contrast
version:

> Under the problem's multiplicity constraint, derive the number of distinct
> hash-map keys in terms of `n`, state its asymptotic auxiliary space, and
> explain which resource the XOR partition removes.

For stronger questions from this note, prioritize:

- proving why total XOR equals the XOR of the two singleton values;
- explaining why any set bit of that XOR separates the singletons;
- tracing the two-bucket cancellation invariant;
- handling signed-width/rightmost-set-bit edge cases; or
- comparing the brute and optimal approaches under a memory constraint.

## Q-019: distinct XOR-triplet values for `[2, 3, 5]`

### Verdict

**Acceptable foundation/remediation, not an especially creative standalone
question. Keep it at low rung and low-to-moderate weight. It becomes more
valuable specifically because the learner previously missed the much richer
XOR-transformation question from the same note.**

This is another finite instance, but it is not as badly misaligned as the
railway-platform trace. The exact source currently contains only the problem
definition and two examples; it does not yet document an implementation or a
more advanced solution that this question displaced. The item tests a genuine
semantic prerequisite: with three XOR operands, repeating an index twice
cancels that value and leaves the third.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/DSA/Bit manipulation/Number of Unique XOR Triplets II.md`

The note currently contains:

- the definition `nums[i] XOR nums[j] XOR nums[k]` with `i <= j <= k`;
- the fact that indices may coincide;
- one two-element example; and
- one four-element example.

It contains no algorithm, proof, intuition section, or complexity analysis.
There is also no persisted learner entry for this exact note.

However, the review already contains Q-008 from the same source: the
transformation/invariance question involving permutation, XOR translation,
doubling, and ordinary addition. That was a strong transfer question and the
learner answered it incorrectly. Relative to that history, Q-019 can serve as
a sensible step down to the underlying cancellation semantics.

### Delivered metadata

- Instructional purpose: `transfer`
- Target skill: enumerating XOR-of-three combinations with non-strict indices
- Source kind: `procedure`
- Validated rung: 2
- Mastery weight: 0.6
- Pedagogical role: `foundation`
- Cue visibility: `medium`
- Move: `approximation-breakdown`
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Verification verdict: `unsupported`
- Stored domain: `physics`

Rung 2 and the foundation role are appropriate. “Transfer” again overstates a
direct application of the definition. A 0.6 weight is tolerable if treated as
remediation, but should be discounted as correlated evidence with Q-008. The
`physics` domain is objectively wrong.

### Approximate assessment

- Correctness: 10/10
- Source fidelity: 9.5/10
- Explanation quality: 9/10
- Diagnostic value: 7/10
- Standalone depth: 5/10
- Value as remediation after Q-008: 7.5/10
- Overall in the observed sequence: 7/10

### What it teaches

The item is not merely asking for all ten index multisets to be enumerated. Its
useful idea is the parity/cancellation structure:

- three equal indices produce the original element;
- two equal indices cancel, again leaving one array element; and
- with three distinct indices, one additional XOR value may appear.

For this particular three-element array, that reduces the reachable set to the
three inputs plus the XOR of all three. The explanation also explicitly rules
out the tempting pairwise XOR values. That is a meaningful correction to a
common misunderstanding of `i <= j <= k`.

### Limitations

It remains a tiny-instance output question. Once the cancellation observation
is known, only one XOR calculation remains. It does not ask the learner to:

- design an algorithm for general `n`;
- derive the set structure for repeated array values;
- reason about complexity;
- prove an invariant for all triplets; or
- connect the operation to the stronger transformation question.

The item therefore should not count as mastery of the LeetCode problem or as
high-level bit-manipulation skill. If many such examples are delivered, the
session will become instance practice rather than algorithm learning.

### One explanation precision note

The sentence:

> Any triplet with a repeated value collapses back to a single element.

is correct for this array of distinct values and a three-term XOR, because a
repeated index/value occurs twice or three times. It would be safer to state
the actual algebra:

> If one selected value occurs twice, those two copies cancel; if all three
> selections are equal, three copies reduce to one.

That avoids sounding like an unrestricted claim about any notion of
“repeated value,” especially when a future input array itself contains
duplicate values at different indices.

### Post-v12 behavior audit

**What worked**

- Correct, fully source-faithful question and solution.
- Capability cap correctly kept a small-input trace at rung 2.
- Foundation role fits the absence of a learner record and the earlier miss.
- The explanation extracts a reusable cancellation rule rather than listing
  all ten triplets.
- Distractors represent distinct errors: input-count shortcut, pairwise XORs,
  and counting triplets instead of values.

**What remains weak**

- The reviewer calls direct definitional application “transfer.”
- It does not use sequence history to label itself explicitly as remediation.
- Correlated evidence with Q-008 is not reflected in mastery weight.
- Domain routing is again `physics`.
- A simple standard-library verification script is still marked unsupported
  because the verifier path incorrectly requires SymPy.

### Bounded correction direction

Keep this item if the sequence engine deliberately selected it after the Q-008
miss. Label it as remediation and let it contribute limited evidence to the
specific subskill “repeated-index XOR cancellation.”

Do not generalize from this example into a ban on finite traces. The useful
boundary is:

- **good trace:** exposes a reusable invariant or repairs a demonstrated
  misconception;
- **weak trace:** merely substitutes new numbers into a known procedure.

A next step could ask the learner to characterize, for a three-distinct-value
array, why the reachable set is the input set union the all-three XOR—then
test where that characterization breaks once array values may repeat.

## Q-020: release ordering after adding `Formatter.wrap()`

### Verdict

**Reject as delivered. It is the third near-duplicate default-method
compatibility question in the observed sequence, and its universally
quantified key is not guaranteed under Java's actual binary-compatibility
rules.**

The intended classroom rule is reasonable:

- an interface default method supplies a body to old implementers; and
- a class's own instance method takes precedence over an inherited default.

But the question says **every** already-compiled client is guaranteed to keep
working. The stem does not constrain other implemented interfaces or exclude
conflicting inherited defaults. Java explicitly documents an invocation-time
exception for that case.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/Object Oriented Programming/Abstraction.md`

The source states:

- Java 8 default methods allow interfaces to gain functionality without
  breaking existing implementations;
- a default method has a body and uses the `default` keyword; and
- an implementing class may override it.

The note is sufficient for the intended simplified answer. It does not discuss
the exact boundary between source compatibility, binary compatibility,
linkage, successful invocation, or multiple-default conflicts.

There is no persisted learner entry for this exact note path. The session
history is nevertheless decisive: Q-013 and Q-015 already tested the same
default-method/backward-compatibility mechanism, with Q-015 explicitly judged
the cleaner replacement. Q-020 adds release labels and order-independence, but
not a meaningfully new learner skill.

### Delivered metadata

- Instructional purpose: `transfer`
- Topic: default methods and interface evolution
- Validated rung: 2
- Authored move rung: 4
- Mastery weight: 0.6
- Pedagogical role: `transfer`
- Cue visibility: `low`
- Moves: `ordering-dependence`, `modal-filter`
- Bridge: true
- Blind confidence: 0.9
- Blind issue: non-empty
- All reviewer gates: passed
- Stored domain: `computer-science`

Domain routing is finally correct. The acceptance plumbing also appears to
have capped the authored rung 4 to validated rung 2 after the blind issue.
That is positive post-v12 behavior.

The novelty gate is the main metadata failure. It passed a third item whose
decisive mechanism, source section, key, and major distractor family are
already represented twice.

### Approximate assessment

- Intended classroom concept: 8/10
- Source fidelity at the note's simplified level: 8.5/10
- Java-spec precision: 5/10
- Sequence novelty: 2/10
- Distractors: 6/10
- Overall in isolation after adding assumptions: 7/10
- Overall as delivered in this sequence: 3.5/10

### Why the universal key is unsafe

The official Oracle tutorial says default methods support adding functionality
while preserving binary compatibility with older implementations. That
supports the ordinary, single-interface case represented by the note.

However, the current Java Language Specification, section 13.5.7, is more
precise:

> Adding a `default` method ... does not break compatibility with pre-existing
> binaries, but may cause an `IncompatibleClassChangeError` if a pre-existing
> binary attempts to invoke the method.

The specified exceptional case is a qualifying interface below two unrelated
interfaces that both provide matching defaults. The stem says “dozens” of
arbitrary client classes and asks what is true for **every** one, but never
excludes that hierarchy. Therefore:

- “binary-compatible change” is supportable;
- “every old client keeps working under every use” is not guaranteed.

Official references:

- [JLS 13.5.7, Interface Method
  Declarations](https://docs.oracle.com/javase/specs/jls/se21/html/jls-13.html#jls-13.5.7)
- [Oracle tutorial: Default
  Methods](https://docs.oracle.com/javase/tutorial/java/IandI/defaultmethods.html)

### The stem does not actually declare a Java default method

It says `wrap()` is added “with a full body” but omits the `default` keyword.
In a Java interface, a body alone is not enough to identify an overridable
default instance method; interface methods with bodies may also be `static` or
`private`, with different inheritance behavior.

The blind issue silently repairs the stem:

> `wrap()` with a full body in an interface = default method

That inference is not licensed by Java syntax. The stem should explicitly say:

```java
default ReturnType wrap(...) { ... }
```

or at minimum “add `wrap()` as a default method with a body.”

### Artificial ordering

The R1/R2/R3 construction makes order sound load-bearing, but the explanation
concludes that it changes nothing. Option C is therefore less a plausible
misconception about default methods than an invented temporal dependency.

More importantly, “R1 — add the method” and “R3 — rebuild only the library”
blur source edits and released binaries. A compatibility question should
state exactly:

1. which version of `Formatter.class` each client was compiled against;
2. which classes are recompiled;
3. which binaries are run together; and
4. whether “works” means loads, links, or successfully invokes `wrap()`.

This is the same compatibility-semantics gap already identified in Q-013.

### Sequence-level redundancy

Q-013 asked how to add `summary()` to a shipped Java interface while an old
`PdfReport` binary remains usable.

Q-015 asked how to add `exportPdf()` so five sealed implementers inherit a
working operation and may override it.

Q-020 again asks whether old implementers survive a newly body-bearing
interface method and whether a class's own implementation wins. The release
ordering wrapper does not justify another mastery update.

This should have been removed by cross-chunk/session consolidation before
delivery.

### Post-v12 behavior audit

**What worked**

- Correct computer-science domain classification.
- Blind issue was preserved and appears to have reduced the validated rung.
- The intended simplified explanation matches the source note.
- Class-method precedence over an inherited default is a relevant second fact.

**What failed**

- Cross-session novelty/consolidation.
- Universal-modal review: “every” passed despite a documented Java exception.
- Decisive-inference provenance: the validator supplied default-method syntax
  that the stem omitted.
- Compatibility precision: binary compatibility became “keeps working.”
- Reviewer accepted an artificial ordering transformation that contributes no
  new mechanism.

### Bounded correction direction

Do not repair and deliver this item in the current sequence; Q-015 already
covers it more cleanly.

If used in a future session, make the scope explicit:

> Assume each client implements only `Formatter` with respect to methods named
> `wrap`, and `Formatter` adds `default ... wrap(...) { ... }`. No other
> supertype declares a matching method.

Then ask separately about:

- whether old binaries remain link-compatible; and
- which body is selected for a class that declares its own compatible method.

A genuinely new advanced follow-up would present two unrelated interfaces
that acquire the same default signature and ask where compilation or
invocation fails. That would teach the boundary of the compatibility promise
instead of restating the promise.

## Q-021: abstract → concrete → abstract method ledger

### Verdict

**Good question with a genuinely new twist. Keep it, but discount its mastery
weight because the session has already exercised the inherited-abstract-method
ledger several times.**

The re-abstraction of `f` makes this more than another “count the unimplemented
pure virtuals” item. A learner who merely subtracts every method that once
received a body will miss that `C` turns `f` back into an obligation. The
question therefore tests state propagation through a hierarchy, not just a
memorized definition.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/Object Oriented Programming/Abstraction.md`

The source directly establishes:

- an abstract subclass may leave inherited abstract methods unimplemented;
- a concrete descendant must implement all still-abstract methods; and
- concrete methods may be inherited or overridden.

It does **not** state the more unusual Java rule that an abstract subclass may
override an inherited concrete instance method with an abstract declaration.
The delivered stem explicitly supplies that rule, so the answer remains
derivable from source material plus information given in the question. This is
acceptable adjacent enrichment under the user's stated criterion.

The Java rule itself is correct. JLS section 8.4.3.1 explicitly states:

> An instance method that is not `abstract` can be overridden by an `abstract`
> method.

Official reference:

- [JLS 8.4.3.1, `abstract`
  Methods](https://docs.oracle.com/javase/specs/jls/se24/html/jls-8.html#jls-8.4.3.1)

There is no persisted learner record for the note, but the observed sequence
already includes several abstraction-contract questions. In particular,
Q-011 and Q-014 require tracking which inherited declarations remain pending.
Q-021 adds a new state transition, but the rest of its ledger is correlated
with those questions.

### Delivered metadata

- Instructional purpose: `transfer`
- Topic: abstract class inheritance and re-abstraction
- Validated rung: 2
- Authored move rung: 4
- Mastery weight: 0.6
- Pedagogical role: `application`
- Cue visibility: `low`
- Moves: `bounds-propagation`, `capacity-limit`
- Operator: `cycle`
- Bridge: true
- Blind confidence: 0.95
- Blind issue: non-empty
- All reviewer gates: passed
- Verification verdict: `unsupported`
- Stored domain: `computer-science`

The post-v12 cap from authored rung 4 to validated rung 2 is sensible because
the unusual rule is provided in the stem. `application` is a better label than
`transfer`: the learner applies the stated transition rule across a longer
chain.

`bridge: true` is unsupported: the item cites only one note and does not
combine distinct source concepts. The 0.6 mastery weight is reasonable in
isolation but too high as additional evidence after the earlier hierarchy
questions.

### Approximate assessment

- Correctness: 10/10
- Source-plus-stem grounding: 9/10
- New conceptual twist: 8.5/10
- Explanation quality: 9/10
- Distractors: 8/10
- Standalone learning value: 8/10
- Sequence novelty: 6.5/10
- Overall in the observed session: 7.5/10

### What works

The still-abstract set is tracked correctly:

- `f` becomes abstract, concrete, then abstract again;
- `g` ends concrete;
- `h` remains abstract;
- `p` and `q` are introduced abstract and remain so; and
- `r` is introduced abstract and remains so.

The explanation makes the state transitions visible instead of presenting
only a final count. That is exactly the right teaching representation for this
kind of hierarchy question.

The distractor meanings are also clean:

- forget newly introduced obligations;
- forget that `f` was re-abstracted;
- count every declared method including satisfied `g`; or
- maintain the correct pending set.

Unlike Q-020's artificial release ordering, the `abstract → concrete →
abstract` cycle is genuinely load-bearing.

### Limits

The first sentence gives away the rare language fact:

> a subclass may re-declare an inherited concrete method as abstract again.

That is appropriate for self-containment, but it means the question measures
application of the rule, not recall or discovery of the rule. The validated
rung 2 reflects this correctly.

The item also arrives after many questions involving the same basic rule that
a concrete class needs an empty pending-method set. It should contribute
evidence mainly to the **new subskill**:

> a later abstract override can reinstate an obligation.

It should add little or no fresh evidence for the already-demonstrated
“concrete classes must implement every remaining abstract method” component.

### Minor wording

Use method notation consistently:

- `f()`, `g()`, `h()`, `p()`, `q()`, `r()`

rather than bare identifiers. “Re-declares” is understandable, but Java's
more precise wording is:

> `C` overrides `f()` with an abstract declaration.

The solution's phrase “a body supplied upstream is cancelled” is intuitive,
but “the later abstract override makes the inherited concrete implementation
unavailable to descendants as an implementation of that member” is more
precise.

### Post-v12 behavior audit

**What worked**

- Correct domain classification.
- The blind issue correctly appears to cap an over-ambitious authored rung.
- The question supplies the external Java edge rule needed to solve it.
- The cyclic operator produces a real conceptual twist.
- The solution verifies each method independently and contains no false lemma.

**What remains weak**

- Sequence novelty remains binary: the new cycle lets the whole item pass
  without discounting the repeated pending-set work.
- `bridge: true` is assigned despite one source and one conceptual thread.
- `source_faithful_only` obscures that the decisive re-abstraction rule comes
  from the stem, not the source.
- A plain Python state simulation is still marked unsupported because the
  verifier incorrectly routes through a SymPy-dependent environment.

### Bounded correction direction

Keep the item. Attribute its evidence narrowly:

- high/new evidence: re-abstraction reinstates a method obligation;
- low/correlated evidence: counting inherited abstract methods generally.

For future variants, do not keep increasing the number of method names. Vary
the conceptual interaction instead—for example, add a `final` concrete method
and ask why it cannot be re-abstracted, or ask the learner to identify which
single declaration makes the hierarchy illegal. Those would test a new
boundary rather than a larger ledger.

## Q-022: one pure virtual in `Widget`

### Verdict

**Correct and reasonably clean as a first foundation check, but do not deliver
it in the current sequence. It is an easier repetition of a rule the learner
has already demonstrated repeatedly. Repair two overstatements in the
explanation even if the item is retained for another learner.**

The question does test its stated topic: which consequences are forced by a
pure virtual function, as opposed to merely being possible. Its keyed option
is correct when read as a necessary condition:

> `Widget` cannot be instantiated, and any instantiable derived class must
> provide a non-pure final overrider for `render()`.

It is not a bad question in isolation. Its delivery is poor in this session
because Q-011, Q-012, Q-014, Q-021, and several observed questions have
already exercised the same abstract/concrete distinction—often with more
complex inheritance ledgers.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/Object Oriented Programming/Abstraction.md`

The source directly establishes all of the decisive facts:

- a class with an abstract/pure virtual method cannot be instantiated;
- an abstract class may have constructors, fields, and concrete methods;
- a derived class that remains abstract need not implement every abstract
  method; and
- an instantiable concrete descendant must implement all remaining abstract
  methods.

The question is therefore fully source-faithful and does not depend on
external enrichment.

There is no persisted learner record for this exact note path, but the
observed session is decisive: the learner has already handled longer
pure-virtual obligation ledgers, including the re-abstraction transition in
Q-021. This item adds no new mechanism and steps down substantially in
complexity after that success.

### Delivered metadata

- Instructional purpose: `transfer`
- Topic: abstract classes and pure virtual functions in C++
- Validated rung: 2
- Mastery weight: 0.6
- Pedagogical role: `foundation`
- Cue visibility: `medium`
- Move: `modal-filter`
- Authored move rung: 2
- Bridge: false
- Blind confidence: 0.97
- Blind issue: none
- All reviewer gates: passed
- Verification: none
- Stored domain: `computer-science`

`foundation` and rung 2 are credible in isolation. `transfer` is not: the
learner is selecting the direct language consequence of a declaration, not
transferring the idea into a new representation or setting.

The 0.6 evidence weight is also too high in sequence. Nearly all of its
evidence is correlated with earlier questions. The novelty gate's `true`
result shows that post-v12 novelty is still item-local or inventory-blind
rather than learner-sequence-aware.

### Approximate assessment

- Correctness of keyed option: 9/10
- Source grounding: 10/10
- Distractors: 8/10
- Standalone foundation value: 7.5/10
- Explanation precision: 6.5/10
- Novelty in this session: 2/10
- Overall in the observed session: 4/10

### What works

The distractors correspond to useful, distinct misconceptions:

- every subclass of an abstract class is automatically concrete;
- abstract classes cannot have constructors; and
- concrete inherited methods must also be overridden.

The constructor and `resize()` details are therefore relevant discriminators,
not random decoration. The “must be true” framing also appropriately asks the
learner to distinguish a language guarantee from a possible design choice.

### Precision problems

The explanation says:

> A pure virtual function makes `Widget` abstract, so it cannot be
> instantiated directly and must be inherited.

The final clause is false. C++ does not require an abstract class to be
inherited. It may simply have no derived class at all. Inheritance is required
only if someone wants to create an instantiable descendant based on
`Widget`.

It also says:

> A derived class becomes concrete (instantiable) only once it supplies a body
> for `render()`.

This is imprecise because overriding `render()` is necessary but not always
sufficient. The derived class may introduce another pure virtual function, or
otherwise remain abstract. A precise version is:

> A derived class cannot be concrete unless `render()` has a non-pure final
> overrider and the class has no other remaining pure virtual functions.

The keyed option's wording has the same potential ambiguity:

> only a derived class that overrides `render()` can be instantiated

Logically, “only” states a necessary condition, so the key is defensible. A
less ambiguous option would say:

> `Widget` cannot be instantiated directly; any derived class that is
> instantiable must provide a non-pure override of `render()`.

### Post-v12 behavior audit

**What worked**

- Correct domain and source classification.
- Correct validated rung and foundation role.
- Clean modal-filter distractors.
- No unsupported outside fact was needed.

**What failed**

- Session-aware novelty: this easier restatement passed after several richer
  demonstrations of the same rule.
- Purpose labeling: direct recognition was called `transfer`.
- Correlated-evidence discounting: it still received 0.6 mastery weight.
- Worked-solution lemma checking: “must be inherited” survived review.
- Sufficiency precision: the solution blurred a necessary override with a
  complete condition for concreteness.

### Bounded correction direction

Do not deliver this item to the current learner. Keep it in a foundation pool
for learners without evidence on abstract classes.

If it is used, make only local repairs:

1. replace the keyed option with the unambiguous necessary-condition wording;
2. delete “and must be inherited”;
3. state that overriding `render()` is necessary but that all other pure
   virtual obligations must also be cleared; and
4. label the purpose `foundation` or `diagnostic`, not `transfer`.

For this learner, generate a genuinely different boundary question instead:
for example, pure virtual destructors that still require a definition,
multiple inheritance with two abstract contracts, or a declaration that
introduces a new pure virtual after satisfying an inherited one. Do not ask
another plain count or direct-instantiability question.

## Q-023: bounded count of remaining pure virtual overrides

### Verdict

**A sound small bounds exercise in isolation, but skip it in the current
session. It modestly varies the representation while repeating an abstraction
obligation the learner has already demonstrated. Repair the C++ terminology
before reusing it.**

The arithmetic and keyed range are correct under the intended interpretation:
if `Sensor` supplies non-pure overrides for \(s\) of five inherited pure
virtual functions, where \(1 \leq s \leq 3\), then `Camera` must supply the
remaining \(5-s\), producing the tight range 2 through 4.

This is somewhat better than Q-022. It requires propagating uncertainty rather
than recognizing one direct definition. However, the new work is mostly the
elementary transformation \(5-s\); the underlying source concept is the same
pending-pure-virtual ledger already tested many times.

### Source and learner context

Exact source:

`/Users/anup/Personal/Learning/Object Oriented Programming/Abstraction.md`

The source supplies the decisive rule: an instantiable concrete descendant
cannot have an unresolved inherited pure virtual function. The interval
arithmetic is introduced entirely by the stem.

The observed session already contains richer demonstrations of the same
contract:

- branching and chained obligation ledgers;
- subclasses that introduce new pure virtuals;
- a later class that re-abstracts a previously concrete method; and
- direct instantiability diagnostics.

The learner skipped this item, which should not itself be interpreted as
failure. Given the sequence, skipping an additional near-duplicate should not
produce negative mastery evidence.

### Delivered metadata

- Instructional purpose: `transfer`
- Topic: abstraction—pure virtual functions and instantiability
- Validated rung: 2
- Mastery weight: 0.8
- Pedagogical role: `application`
- Cue visibility: `medium`
- Move: `bounds-propagation`
- Authored move rung: 2
- Bridge: false
- Blind confidence: 0.95
- Blind issue: none
- All reviewer gates: passed
- Verification: `unsupported`
- Stored domain: `computer-science`

Rung 2 and `application` are reasonable. `transfer` is inflated: this is the
same hierarchy obligation expressed as a one-variable count. The 0.8 mastery
weight is especially inappropriate after the prior questions; only the
uncertainty-propagation subskill is new, and that subskill is not central to
the abstraction note.

The novelty gate again passed a candidate whose nouns, counts, and move differ
while its decisive rule matches several recent questions.

### Approximate assessment

- Key and bound calculation: 10/10
- Source relevance: 8/10
- Standalone learning value: 7/10
- New abstraction learning: 4/10
- Terminological precision: 5.5/10
- Sequence novelty: 2.5/10
- Overall in the observed session: 4.5/10

### What works

The range is actually tight:

- if `Sensor` overrides one function, `Camera` must override four;
- if `Sensor` overrides three, `Camera` must override two; and
- every intermediate remaining count is attainable.

The distractors encode distinct mistakes:

- returning `Sensor`'s implemented range rather than its complement;
- ignoring the lower bound that `Sensor` implements at least one; and
- incorrectly reducing “at most three” to “at most one.”

The question therefore has a legitimate local purpose. It is not merely a
random arithmetic story.

### C++ terminology defect

The stem says `Sensor`:

> provides real definitions for some of those functions

and the explanation says a class is concrete when every pure virtual:

> has a definition somewhere in its ancestry or in itself.

That is not precise C++. A pure virtual function may itself have an
out-of-class definition and still remain pure; such a definition does not make
the declaring class concrete. What matters is whether the most-derived class
has a **non-pure final overrider** for each inherited pure virtual function.

The intended question should say:

> `Sensor` provides non-pure overrides for at least one and at most three of
> the five functions.

The explanation should say:

> `Camera` is instantiable only if every inherited pure virtual function has a
> non-pure final overrider.

This is not just stylistic pedantry. Q-022's explanation already blurred
“has a body,” “is overridden,” and “is no longer pure.” Repeating that
imprecision can teach the wrong C++ rule.

### Post-v12 behavior audit

**What worked**

- Correct key, bound propagation, and distractor rationales.
- Correct domain, source, rung, and application role.
- The source concept remains necessary to interpret why leftovers matter.

**What failed**

- Sequence-aware novelty and correlated-evidence discounting.
- `transfer` labeling for a small representational variation.
- Excessive 0.8 weight after repeated mastery evidence.
- C++ language precision in both stem and worked solution.
- The verifier was marked unsupported despite using only the standard
  library; the recorded reason incorrectly says SymPy is unavailable even
  though the script does not import SymPy.

### Bounded correction direction

Do not deliver it in this session. Retain it as a possible first application
after a learner has seen only the definition of an abstract class.

Before reuse:

1. replace “real definitions” with “non-pure overrides”;
2. replace “definition somewhere” with “non-pure final overrider”;
3. label the purpose `application`, not `transfer`;
4. use low evidence weight when nearby hierarchy questions already exist; and
5. treat a skip on a redundant candidate as neutral rather than negative
   evidence.

For the current learner, bounds propagation should be attached to a genuinely
new abstraction boundary—or the generator should leave abstraction and sample
an under-covered topic.

## Evidence log

| Date | Example | Decision | Post-v12 evidence |
|---|---|---|---|
| 24 Jul 2026 | Q-001: full-duplex-capable NICs on a shared hub | Keep with small polish | Blind and acceptance paths behave well; B/C reveal possible pairwise distractor-overlap false positive |
| 24 Jul 2026 | Q-002: peak search before/after transpose | Keep; fix metadata plumbing | Excellent transfer and distractors; objective wrong-domain label and unavailable verifier path |
| 24 Jul 2026 | Q-003: guarded bank-account trace | Reject as encapsulation evidence | Capability cap and construct gate failed; example-level seed skill displaced the note's instructional center |
| 24 Jul 2026 | Q-004: dynamic-dispatch overhead threshold | Skip for core practice; optional enrichment | Theme is related, but stem supplies all dispatch facts and leaves generic percentage algebra; rung 4 and 0.55 weight are excessive |
| 24 Jul 2026 | Q-005: per-query range-XOR cost crossover | Reject as range-XOR mastery; optional cost-model enrichment | Faithful to a supporting complexity seed, but XOR and the prefix formula are entirely bypassable; rung 3 and 0.6 weight are excessive |
| 24 Jul 2026 | Q-006: three-frame half-duplex scheduling | Keep; lower rung slightly | Central half-duplex serialization is causally necessary, added turnaround rule is explicit, and distractors are strong; retrieval is supplied but application is real |
| 24 Jul 2026 | Q-007: minimum coloring of a triangle-free 5-cycle | Keep | Worked-example seed becomes a diagnostic odd-cycle case rather than a copied instance; good diagram, explanation, rung, and weight, with only metadata/verifier issues |
| 24 Jul 2026 | Q-008: XOR-triplet invariance under transformations | Keep; repair one explanation lemma | Strong source-dependent transfer and correct key; explanation falsely generalizes all bit-linear maps as bijective and mislabels XOR translation as linear |
| 24 Jul 2026 | Q-009: connector round trips under a turn budget | Reject as coaxial mastery; repair by deleting labels | Stem explicitly supplies every locking style while blind issue and reviewer claim classification is hidden and load-bearing; cap fires but still leaves rung 2 / weight 0.6 |
| 24 Jul 2026 | Q-010: abstract-method body versus override obligation | Keep concept; repair causal wording | Excellent construct alignment, but the causal-direction move turns two source facts into an unsupported universal arrow; name the abstract declaration as the rule behind both consequences |
| 24 Jul 2026 | Q-011: concrete classes in a branched pure-virtual hierarchy | Keep | Strong source-dependent application and useful remedial near-transfer after a related miss; learner must propagate inherited implementations, with only correlated-evidence and verifier-routing caveats |
| 24 Jul 2026 | Q-012: instantiating a subclass with one pure virtual missing | Good alone; defer/reject in current sequence | Correct foundation diagnostic, but immediately regresses from a richer correctly answered probe of the same rule; novelty gate, rung 3, low-cue label, and added mastery weight are not credible |
| 24 Jul 2026 | Q-013: adding a method to a shipped Java interface | Keep with one precision edit | Strong default-method/backward-compatibility application and good progression; explicitly require the new method to succeed on the old binary, then lower rung 4 and narrow the skill label |
| 24 Jul 2026 | Q-014: subclass completes inherited pure virtuals but adds one | Keep; discount correlated evidence | Adds a genuine cumulative-contract twist, but repeats the same pending-method ledger; rung 3, low cue visibility, 0.75 fresh weight, and SymPy routing are excessive |
| 24 Jul 2026 | Q-015: adding `exportPdf()` to `Report` with sealed implementers | Keep as replacement; suppress Q-013 duplicate | Cleaner, explicit version of Q-013, but same source/seed/move/mechanism and distractor family still passes novelty; good item, bad additional delivery |
| 24 Jul 2026 | Q-016: encapsulation consequence versus inheritance/polymorphism | Keep diagnostic; repair modal overclaim | Excellent learner targeting and construct discrimination, but source “allows” becomes “by itself guarantees,” and unchanged signatures alone do not preserve every caller |
| 24 Jul 2026 | Q-017: non-virtual `eat()` called through `Animal*` | Keep after local repairs | Strong cross-note dispatch transfer, but contradicted “unstated premise,” missing Polymorphism provenance, and solution falsely says B/C/D are true |
| 24 Jul 2026 | Q-018: exact hash-map entries for `Single Number III` | Keep as supporting foundation coverage | Correct and explicitly grounded in the brute approach, but pair-count arithmetic does not test the note's distinctive constant-space XOR partition; “transfer,” Stretch UI, and `physics` domain are inflated/wrong |
| 24 Jul 2026 | Q-019: distinct XOR-triplet values for `[2, 3, 5]` | Keep as low-rung remediation | Small-instance trace, but it tests repeated-index cancellation and usefully steps down after Q-008; do not treat it as general-problem mastery or independent transfer evidence |
| 24 Jul 2026 | Q-020: release ordering after adding `Formatter.wrap()` | Reject | Third near-duplicate of the Java default-method seam; omitted `default` syntax, artificial ordering, and “every client keeps working” exceeds the JLS guarantee when conflicting defaults are possible |
| 24 Jul 2026 | Q-021: abstract → concrete → abstract method ledger | Keep; credit only the new transition strongly | Correct and genuinely extends earlier hierarchy ledgers with re-abstraction; stem supplies the external Java rule, but repeated pending-method work, false bridge metadata, and unsupported verifier require evidence discounting |
| 24 Jul 2026 | Q-022: one pure virtual in `Widget` | Good first diagnostic; suppress in current sequence | Clean source-faithful foundation item, but much easier than several already-mastered abstraction probes; novelty and 0.6 evidence weight are unjustified, while “must be inherited” and override-as-sufficient are explanation defects |
| 24 Jul 2026 | Q-023: bounded count of remaining pure virtual overrides | Sound standalone application; skip in current sequence | Bounds propagation is valid but mostly wraps the same mastered obligation ledger in `5-s`; 0.8 weight and transfer labeling are inflated, and “definition somewhere” confuses a pure virtual body with a non-pure final overrider |

## Open observations to track

1. **Distractor pairwise overlap:** Does the reviewer repeatedly call options
   independent when two are rejected by the same causal explanation?
2. **Blind-route usefulness:** Do non-empty blind issues correctly lower weight
   or trigger rejection in the delivered inventory?
3. **Bounded repair quality:** When distractor repair runs, does it create
   distinct misconceptions without moving the key or weakening plausibility?
4. **Capability calibration:** Are coding notes no longer assessed primarily
   by one small input unless the source section is chiefly procedural?
5. **Inference provenance:** Are language-edge and external-domain rules either
   grounded, stated in the stem, or correctly marked as enrichment?
6. **Worked-solution lemmas:** Do correct keys still ship with false
   intermediate claims?
7. **Domain routing:** Do strong source-path/content signals override ambiguous
   words in generated topic labels?
8. **Verifier availability:** Are numeric scripts allowed to run without
   SymPy, do generated imports match the sandbox whitelist, and does
   `unsupported` affect evidence or acceptance honestly?
9. **Instructional-center anchoring:** Does the reviewer judge against the
   source's independently established note-level goal rather than treating
   every extracted example-level seed skill as equivalent mastery evidence?
10. **Adjacent enrichment:** Are useful but bypassable related questions routed
    outside core mastery instead of being promoted to application/transfer?
11. **Supporting-seed substitution:** Does a question using a secondary fact
    from the note still require the note's distinctive mechanism, or could the
    topic noun be replaced without changing the solution?
12. **Retrieval versus application:** When a central rule is stated for
    self-containment, does the reviewer preserve good transfer where applying
    that rule remains necessary while rejecting items where it can be ignored?
13. **Generated causal arrows:** When a reasoning move asks “which causes
    which,” does the source or stem actually establish direction rather than
    merely stating both facts?
14. **Remediation versus repetition:** Does learner history distinguish a
    deliberately varied follow-up to a missed concept from accidental
    duplicate generation, and does mastery aggregation discount correlated
    probes?
15. **Sequence-aware novelty:** Does novelty compare a candidate's decisive
    rule against recently delivered questions, and does a correct richer probe
    suppress an immediate easier restatement?
16. **Compatibility semantics:** When a stem invokes already-compiled clients
    or shipped binaries, does review distinguish recompilation, class loading,
    existing-call compatibility, and successful invocation of a newly added
    operation?
17. **Partial novelty:** Can review credit a genuinely new subskill inside a
    repeated procedure while discounting the already-demonstrated part,
    instead of treating novelty as a binary gate?
18. **Cross-chunk consolidation:** After all author chunks are assembled, are
    candidates with the same seed, move, decisive mechanism, and misconception
    family compared so only the clearest version reaches the session?
19. **Modal fidelity:** Does generation preserve the strength of source claims,
    or does `may/can/supports` become `must/always/guarantees` without new
    evidence?
20. **Post-shuffle solution consistency:** After final option ordering, do all
    worked-solution letter references and true/false claims match the displayed
    options and selected key?
21. **Role-to-UI consistency:** Does the displayed difficulty agree with the
    persisted rung and pedagogical role, especially when a foundation item is
    shown as “Stretch”?
22. **Brute-versus-optimal balance:** In notes containing both a baseline and
    a distinctive optimal algorithm, does supporting coverage of the baseline
    remain subordinate to questions that test why the optimal mechanism works?
23. **Sequence-aware remediation labels:** When a small trace follows a miss
    on a richer question, is it explicitly routed and weighted as remediation
    rather than mislabeled as fresh transfer?
24. **Specification-level modal exceptions:** When an item claims `every`,
    `guaranteed`, or `always` for a language feature, does review check
    documented exception cases rather than relying on the tutorial-level rule?
25. **Validator-supplied syntax:** Does the blind/reviewer path silently infer
    a keyword, modifier, type, or declaration that the delivered program never
    states?
26. **Subskill-level evidence accounting:** When one new transition is embedded
    in an otherwise repeated procedure, can mastery credit the new component
    without re-crediting the entire familiar ledger?
13. **Diagnostic versus routine instances:** For finite examples from coding
    notes, does the item reveal a reusable misconception or invariant rather
    than merely ask for the output on another small input?
14. **Quantifier scope in lemmas:** Does worked-solution review challenge
    unrestricted claims about “all maps,” “only,” and “always,” even when the
    particular maps and final answer happen to be correct?
15. **Stem-versus-rationale consistency:** Do `blind_issue`, `where_used`,
    `why_necessary`, and reviewer rationale claim a retrieval step that the
    delivered stem has already answered explicitly?

## Procedure for subsequent questions

For every new screenshot:

1. read the exact source note;
2. inspect the persisted learner record if one exists;
3. inspect the delivered validated item rather than only the author cache;
4. ignore elapsed response time;
5. audit correctness, grounding, construct, distractors, and explanation;
6. compare the delivered validation metadata with the actual quality finding;
7. record positive behavior as well as weaknesses;
8. prefer local repairs over regeneration;
9. avoid proposing engine changes from one subjective example; and
10. update the evidence log and open observations.
