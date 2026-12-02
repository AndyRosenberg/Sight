`agent.patches` turns an agent's proposed edit into a reviewable diff. It parses the patch, checks that every target file still matches the expected hash, and applies only the hunks the human approves.

A rejected hunk leaves the buffer untouched. The pane shows a conflicting hunk as a conflict and never force-applies it. The module does not decide whether a change is good; it makes the decision visible and reversible.
