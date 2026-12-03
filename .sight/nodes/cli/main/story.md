Thirteen verbs, no configuration, and the order they are listed in is the argument. `check` judges a bundle, `levels` reports the density of each level, `view` prints one level as text or JSON, `nodes` lists, `show` reads one node, and `serve` puts the same core behind HTTP.

The rest are the acts a person does around a bundle. `init` writes the smallest one that opens, `new` scaffolds a feature, `session` starts and closes an episode of work, `brief` prints what an agent needs to write a story, `app` opens the window, `install` puts the command on the path, and `spec` prints the contract.

The verbs exist in the order a person needs them. `check` first, because a bundle that does not pass is not worth looking at. `view flow --level 2` next, because the fastest way to know whether the map is honest is to read it as text. `serve` last, because a window is a nicer way to read the same answer and should never be the only way.

Flags parse the same way everywhere: `--key value` or `--key=value`, no subcommand-specific dialects, no environment variables that change meaning. A word the binary does not know is an error rather than a shrug, because a command line that quietly ignores `--strict` is a command line that lies about having checked.

`spec` prints the same file a test reads. The contract an agent follows and the document this repository ships cannot drift apart without the test going red.
