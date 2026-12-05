The wrong fix is the one every ledger reaches for: pick a rate, convert, print one number. The rate would have to come from somewhere, and the somewhere would have to be right on the day of the purchase rather than the day of the report, so the tool would be quietly rewriting history every time someone asked what they spent.

Bucketing keeps the tool honest and costs almost nothing. The loop already visited each entry; it now visits a dictionary keyed by the currency the entry carries. The command line prints the dictionary as JSON, which a person can read and a script can parse.
