"""The command line: add an entry, print the totals."""

import argparse
import json

from ledger.store import Store
from ledger.total import totals


def build_parser():
    parser = argparse.ArgumentParser(prog="ledger")
    parser.add_argument("--book", default="book.json")
    sub = parser.add_subparsers(dest="command", required=True)

    add = sub.add_parser("add")
    add.add_argument("cents", type=int)
    add.add_argument("--currency", default="usd")

    sub.add_parser("total")
    return parser


def main(argv=None):
    args = build_parser().parse_args(argv)
    store = Store(args.book)

    if args.command == "add":
        store.add({"cents": args.cents, "currency": args.currency})
        return 0

    print(json.dumps(totals(store.entries()), indent=2, sort_keys=True))
    return 0
