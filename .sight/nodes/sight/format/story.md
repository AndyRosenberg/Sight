The format is one page of rules a person can hold in their head. A folder per subject, TOML for facts, Markdown for prose, and never the two in one file. The anchor grammar is one line: a path, then a hash, then a kind and a name.

Keeping the contract in a document rather than in code is what lets a second editor implement it. Someone can write a reader that has never seen this repository from that file alone, and when the two disagree the file wins, because the file is what an agent reads.

The implementation in the core crate is one reading of it, not the definition.
