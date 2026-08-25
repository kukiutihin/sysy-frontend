use super::*;

#[test]
fn compute_begins_simple() {
    let content = b"hello\nmister\nskib";
    let m = compute_begins(content);

    assert_eq!(Some(&(0usize, 5usize)), m.get(&1usize));
    assert_eq!(Some(&(6usize, 12usize)), m.get(&2usize));
    assert_eq!(Some(&(13usize, 16usize)), m.get(&3usize));
    assert_eq!(None, m.get(&4usize));
}

#[test]
fn compute_begins_advance() {
    let content = b"\nhello\n\n";
    let m = compute_begins(content);

    assert_eq!(Some(&(0usize, 0usize)), m.get(&1usize));
    assert_eq!(Some(&(1usize, 6usize)), m.get(&2usize));
    assert_eq!(Some(&(7usize, 7usize)), m.get(&3usize));
    assert_eq!(None, m.get(&4usize));
}
