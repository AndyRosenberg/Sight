`editor.buffer` is the authority for a file's text. It stores the path, language, version, dirty flag, line endings, and a content hash. Saves write to a temp file and rename, then update the hash.

Before writing, it checks the hash on disk. If another process changed the file, the save becomes a conflict instead of a silent overwrite. The buffer never assumes it is the only writer. That assumption is what makes agent edits safe to review.
