# 0016. Prose names its actor

Status: accepted

## The problem

A story said: "The mail is queued after the transaction commits." It is grammatical, it is true, and it is useless. The reader cannot tell whether the queue is written by the controller, by a background job, or by the database trigger, and cannot tell who "commits" is. The two facts the sentence existed to carry — the notifier queues, we commit — were the two facts it dropped.

This is passive voice, and it is the default shape of machine-written prose, because a model summarizing code sees the object of each operation and not the hand performing it. A standard that says "use active voice" in a bullet does not fix it. Every writer believes they are already doing it, and a reviewer reading for sense will not notice the missing actor, because the sentence still parses.

## The decision

`sight check` detects the shape mechanically and refuses it. Active: actor, verb, target. Passive: a form of *be* — `is`, `are`, `was`, `were`, `be`, `been`, `being`, `am` — followed by a past participle.

The checker carries a list of participles whose actor matters. The list includes the irregular ones (`written`, `sent`, `built`, `told`, `taken`, `read`, `shown`, `lost`, `found`) because a rule that only matches `-ed` catches half of English and the other half is the half people write. Adverbs are skipped between the auxiliary and the participle, so "is quietly dropped" is still caught.

A participle followed by `by` is an error: the actor is right there, and the sentence put it last. A participle with no actor is a warning, because some of those are states rather than actions and the checker cannot tell. Both are reported against the file and the sentence, so the fix is a rewrite and not a hunt.

Headings and table rows are skipped. A heading is a label, not a sentence, and a table row is a fact; neither has an actor to name. Code spans and fences are skipped for the same reason. Everything else in a story, an edge, a beat, a session, or a `when` string is a sentence and gets the rule.

## The cost

The checker has opinions about English it cannot fully justify. "The file is gone" is a state and passes; "the file is stored" is an action and fails. "It is written" is fine when the thing is a document and wrong when the thing is a function, and the checker cannot tell the difference, so the writer sometimes has to restructure a sentence that was already clear.

That cost is worth paying once per sentence. The alternative is what the standard had before: a rule everyone agreed with and nobody applied, in the one place where a missing actor removes the only information the code cannot supply.
