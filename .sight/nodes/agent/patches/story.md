`agent.patches` turns an agent's proposed edit into a reviewable diff. It parses the patch, checks that every target file still matches the expected hash, and applies only the hunks the human approves.

A rejected hunk leaves the buffer untouched. A conflicting hunk is shown as a conflict, never force-applied. The module does not decide whether a change is good; it makes the decision visible and reversible.
