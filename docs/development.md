# aurugo — Development Process

## Vision

Agents build aurugo, and checks decide what is accepted. People set the direction and answer questions; the work does not wait for them.

## Principles

- **One task, one issue, one pull request.** A task is small, and says what makes it done
- **What a command can decide is a rule.** What needs judgment is a policy, and another agent reviews the change against it
- **The same checks everywhere.** A change meets the same checks while it is edited, when the task is finished, and on its pull request
- **Everything pure is covered by small tests.** Side effects stay in one place, and larger tests cover them
- **A failure improves the process.** When a mistake gets through, a check is added; when a check is wrong, the check is fixed
