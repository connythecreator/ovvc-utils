# Known issues

## Reconnect address replacement

`hello_after_restart_replaces_the_old_addresses` in
`crates/ovvc-net/tests/reconnect.rs` is ignored. After a restart, the peer
keeps the pre-restart port beside the new one, so a reconnect can dial a stale
address. The ignored test is the reproduction.
