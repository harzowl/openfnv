use super::*;

fn three() -> (Arena<i32>, Handle<i32>, Handle<i32>, Handle<i32>) {
    let mut arena = Arena::new();
    let first = arena.insert(1);
    let second = arena.insert(2);
    let third = arena.insert(3);

    (arena, first, second, third)
}

#[test]
fn inserts_and_reads_in_order() {
    let mut arena = Arena::new();
    let first = arena.insert("first");
    let second = arena.insert("second");

    assert_eq!(arena.get(first), Some(&"first"));
    assert_eq!(arena.get(second), Some(&"second"));
    assert_eq!(arena.len(), 2);
    assert!(!arena.is_empty());
}

#[test]
fn iterates_in_insertion_order() {
    let (arena, first, second, third) = three();

    let order: Vec<_> = arena.iter().map(|entry| entry.handle).collect();

    assert_eq!(order, [first, second, third]);
}

#[test]
fn remove_invalidates_the_handle_and_keeps_order() {
    let (mut arena, first, second, third) = three();

    assert_eq!(arena.remove(second), Some(2));
    assert_eq!(arena.get(second), None);
    assert_eq!(arena.len(), 2);
    assert_eq!(
        arena
            .iter()
            .map(|entry| *entry.value.get())
            .collect::<Vec<_>>(),
        [1, 3]
    );
    assert_eq!(
        arena.iter().map(|entry| entry.handle).collect::<Vec<_>>(),
        [first, third]
    );
}

#[test]
fn removing_twice_returns_none() {
    let mut arena = Arena::new();
    let handle = arena.insert(1);

    assert_eq!(arena.remove(handle), Some(1));
    assert_eq!(arena.remove(handle), None);
}

#[test]
fn a_forged_generation_does_not_read_the_value() {
    let mut arena = Arena::new();
    let handle = arena.insert(1);
    let forged = Handle {
        arena: handle.arena,
        slot: handle.slot,
        generation: handle.generation + 1,
        marker: PhantomData,
    };

    assert_eq!(arena.get(forged), None);
    assert_eq!(arena.remove(forged), None);
}

#[test]
fn a_handle_from_another_arena_does_not_read_a_value() {
    let mut first = Arena::new();
    let mut second = Arena::new();
    let handle = first.insert(1);
    second.insert(2);

    assert_eq!(second.get(handle), None);
}

#[test]
fn default_arena_is_empty() {
    let arena: Arena<u8> = Arena::default();

    assert!(arena.is_empty());
    assert_eq!(arena.len(), 0);
}
