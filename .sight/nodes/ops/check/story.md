A map is only worth reading if it cannot quietly rot. This runs the same two commands a person runs before committing — the format's tests and this repository's own checker — on every push and every pull request, on Linux and on macOS, and it fails the build on anything either of them says.

The second half matters more than the first. The tests prove the format does what it claims; `sight check .` proves that this repository's own bundle still describes this repository. A commit that renames a file and forgets the node that anchors it is exactly the kind of lie the checker exists to catch, and catching it here means nobody has to remember to look.

Clippy runs with warnings denied. That is not tidiness for its own sake: a lint that is allowed to accumulate is a lint nobody reads, and the day it would have caught something real it is lost in forty lines of noise.
