The gate is the only reader of the bundle that can refuse a change. It runs `sight check --strict` on every push, which is the same answer the app shows and the same answer the agent is told to satisfy.

Its job is to make the three readers agree. If the app accepts a bundle the gate rejects, one of them is wrong, and the gate is the one that decides.

The workflow file is planned, not written. The node exists first so the obligation is visible before the convenience of skipping it.
