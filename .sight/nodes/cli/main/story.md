Six verbs, no configuration, and the order they are listed in is the argument. `check` judges a bundle, `levels` reports the density of each level, `view` prints one level as text or JSON, `nodes` lists, `show` reads one node, and `serve` puts the same core behind HTTP.

The verbs exist in the order a person needs them. `check` first, because a bundle that does not pass is not worth looking at. `view flow --level 2` next, because the fastest way to know whether the map is honest is to read it as text. `serve` last, because a window is a nicer way to read the same answer and should never be the only way.

Flags parse the same way everywhere: `--key value` or `--key=value`, no subcommand-specific dialects, no environment variables that change meaning. A command line that can be predicted from `--help` is part of the protocol being usable.
