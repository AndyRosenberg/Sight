The canvas reads the graph and never the files. A graph is already nodes and typed edges with no opinion about pixels, so the canvas can be replaced by any drawing library without touching the loader, and the graph can be tested without a window.

The read is a borrow, not a copy: the canvas draws the graph the caller handed it and keeps nothing after the frame. That is what lets a live update swap the graph under a running canvas without the canvas holding a stale edge.
