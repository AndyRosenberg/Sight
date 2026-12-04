A walk is a place, so it belongs in the address bar. `?from=` carries the node
the picture starts from, which means a link lands on exactly what the sender saw
and the back button returns to the pipeline.

The same question is asked twice more. `sight view flow --from entry|root|<id>`
draws the walk in a terminal, and `sight serve` takes `from` as a query
parameter. Both go through one function, so the flag and the URL cannot drift
into two different answers about the same bundle.
