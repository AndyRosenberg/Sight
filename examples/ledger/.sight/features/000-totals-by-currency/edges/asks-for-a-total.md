The command line reaches the sum only on the `total` verb. Adding an entry
takes the other branch and never reads `report.total`, so a book can still be
written while the arithmetic is wrong, which is the order of importance: the
record first, the report second.
