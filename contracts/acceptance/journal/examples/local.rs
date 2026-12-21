#![forbid(unsafe_code)]
//! One synthetic offline job. Run with cargo run -p journal --example local --frozen.
use configuration::JournalConfig;
use events::Subscription;
use foundation::{cancellation::CancellationSource, limits::Limit};
use resources::Pool;
use runtime::{execute, Gate};
use scheduler::{Job, Scheduler};
use std::{
    fs,
    time::{Duration, Instant},
};
use storage::Journal;

fn main() {
    let dir = std::env::temp_dir().join(format!("zip-local-demo-{}", std::process::id()));
    fs::create_dir(&dir).expect("create fresh demo directory");
    {
        let config = JournalConfig::resolve(
            &[
                ("storage.max_record_bytes", 256),
                ("storage.max_transaction_operations", 3),
                ("events.max_subscriber_queue_items", 1),
                ("offline", 1),
            ],
            128,
            Limit::inclusive(256),
            true,
        )
        .expect("valid offline policy");
        assert!(config.offline());
        let create = |name: &str| {
            Journal::create(&dir.join(name), config.record(), config.operations())
                .expect("create demo journal")
        };
        let claims = create("claims");
        let launches = create("launches");
        let results = create("results");
        let pool = Pool::new(Limit::inclusive(4096), 1024).unwrap();
        let stop = CancellationSource::new(1);
        let workspace = [1; 16];
        let mut queue = Scheduler::restore(
            &claims,
            &[workspace],
            Limit::inclusive(1),
            Limit::inclusive(10),
        )
        .unwrap();
        queue
            .enqueue(Job {
                id: [2; 16],
                workspace,
                bytes: 1024,
                deadline: Instant::now() + Duration::from_secs(10),
                cancel: stop.token(),
            })
            .unwrap();
        let budget = |bytes| bytes <= 256;
        let dispatch = queue.claim(&pool, budget).unwrap().unwrap();
        let task = dispatch.job;
        let gate = Gate {
            deadline: task.deadline,
            cancel: &task.cancel,
            authorized: &|| true,
        };
        let count = execute(&launches, dispatch.reservation, &gate, budget, |_| {
            assert_eq!(pool.available(), 2048);
            "Local jobs can run offline.".split_whitespace().count()
        })
        .unwrap();
        assert_eq!(pool.available(), 3072);
        let encoded = u64::try_from(count).unwrap().to_be_bytes();
        results
            .insert(task.id, task.id, task.id, &encoded, budget)
            .unwrap();
        let mut reader =
            Subscription::new(&results, 0, config.queue(), Limit::inclusive(1)).unwrap();
        let entry = reader.poll(|| true).unwrap().unwrap();
        let words = u64::from_be_bytes(entry.bytes.try_into().unwrap());
        assert_eq!(words, 5);
        assert!(reader.acknowledge(entry.sequence));
        println!(
            "Offline job counted {words} words. Event {} acknowledged. {} bytes available.",
            reader.cursor(),
            pool.available()
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
