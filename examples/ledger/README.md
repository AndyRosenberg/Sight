# The ledger

A small Python program and the bundle that describes it. This is the worked
example `docs/agent-spec.md` points at: two domains, five nodes, one feature,
one edge story, and a walk.

The program keeps a book of amounts in a JSON file and prints what the book
adds up to, one total per currency. It is small on purpose — small enough to
read in one sitting, and real enough that every anchor resolves against code
that runs.

```bash
python3 -m ledger.cli add 1250 --currency usd --book /tmp/book.json
python3 -m ledger.cli total --book /tmp/book.json
```

Read the bundle:

```bash
sight check examples/ledger      # zero errors, zero warnings
sight view flow --level 2 examples/ledger
sight brief --feature 000-totals-by-currency examples/ledger
sight app examples/ledger        # the same bundle in the window
```

The flow at level 2 nests the command line around the two things it needs: the
store it appends to, and the totals it reads when someone asks.
