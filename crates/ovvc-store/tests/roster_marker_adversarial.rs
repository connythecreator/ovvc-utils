//! A founder's roster marker must match the roster it freezes.
//!
//! Before the fix, a legacy `MemberJoined` imported below the marker lamport
//! stayed in the roster while the founder-signed marker listed only the
//! genuine members. The marker was stored verbatim and the injected author
//! was admitted. The marker is the founder's snapshot, so it must equal the
//! roster at the marker's position.

use ovvc_core::{GuildId, Identity, Storage};
use ovvc_store::Store;
use tempfile::tempdir;

fn identity(seed: u8) -> Identity {
    Identity::from_seed([seed; 32])
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn a_legacy_join_not_in_the_founder_marker_is_refused() {
    let dir = tempdir().unwrap();
    let owner = identity(1);
    let server = identity(2);
    let sock = identity(3);
    let id = GuildId([31; 32]);

    // One shared prefix: the owner's guild and the server's join. Clone it so
    // the genuine marker's `prev` points at the same owner head in both stores.
    let base = dir.path().join("base");
    std::fs::create_dir_all(&base).unwrap();
    let mut store = Store::open(&base).unwrap();
    store
        .create_guild_with_id(id, "test", "owner", &owner)
        .unwrap();
    store
        .append_member_joined(id, "server", &server)
        .unwrap();
    drop(store);

    let genuine_root = dir.path().join("genuine");
    let forged_root = dir.path().join("forged");
    copy_dir(&base, &genuine_root);
    copy_dir(&base, &forged_root);

    // The genuine marker: owner plus the server, no sock.
    let mut genuine = Store::open(&genuine_root).unwrap();
    let marker = genuine
        .adopt_roster(id, &owner)
        .unwrap()
        .expect("first adoption returns the marker");
    drop(genuine);

    // The forged store: the shared prefix, an injected sock, then the genuine
    // marker. The sock's join is legal pre-marker, but not in the snapshot.
    let mut forged = Store::open(&forged_root).unwrap();
    forged.append_member_joined(id, "sock", &sock).unwrap();

    let error = forged.import_event(marker).unwrap_err().to_string();
    assert!(
        error.contains("roster adoption marker"),
        "the marker was accepted with an injected member: {error}"
    );
}
