A release is the one run nobody can take back, so it asks the checker first. The workflow starts on a tag and on a manual dispatch, and only the tag path reaches the publish step; a dispatch builds the bundles and stops.

The check is not a courtesy. A tag can be moved onto a commit whose bundle fails, and the downloads would then ship a format the app cannot read. The guard turns that into a red run and no release page.
