# aurugo — Development Process

## 1. Vision

Agents build aurugo without a person in the loop. Checks decide what is accepted. People decide where the project goes.

## 2. Why

Agents write code faster than people can review it. If every change waits for a person, the person becomes the limit, and starts to approve without reading. That looks like control, but is not.

aurugo is a good fit for working without that step, because the question "is this right?" has an answer that no person has to give: `rustc` compiles the same source, and the results either match or do not.

- **Why not let agents work without checks?** An agent believes its own work, and reports it as finished. Something other than the agent has to decide
- **Why not have people approve only the important changes?** Someone would have to decide which ones are important, and a mistake hides best in a change that looks unimportant
- **What is left for people?** What the project is for, and choices between options that are all correct. An agent asks these questions and goes on with its best answer, because most answers confirm it, and changing the rest later costs less than waiting every time

## 3. What It Should Be

### 3.1 Small tasks

One task is one issue and one pull request, and says what makes it done.

A small change can be checked and understood as a whole, and thrown away without regret. In a large one, a failure does not say which part caused it. Tasks are issues, not files in the repository, so that planning and discussion do not mix with the history of the code.

### 3.2 Rules before judgment

What a command can decide is a rule. What needs judgment is a policy, and is reviewed by an agent that did not write the change.

A command gives the same answer every time, at almost no cost. A review can be argued with, and can overlook things. So a review is used only where no command can decide. The reviewer is another agent because the author repeats the same reasoning, and reaches the same mistake.

### 3.3 The same checks, as early as possible

A change meets the same checks after an edit, at the end of a task, and on its pull request.

A mistake is cheapest to fix right after it is made, when the reason for the change is still at hand. The pull request repeats the checks because it is the only place that does not depend on how someone's machine is set up. Slow checks wait until the end of a task, because a check that interrupts every edit will sooner or later be switched off.

### 3.4 Full coverage by small tests

Small tests run in one process and touch nothing outside it. They cover all pure code, and code with side effects is kept to a minimum.

- **Why 100%?** Any lower number leaves room for a discussion about which lines may stay untested. With 100%, an untested line has one meaning: it needs a test, or it is not needed
- **Why small tests?** They are fast and give the same result every time, so they can run after every edit. If a piece of code cannot be tested this way, a decision and a side effect are mixed in it, and they should be separated
- **Why are they not enough?** A test shows what the author thought of. Whether the Go code really behaves like the Rust code is shown only by running both

### 3.5 A process that repairs itself

When a mistake gets through, a check is added. When a check is wrong, the check is fixed, and the code is not bent to please it.

Correcting only the mistake means correcting it again the next time, because an agent does not remember it. Exceptions are not the answer either: each one teaches the next agent that the check can be passed by. Checks are added when a failure calls for them and not in advance, because every check costs time on every change.
