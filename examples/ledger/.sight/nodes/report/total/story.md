`totals` walks the entries once, adds each amount to a bucket named by its currency, and returns the buckets. Amounts are integer cents, so the sum is exact and there is no rounding rule to argue about; a currency that appears once still gets a bucket, because a total of one is a total.

`largest` answers the other question a person asks of a book: which single entry moved the most. It returns None for an empty book instead of raising, so a caller can print "nothing yet" without a special case.
