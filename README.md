# ovvc-utils

The foundation workspace for ovvc. It holds every crate that touches neither a
user interface nor a media device, so the daemon, the server and the SDK can
share one copy of the identity, signed-event, store, transport and wire types.

Crates: `ovvc-core`, `ovvc-erasure`, `ovvc-crypto`, `ovvc-config`,
`ovvc-store`, `ovvc-nat`, `ovvc-media`, `ovvc-control`, `ovvc-ipc`,
`ovvc-client-api`, `ovvc-remote`, `ovvc-net`.

Nothing here depends on a crate in another repository.

## Checkout layout

This workspace is consumed by sibling repositories through path dependencies.
Clone the four repositories as siblings:

```
OVVC/
  ovvc/          open-voice-video-chat
  ovvc-utils/    this repository
  ovvc-server/
  ovvc-sdk/
```

`ovvc/Cargo.toml` refers to `../ovvc-utils/crates/<crate>`. A different layout
will not resolve.

## History

The crates were copied from `open-voice-video-chat` at commit `14c69a8`
(2026-12-19). The file history up to that commit remains in that repository;
this repository starts from the split.

## Licence

GPL-3.0-or-later. See `LICENSE`.
