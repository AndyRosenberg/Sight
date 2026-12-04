## What changed

You can read the picture from a start now. A bundle names two of them — `[walk] entry`, the click a person takes, and `[walk] root`, the table that holds everything — and the flow ranks its boxes by hop distance from whichever one you press. The boxes it cannot reach stay on the page and go pale. The pipeline is still there, and pressing the active start again returns to it.

A condition stopped being bare text. Each `when` is a pill on its arrow, sized to its sentence, slid until it clears everything already placed, and painted above the boxes so a caption is never under one. Clicking the pill opens the story of that arrow, and a legend says what a dashed line means.

The checker stopped guessing. An anchor that names a symbol the file does not have is a warning rather than silence; an anchor that climbs out of the workspace is an error, because the window has no way to open it; a top-level key in `workspace.toml` that nothing reads is named instead of ignored; a `when` with no story behind it is a warning.

Sessions became a place you can walk back through. The picker lists the eight most recent with dates and beat counts, "All sessions" opens an index grouped by feature, and `?session=` is in the address bar. A session the app started used to arrive with no date, because the app wrote `started_unix` and the loader read `started`.

## Why it went that way

The walk is the answer to a question the pipeline could not answer. The pipeline ranks a box by its furthest input, so its first column is where data enters the machine. That is true and it is not what a reader asks. A reader asks what the thing they clicked does, and the pipeline puts that box somewhere in the middle with no beginning they recognise. Ranking by hops from a named start answers the question, and it does it without inventing importance: a box is in the third row because three arrows separate it from the start, and a reader can count them.

The ranking ignores arrow direction on purpose. A click's consequences run both ways — the handler calls the service, and the handler is what called the service — so a rank that followed arrows would exile half of every story to a trailing column and call it unimportant.

The first version raised the level to the origin's own depth so that the origin got drawn. That was wrong, and a screenshot showed it: pressing "from the click" on the domain level jumped into modules and drew a wide, unreadable diamond. The slice now promotes the origin to the deepest box the level draws, so level one ranks domains from the domain the click lives in, and the level you chose stays the level you get.

The pills and the walk share a cause. Both were things the format could already say and the picture could not show, and in both cases the fix was to draw the fact where a person is already looking rather than to add a panel that repeats it.

## What is left

Only a handful of edges carry prose, so the pill has more to say than the bundle currently says. An arrow is reachable by mouse only; an outgoing-edge list in the node pane is the honest fix. The `web` domain had no edge leaving it until this session, which is why the walk from the click stopped at seven boxes — a domain map that only knows its own modules cannot draw a call that leaves.
