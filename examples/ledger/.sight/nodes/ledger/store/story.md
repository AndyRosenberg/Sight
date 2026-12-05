The book is a JSON file and the whole file is the unit of work. `entries` reads it, `add` appends one entry to that list and writes the file back, and nothing in between holds a lock, a cursor, or a half-written state.

A book that does not exist reads as an empty list rather than raising, because the first thing anyone does with a ledger is start one. `add` returns the entry it wrote so a caller can print it without a second read.
