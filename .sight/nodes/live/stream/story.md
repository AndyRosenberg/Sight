`listen` binds one socket per workspace and reads newline-delimited envelopes from it. The reader is the long-lived half and the writer is one shot: `sight emit` connects, writes a line, and leaves, which is the direction the language server protocol uses and `emacsclient` has used for decades.

Nothing here waits on a clock. The thread waits on a connection, so a burst of writes arrives as a burst of connections and the window coalesces them into one read. A dropped line leaves the workspace correct on disk and only the picture slightly behind, because the files are the truth and an event is a doorbell.

The window rebinds when it opens another folder, one socket at a time. Two sockets would mean an event meant for one bundle arriving at a window showing another, and a confidently wrong picture is worse than a stale one.
