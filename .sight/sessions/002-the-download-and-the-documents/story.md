## What changed

macOS told the first person to download Sight that the file was damaged. It was not. The bundle had no signature at all, and macOS says "damaged" about an unsigned app it cannot vouch for, which reads as a corrupt file rather than an unsigned one. It is now signed on the machine that built it. Gatekeeper still refuses it, because a local signature is not a notarized one, and it now says "unidentified developer", which is a sentence a person can act on.

Three commands the documents named did not exist. I wrote `sight emit`, `sight select`, and `sight resolve` into the contract for phases that had not started, so an agent following the spec would have run commands that failed. The documents now say which phase each one belongs to, and a test reads the contract and asks the binary about every verb and flag it finds, so the next one cannot drift.

`sight install` put one name on the path and left the window behind, and `sight app` looked for that window beside the path it was invoked through rather than the path it actually lives at. Both fixed, and the install now links both names.

## Why it went that way

The download bug and the document bug are one bug. Each was a promise the software did not keep, and neither showed from inside the repository: we built the binary on our own machines, and we read the documents already knowing what was true.

The parity test is the durable half of that. A document that names a command the binary does not have is not a documentation problem, it is a broken instruction, and the only way to keep it fixed is to make the build ask.

The signing decision was smaller than it looks. A real certificate needs an Apple developer account and a notarization step in CI, and neither is worth it before anyone has used the app. An ad-hoc signature is one line of configuration and it removes the word "damaged" from the first thing a person sees.

## What is left

The x86_64 macOS job was cancelled twice in a row after waiting ten minutes for a runner, so the release has one Mac download rather than two. The window header still shows a placeholder mark where the logo belongs. Only seven edges in this bundle carry prose, so the mechanism is proven and the coverage is not.
