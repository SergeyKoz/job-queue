#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

/// Owned task used to demonstrate returning a reference into a slice.
pub struct TaskRow {
    /// Job kind owned by this row.
    pub kind: String,
    /// Numeric priority used by the example search.
    pub priority: u8,
    /// Maximum number of attempts printed for a matching task.
    pub max_attempts: u8,
}

/// Three CSV fields borrowed as text from one input line.
pub struct TaskView<'a> {
    /// Trimmed job kind from the first field.
    pub kind: &'a str,
    /// Trimmed priority text from the second field.
    pub priority: &'a str,
    /// Trimmed maximum attempt count from the third field.
    pub max_attempts: &'a str,
}

/// Borrows the kind, priority, and maximum attempts from one comma-separated line.
///
/// Returns [`None`] if the field count differs from three. Each field is trimmed and
/// kept as text, including any nonnumeric values.
pub fn view<'a>(line: &'a str) -> Option<TaskView<'a>> {
    let mut fields = line.split(',').map(str::trim);
    let row = TaskView {
        kind: fields.next()?,
        priority: fields.next()?,
        max_attempts: fields.next()?,
    };
    fields.next().is_none().then_some(row)
}

/// Returns the part before the first underscore, or the whole string if it has no underscore.
fn first_word(s: &str) -> &str {
    s.split('_').next().unwrap_or(s)
}

/// Borrows the first row with the requested priority, or returns [`None`] if none matches.
fn find_by_priority(tasks: &[TaskRow], priority: u8) -> Option<&TaskRow> {
    tasks.iter().find(|task| task.priority == priority)
}

/// Returns the longer input by byte length, choosing the first on a tie.
///
/// The result can only be used while both inputs are available.
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Returns the size in bytes of a value satisfying [`Send`] and `'static`.
///
/// This example uses the ownership bound of [`std::thread::spawn`] and measures
/// the value with [`std::mem::size_of_val`].
fn spawn_job<T: Send + 'static>(job: T) -> usize {
    std::mem::size_of_val(&job)
}

/// Demonstrates borrowed CSV fields, search result lifetimes, and the `'static` bound.
fn main() {
    let literal: &'static str = "email_send";
    let line = String::from(" image_resize , 4 , 3");
    if let Some(v) = view(&line) {
        println!("view: {} {} {}", v.kind, v.priority, v.max_attempts);
    }
    println!("first_word: {}", first_word(literal));
    let tasks = vec![TaskRow {
        kind: String::from("cleanup_expired"),
        priority: 2,
        max_attempts: 1,
    }];
    if let Some(t) = find_by_priority(&tasks, 2) {
        println!("found {} {} {}", t.kind, t.priority, t.max_attempts);
    }
    let a = String::from(literal);
    let b = String::from("cleanup_expired");
    println!("longer: {}", longer(&a, &b));
    println!("spawn String: {}", spawn_job(b));
    println!("spawn literal: {}", spawn_job(literal));
}

/// Checks the borrowed field order and rejects rows with missing or extra fields.
#[test]
fn view_reads_exactly_three_fields() {
    let row = view(" email_send , 6 , 3 ").unwrap();
    assert_eq!(
        (row.kind, row.priority, row.max_attempts),
        ("email_send", "6", "3")
    );
    assert!(view("notification_push,4").is_none());
    assert!(view("cleanup_expired,3,2,unexpected").is_none());
}
