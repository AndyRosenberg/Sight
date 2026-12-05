"""Entries on disk, one JSON file per book."""

import json
from pathlib import Path


class Store:
    """The entries of one book, read and written as one JSON file."""

    def __init__(self, path):
        self.path = Path(path)

    def entries(self):
        """Every entry, oldest first. A book that does not exist yet is empty."""
        if not self.path.exists():
            return []
        return json.loads(self.path.read_text())

    def add(self, entry):
        """Append one entry and write the whole book back."""
        entries = self.entries()
        entries.append(entry)
        self.path.write_text(json.dumps(entries, indent=2))
        return entry
