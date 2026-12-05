"""Adding up what the book holds."""

from collections import defaultdict


def totals(entries):
    """Sum the amounts of the entries, one total per currency.

    A book may hold more than one currency, and adding them together would
    invent an exchange rate, so each currency gets its own total.
    """
    sums = defaultdict(int)
    for entry in entries:
        sums[entry["currency"]] += entry["cents"]
    return dict(sums)


def largest(entries):
    """The single biggest entry, or None for an empty book."""
    if not entries:
        return None
    return max(entries, key=lambda entry: entry["cents"])
