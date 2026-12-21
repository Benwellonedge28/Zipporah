#![forbid(unsafe_code)]
use foundation::limits::Limit;
use storage::{Error, Insertion, Journal};

#[test]
fn rejected_staging_leaves_no_indexes_and_terminal_event_is_unique() {
    let dir = std::env::temp_dir().join(format!("publication-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("results");
    let record = Limit::inclusive(256);
    let ops = Limit::inclusive(3);
    let attempt = [1; 16];
    let event = [128; 16];
    {
        let j = Journal::create(&path, record, ops).unwrap();
        assert_eq!(
            j.insert_guarded(attempt, attempt, event, b"result", |_| true, || false),
            Err(Error::Rejected)
        );
        assert!(j.next(0).unwrap().is_none());
    }
    {
        let j = Journal::open(&path, record, ops).unwrap();
        assert_eq!(
            j.insert_guarded(attempt, attempt, event, b"result", |_| true, || true),
            Ok(Insertion::Inserted(1))
        );
    }
    {
        let j = Journal::open(&path, record, ops).unwrap();
        assert_eq!(
            j.insert_guarded(
                attempt,
                attempt,
                event,
                b"result",
                |_| panic!(),
                || panic!()
            ),
            Ok(Insertion::Replay(1))
        );
        assert_eq!(
            j.insert_once([2; 16], [2; 16], event, b"other", |_| true),
            Err(Error::Conflict)
        );
        assert_eq!(
            j.insert_once(attempt, attempt, event, b"other", |_| true),
            Err(Error::Conflict)
        );
        let row = j.next(0).unwrap().unwrap();
        assert_eq!(
            (row.key, row.event, row.bytes),
            (attempt, event, b"result".to_vec())
        );
        assert!(j.next(1).unwrap().is_none());
    }
    std::fs::remove_dir_all(dir).unwrap();
}
