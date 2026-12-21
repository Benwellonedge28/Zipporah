#![forbid(unsafe_code)]
//! Linux-only offline acceptance runner for a trusted private directory.
#[cfg(target_os = "linux")]
mod linux {
    use foundation::{cancellation::CancellationSource, limits::Limit};
    use resources::Pool;
    use runtime::{execute, Gate};
    use scheduler::retry::{Decision, Effect, Failure, Outcome, Policy, RetryLog};
    use scheduler::{Job, Scheduler};
    use std::{
        fs::{self, File, TryLockError},
        io::Read,
        os::unix::fs::DirBuilderExt,
        path::Path,
        time::{Duration, Instant},
    };
    use storage::{Id, Journal};
    type Result<T> = std::result::Result<T, &'static str>;
    const MAX: u64 = 128;
    const TTL: u64 = 360000; // centiseconds
    const BUSY: &str = "queue busy";
    const IO: &str = "journal operation failed, check status before resubmitting";
    const BAD: &str = "invalid queue record";
    const USAGE: &str = "expected init DIR | submit DIR ID < input | run DIR | status DIR ID";

    fn clock() -> Option<(String, u64)> {
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .ok()?
            .trim()
            .to_owned();
        if boot.len() != 36 || !boot.is_ascii() {
            return None;
        }
        let uptime = fs::read_to_string("/proc/uptime").ok()?;
        let (s, f) = uptime.split_whitespace().next()?.split_once('.')?;
        if f.len() != 2 {
            return None;
        }
        Some((
            boot,
            s.parse::<u64>()
                .ok()?
                .checked_mul(100)?
                .checked_add(f.parse().ok()?)?,
        ))
    }
    fn remaining(row: &[u8], now: Option<(String, u64)>) -> Option<Duration> {
        let (boot, t) = now?;
        if row.get(..36)? != boot.as_bytes() {
            return None;
        }
        let start = u64::from_be_bytes(row.get(36..44)?.try_into().ok()?);
        let ticks = TTL.checked_sub(t.checked_sub(start)?)?;
        (ticks > 0).then(|| Duration::from_millis(ticks * 10))
    }
    fn scan(j: &Journal, results: bool) -> Result<Vec<storage::Entry>> {
        let mut rows = Vec::new();
        while let Some(e) = j.next(rows.len() as u64).map_err(|_| IO)? {
            if e.sequence > MAX * ATTEMPTS
                || e.key != e.transaction
                || (!results && e.key != e.event)
            {
                return Err(BAD);
            }
            rows.push(e);
        }
        Ok(rows)
    }
    fn lock(dir: &Path) -> Result<File> {
        let file = File::open(dir).map_err(|_| "cannot open directory")?;
        for delay in [0, 10, 20, 40, 80] {
            std::thread::sleep(Duration::from_millis(delay));
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::WouldBlock) => continue,
                Err(_) => return Err("directory locking unavailable"),
            }
        }
        Err(BUSY)
    }
    const ATTEMPTS: u64 = 3;
    const WAIT: u64 = 500;
    const LIFE: u64 = TTL * 10;
    fn elapsed(data: &[u8]) -> Result<u64> {
        let left = remaining(data, clock()).ok_or("deadline unavailable")?;
        Ok(LIFE - left.as_millis() as u64)
    }
    // The low half is the original job ID. First attempts retain the v1 key.
    fn attempt(job: Id, n: u64) -> Id {
        (u128::from_be_bytes(job) | (u128::from(n - 1) << 64)).to_be_bytes()
    }
    // Attempts occupy high halves 0..=2. Reserve the top bit for a
    // single terminal event per job, regardless of which attempt finishes.
    fn terminal(job: Id) -> Id {
        (u128::from_be_bytes(job) | (1u128 << 127)).to_be_bytes()
    }
    fn publish(
        results: &Journal,
        ticket: Id,
        event: Id,
        data: &[u8],
        gate: &Gate<'_>,
    ) -> Result<()> {
        let interrupt = std::env::var("ZIP_QUEUE_FIXTURE_INTERRUPT").unwrap_or_default();
        results
            .insert_guarded(
                ticket,
                ticket,
                event,
                data,
                |size| size <= 2048,
                || {
                    if interrupt == "staged" {
                        std::process::exit(81)
                    }
                    gate.check().is_ok()
                },
            )
            .map_err(|_| IO)?;
        if interrupt == "committed" {
            std::process::exit(82)
        }
        Ok(())
    }
    fn retry(dir: &Path, job: Id, n: u64, failed_at: u64) -> Result<Decision> {
        let path = dir.join(format!("retry-{}", u128::from_be_bytes(job)));
        let create = n == 1 && !path.try_exists().map_err(|_| IO)?;
        let open = if create {
            Journal::create
        } else {
            Journal::open
        };
        let mut journal =
            open(&path, Limit::inclusive(2048), Limit::inclusive(3)).map_err(|_| IO)?;
        if create {
            File::open(dir).and_then(|d| d.sync_all()).map_err(|_| IO)?;
        }
        let mut log = RetryLog {
            journal: &mut journal,
            job,
            deadline_ms: LIFE,
            scan_limit: ATTEMPTS,
            policy: Policy {
                max_attempts: ATTEMPTS,
                assignment_cap: ATTEMPTS,
                base_ms: WAIT,
                backoff_cap_ms: WAIT,
                jitter_ms: 0,
            },
        };
        log.decide(
            Outcome {
                attempt: attempt(job, n),
                dispatched: n,
                failure: Failure::Transient,
                released: true,
                effect: Effect::NoneCommitted,
            },
            failed_at,
            |_| None,
            |size| size <= 2048,
        )
        .map_err(|_| IO)
    }
    pub fn run() -> Result<()> {
        let mut resume = None;
        loop {
            let mut next = None;
            step(resume, &mut next)?;
            let Some((job, delay)) = next else {
                return Ok(());
            };
            // Release all journals and the directory lock before waiting.
            std::thread::sleep(Duration::from_millis(delay));
            resume = Some(job);
        }
    }
    fn step(resume: Option<Id>, next: &mut Option<(Id, u64)>) -> Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let [op, path, rest @ ..] = args.as_slice() else {
            return Err(USAGE);
        };
        let mut input = String::new();
        let id: Id = match (op.as_str(), rest) {
            ("init" | "run", []) => [0; 16],
            ("submit" | "status", [n]) => {
                let value = n.parse::<u64>().map_err(|_| USAGE)?;
                if value == 0 || value.to_string() != *n {
                    return Err(USAGE);
                }
                if op == "submit" {
                    std::io::stdin()
                        .take(1025)
                        .read_to_string(&mut input)
                        .map_err(|_| "expected UTF-8")?;
                    if input.len() > 1024 {
                        return Err("input exceeds 1024 bytes");
                    }
                }
                u128::from(value).to_be_bytes()
            }
            _ => return Err(USAGE),
        };
        let dir = Path::new(path);
        if op == "init" {
            fs::DirBuilder::new()
                .mode(0o700)
                .create(dir)
                .map_err(|_| "need fresh directory")?
        }
        let _lock = lock(dir)?;
        let open = if op == "init" {
            Journal::create
        } else {
            Journal::open
        };
        let journal = |name: &str| {
            open(&dir.join(name), Limit::inclusive(2048), Limit::inclusive(3)).map_err(|_| IO)
        };
        let jobs = journal("jobs")?;
        let claims = journal("claims")?;
        let launches = journal("launches")?;
        let results = journal("results")?;
        if op == "init" {
            _lock.sync_all().map_err(|_| IO)?;
            return Ok(());
        }
        let rows = scan(&jobs, false)?;
        let budget = |size| size <= 2048;
        if op == "submit" {
            if let Some(old) = rows.iter().find(|e| e.key == id) {
                if old.bytes.get(44..) != Some(input.as_bytes()) {
                    return Err("job ID conflict");
                }
                println!("replay {}", old.sequence);
                return Ok(());
            }
            if rows.len() >= MAX as usize {
                return Err("queue full");
            }
            let (boot, t) = clock().ok_or("clock unavailable")?;
            let data = [boot.as_bytes(), &t.to_be_bytes(), input.as_bytes()].concat();
            let seq = jobs.insert(id, id, id, &data, budget).map_err(|_| IO)?;
            println!("submitted {seq}");
            return Ok(());
        }
        let claimed = scan(&claims, false)?;
        let launched = scan(&launches, false)?;
        let done = scan(&results, true)?;
        for row in rows {
            let key = row.key;
            if op == "status" && key != id {
                continue;
            }
            if resume.is_some_and(|job| job != key) {
                continue;
            }
            let mut n = 1;
            let state = loop {
                let ticket = attempt(key, n);
                let claim = claimed.iter().any(|r| r.key == ticket);
                let launch = launched.iter().any(|r| r.key == ticket);
                if let Some(result) = done.iter().find(|r| r.key == ticket) {
                    if !claim || !launch {
                        return Err(BAD);
                    }
                    // Pre-upgrade records used the ticket as event even for terminal outcomes.
                    if result.event != ticket && result.event != terminal(key) {
                        return Err(BAD);
                    }
                    if result.bytes.len() == 8 {
                        let count = u64::from_be_bytes(
                            result.bytes.as_slice().try_into().map_err(|_| BAD)?,
                        );
                        break format!("completed {count}");
                    }
                    let stamp = result.bytes.strip_prefix(b"transient").ok_or(BAD)?;
                    let failed = u64::from_be_bytes(stamp.try_into().map_err(|_| BAD)?);
                    if failed >= LIFE {
                        return Err(BAD);
                    }
                    if n == ATTEMPTS || failed + WAIT >= LIFE {
                        break "failed".to_owned();
                    }
                    if result.event != ticket {
                        return Err(BAD);
                    }
                    let following = attempt(key, n + 1);
                    if claimed
                        .iter()
                        .chain(&launched)
                        .chain(&done)
                        .any(|e| e.key == following)
                    {
                        n += 1;
                        continue;
                    }
                    let Ok(now) = elapsed(&row.bytes) else {
                        break "expired_or_clock_unknown".to_owned();
                    };
                    if now < failed {
                        return Err(BAD);
                    }
                    if op == "status" {
                        break if now < failed + WAIT {
                            "retry_wait"
                        } else {
                            "retry_ready"
                        }
                        .to_owned();
                    }
                    // A crash between saving the outcome and recording the decision
                    // replays the original failure time with deterministic zero jitter.
                    let Decision::WaitUntil(wake) = retry(dir, key, n, failed)? else {
                        return Err(BAD);
                    };
                    if wake > now {
                        *next = Some((key, wake - now));
                        return Ok(());
                    }
                    n += 1;
                    // The previous result proves release and no committed effects.
                    // The next iteration must still check claim and launch fences.
                    continue;
                }
                if claim || launch {
                    break "recovery_required".to_owned();
                }
                let base = Instant::now();
                let Some(left) = remaining(&row.bytes, clock()) else {
                    break "expired_or_clock_unknown".to_owned();
                };
                if op == "status" {
                    break "pending".to_owned();
                }
                let failures = match std::env::var("ZIP_QUEUE_FIXTURE_FAILURES") {
                    Ok(v) => v
                        .parse::<u64>()
                        .map_err(|_| "invalid fixture failure count")?,
                    Err(_) => 0,
                };
                let text = std::str::from_utf8(row.bytes.get(44..).ok_or(BAD)?).map_err(|_| BAD)?;
                let workspace = [1; 16];
                let stop = CancellationSource::new(1);
                let pool = Pool::new(Limit::inclusive(4096), 1024).map_err(|_| BAD)?;
                let mut queue = Scheduler::restore(
                    &claims,
                    &[workspace],
                    Limit::inclusive(1),
                    Limit::inclusive(MAX * ATTEMPTS),
                )
                .map_err(|_| IO)?;
                queue
                    .enqueue(Job {
                        id: ticket,
                        workspace,
                        bytes: 1024,
                        deadline: base + left,
                        cancel: stop.token(),
                    })
                    .map_err(|_| "enqueue failed")?;
                let valid = || remaining(&row.bytes, clock()).is_some();
                if !valid() {
                    return Err("deadline unavailable");
                }
                let d = queue
                    .claim(&pool, budget)
                    .map_err(|_| IO)?
                    .ok_or("no dispatch")?;
                let gate = Gate {
                    deadline: d.job.deadline,
                    cancel: &d.job.cancel,
                    authorized: &valid,
                };
                let count = execute(&launches, d.reservation, &gate, budget, |_| {
                    (n > failures).then(|| text.split_whitespace().count() as u64)
                })
                .map_err(|_| "check job status")?;
                if !valid() {
                    return Err("deadline unavailable");
                }
                if pool.available() != 3072 {
                    return Err("reservation still active");
                }
                if let Some(count) = count {
                    publish(&results, ticket, terminal(key), &count.to_be_bytes(), &gate)?;
                    println!("completed {} {count}", u128::from_be_bytes(key));
                    return Ok(());
                }
                let failed = elapsed(&row.bytes)?;
                let record = [b"transient".as_slice(), &failed.to_be_bytes()].concat();
                let exhausted = n == ATTEMPTS || failed + WAIT >= LIFE;
                let event = if exhausted { terminal(key) } else { ticket };
                publish(&results, ticket, event, &record, &gate)?;
                if exhausted {
                    println!("failed {}", u128::from_be_bytes(key));
                    return Ok(());
                }
                match retry(dir, key, n, failed)? {
                    Decision::WaitUntil(wake) => {
                        *next = Some((key, wake - failed));
                        println!("retry {} {n}", u128::from_be_bytes(key));
                    }
                    Decision::Stop => println!("failed {}", u128::from_be_bytes(key)),
                    _ => return Err(BAD),
                }
                return Ok(());
            };
            if op == "status" {
                println!("{state}");
                return Ok(());
            }
        }
        if op == "status" {
            return Err("unknown job");
        }
        println!("idle");
        Ok(())
    }
    #[test]
    fn deadline_continuity() {
        let boot = "a".repeat(36);
        let row = [boot.as_bytes(), &10u64.to_be_bytes()].concat();
        assert_eq!(
            remaining(&row, Some((boot.clone(), TTL + 9))),
            Some(Duration::from_millis(10))
        );
        for now in [
            None,
            Some(("b".repeat(36), 10)),
            Some((boot.clone(), 9)),
            Some((boot, TTL + 10)),
        ] {
            assert_eq!(remaining(&row, now), None)
        }
    }
}
#[cfg(target_os = "linux")]
fn main() -> Result<(), &'static str> {
    linux::run()
}
#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), &'static str> {
    Err("requires Linux")
}
