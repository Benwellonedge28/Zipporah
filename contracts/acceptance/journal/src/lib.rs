#![forbid(unsafe_code)]
#[cfg(test)]
mod tests {
    use configuration::{Error as ConfigError, JournalConfig};
    use events::Subscription;
    use foundation::limits::Limit;
    use std::{
        cell::Cell,
        env, fs,
        path::Path,
        process::{self, Command},
    };
    use storage::{Error, Journal};
    const INPUT: [(&str, u64); 3] = [
        ("storage.max_record_bytes", 52),
        ("events.max_subscriber_queue_items", 2),
        ("storage.max_transaction_operations", 3),
    ];
    fn config() -> JournalConfig {
        JournalConfig::resolve(&INPUT, 100, Limit::inclusive(100), true).unwrap()
    }
    #[test]
    fn policy() {
        let limit = Limit::inclusive(100);
        let resolve = |fields: &[(&str, u64)]| JournalConfig::resolve(fields, 100, limit, true);
        let mut fields = INPUT.to_vec();
        fields.reverse();
        assert_eq!(resolve(&fields).unwrap().canonical(), config().canonical());
        assert!(config().offline());
        for (extra, error) in [
            (("offline", 0), ConfigError::Denied),
            (INPUT[0], ConfigError::Duplicate),
            (("other", 2), ConfigError::Unknown),
        ] {
            fields.push(extra);
            assert_eq!(resolve(&fields), Err(error));
            fields.pop();
        }
        assert_eq!(
            JournalConfig::resolve(&INPUT, 101, limit, true),
            Err(ConfigError::Oversize)
        );
    }
    fn open(path: &Path) -> Journal {
        let c = config();
        Journal::open(path, c.record(), c.operations()).unwrap()
    }
    #[test]
    #[ignore = "started by restart"]
    fn interrupt() {
        let path = env::var_os("JOURNAL_TEST_PATH").unwrap();
        let store = open(Path::new(&path));
        let seq = store
            .insert([1; 16], [2; 16], [3; 16], b"data", |_| {
                if env::var("PHASE").unwrap() == "before" {
                    process::exit(41)
                }
                true
            })
            .unwrap();
        assert_eq!(seq, 1);
        process::exit(42)
    }
    #[test]
    fn restart() {
        let dir = env::temp_dir().join(format!("zip-journal-{}", process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("root");
        let c = config();
        drop(Journal::create(&path, c.record(), c.operations()).unwrap());
        assert!(Journal::create(&path, c.record(), c.operations()).is_err());
        for (phase, code) in [("before", 41), ("after", 42)] {
            let status = Command::new(env::current_exe().unwrap())
                .args(["--ignored", "--exact", "tests::interrupt"])
                .env("JOURNAL_TEST_PATH", &path)
                .env("PHASE", phase)
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(code));
            let j = open(&path);
            assert_eq!(j.next(0).unwrap().is_some(), phase == "after");
        }
        let j = open(&path);
        assert_eq!(
            j.insert([1; 16], [2; 16], [3; 16], b"data", |_| panic!()),
            Ok(1)
        );
        assert_eq!(
            j.insert([1; 16], [2; 16], [3; 16], b"diff", |_| true),
            Err(Error::Conflict)
        );
        assert_eq!(
            j.insert([4; 16], [5; 16], [3; 16], b"data", |_| true),
            Err(Error::Conflict)
        );
        assert_eq!(
            j.insert([4; 16], [5; 16], [6; 16], b"large", |_| true),
            Err(Error::Limit)
        );
        assert_eq!(
            j.insert([4; 16], [5; 16], [6; 16], b"next", |_| false),
            Err(Error::Space)
        );
        assert!(j.next(1).unwrap().is_none());
        assert_eq!(
            j.insert([4; 16], [5; 16], [6; 16], b"next", |n| n == 140),
            Ok(2)
        );
        assert!(Subscription::new(&j, 0, c.queue(), Limit::inclusive(0)).is_err());
        let mut reader = Subscription::new(&j, 0, c.queue(), Limit::inclusive(1)).unwrap();
        let live = Cell::new(true);
        assert_eq!(
            reader.poll(|| live.replace(false)),
            Err(events::Error::Denied)
        );
        assert!(!reader.acknowledge(1));
        let first = reader.poll(|| true).unwrap().unwrap();
        assert_eq!(first.bytes, b"data");
        assert_eq!(reader.poll(|| true).unwrap(), Some(first));
        assert!(!reader.acknowledge(2));
        assert!(reader.acknowledge(1));
        let cursor = reader.cursor();
        drop(j);
        let j = open(&path);
        let mut resumed = Subscription::new(&j, cursor, c.queue(), c.queue()).unwrap();
        assert_eq!(resumed.poll(|| true).unwrap().unwrap().bytes, b"next");
        assert!(resumed.acknowledge(2));
        assert_eq!(resumed.poll(|| true).unwrap(), None);
        drop(j);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn competing_writes() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Barrier,
        };
        let dir = env::temp_dir().join(format!("zip-writers-{}", process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("journal");
        let c = config();
        let journal = Journal::create(&path, c.record(), c.operations()).unwrap();
        let admissions = AtomicUsize::new(0);
        let gate = Barrier::new(2);
        for i in 1u8..=32 {
            let attempt = |other: bool| {
                gate.wait();
                let tx = if other && i % 2 == 0 { i + 64 } else { i };
                journal.insert([tx; 16], [i; 16], [i; 16], b"item", |_| {
                    admissions.fetch_add(1, Ordering::SeqCst);
                    true
                })
            };
            let pair = std::thread::scope(|s| {
                let first = s.spawn(|| attempt(false));
                let second = attempt(true);
                [first.join().unwrap(), second]
            });
            let expected = Ok(u64::from(i));
            assert!(pair.contains(&expected));
            if i % 2 == 0 {
                assert!(pair.contains(&Err(Error::Conflict)))
            } else {
                assert_eq!(pair, [expected, Ok(u64::from(i))])
            }
        }
        assert_eq!(admissions.load(Ordering::SeqCst), 32);
        drop(journal);
        let reopened = open(&path);
        for after in 0..32 {
            let row = reopened.next(after).unwrap().unwrap();
            assert_eq!(row.sequence, after + 1);
            assert_eq!(row.event, [u8::try_from(after + 1).unwrap(); 16]);
        }
        assert_eq!(reopened.next(32).unwrap(), None);
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod execution;
