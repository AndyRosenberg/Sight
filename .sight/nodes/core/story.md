The core is a Rust library with no window, no socket, and no opinion about who is asking. It loads a bundle into a model, flattens the model into an index, coarsens the index into levels, places one level, and cuts a slice out of it. Each of those is a file with one job, and the order they are listed in is the order the data flows.

It owns no state between calls. A request arrives, the crate reads the bundle on disk, produces an answer, and remembers nothing. That is slower than a cache and it is the reason the answer can always be explained: what you see is what the files say, right now, with no layer that might be holding an older copy.

`check` lives here too, because a bundle's opinion of itself belongs next to the code that reads it. The command line and the window are both thin clients of this crate; neither contains a rule about what a bundle means.
