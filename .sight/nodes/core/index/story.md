The index is the model rearranged for questions. Nodes become a flat array of fixed-size records; strings move into one buffer and are referred to by offset. Every lookup the views need — by id, by kind, by depth, by parent — is a scan over that array or a slice of it, which is fast enough that nothing above this file needs a cache.

The string arena is the part that has to be right. Each interned string ends with a zero byte, so a read is a slice from an offset to the next zero. Without the terminator, a read returns the string plus everything interned after it, and the symptom is a title that grows every time the bundle grows. That bug shipped once, in this repository, and it is the reason the arena is a separate type with one job.

The index stores depth instead of deriving it, because depth is the level system's whole input: level 1 is every node whose id has one segment, level 2 is two, and the index answers that with a range per depth instead of a filter per query.
