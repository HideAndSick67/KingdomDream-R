use super::*;

#[test]
fn popup_choice_matches_session_and_nonce_once() {
    let mut world = World::new();
    let session = world.spawn_empty().id();
    let other = world.spawn_empty().id();
    let mut pending = PendingExits::default();
    pending.by_session.insert(session, Pending { id: 31, marker: other, body: other, mind: other });
    assert!(pending.accept(other, 31).is_none());
    assert!(pending.accept(session, 32).is_none());
    assert_eq!(pending.accept(session, 31).unwrap().body, other);
    assert!(pending.accept(session, 31).is_none());
}
