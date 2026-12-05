## Before

The tool recorded what a person spent and printed the list back. Answering "what have I spent this month" meant reading every line and doing the arithmetic in your head, which is the job the tool was supposed to take.

## Pressure

A single running total is the obvious answer and the wrong one. Books in this shape collect amounts from a trip, and a trip crosses currencies. One number would have to convert, and a converter needs a rate, a date, and a decision about which date — three things a ledger of amounts has no business knowing.

## Decision

`report.total` sums the entries into one bucket per currency and returns the buckets. Nothing converts. A book with one currency gets one number, which is what most books are, and a book with three gets three numbers and no lie.

The command line asks for the sum only when the person asks for it. Recording an expense never touches the arithmetic, so a broken total cannot cost someone a record.

## Cost

A reader who wants one number for a mixed book has to add the buckets themselves, and the tool will not stop them from adding dollars to euros in their head. That is the same arithmetic they were doing before, now with the parts the tool can do already done.
