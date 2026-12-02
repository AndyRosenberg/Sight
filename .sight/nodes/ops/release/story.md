A release is a folder of files a stranger can run, and a machine that has never seen the laptop builds it. Three targets, because the machines people actually have are an Apple Silicon laptop, an Intel one, and Linux.

The job builds the command line first and stages it beside the app as a sidecar, so the app that ships can run `sight check` on whatever folder it is pointed at without the user installing anything. The same binary is attached to the release on its own, because most of what Sight does is useful in a terminal and an agent does not need a window to read a bundle.

The release is a draft. A tag that publishes itself is a tag nobody looked at, and the first thing to check is that the app opens on a folder with no bundle in it.
