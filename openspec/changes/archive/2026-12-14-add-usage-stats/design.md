## Context

Float needs a minimal usage signal without disclosing local media or paths.

## Decisions

Generate a random persisted UUID, construct payloads only from fixed feature names, and send on a background thread with a bounded timeout. Persist opt-out and timestamp across cache resets. Do not retry failed pings.

## Risks / Trade-offs

The install ID permits counting distinct installations; disclose it and provide an opt-out. The app attempts the launch ping before the notice is displayed, as specified.
