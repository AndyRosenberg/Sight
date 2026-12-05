`main` is the whole surface of the tool. It reads the arguments, opens the book, and either appends the amount someone typed or prints the totals as JSON. It returns an exit code and never raises on a missing book, because an empty book is a valid starting point.

`build_parser` holds the shape of the command so a test can ask for it without running anything. The `--book` flag defaults to `book.json` in the working directory, which is what a person expects from a tool they ran in a folder.
