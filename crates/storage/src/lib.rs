#![forbid(unsafe_code)]
//! Experimental insert-only journal. Each store represents one stream.
use foundation::limits::Limit;
use redb::{Database, Durability, ReadableDatabase, ReadableTable, TableDefinition};
use std::path::Path;

pub type Id = [u8; 16];
const META: TableDefinition<&str, u64> = TableDefinition::new("zip_meta");
const ITEMS: TableDefinition<u64, &[u8]> = TableDefinition::new("zip_items");
const TX: TableDefinition<&[u8], u64> = TableDefinition::new("zip_tx");
const KEYS: TableDefinition<&[u8], u64> = TableDefinition::new("zip_keys");
const EVENTS: TableDefinition<&[u8], u64> = TableDefinition::new("zip_events");
const HEADER: usize = 48;
const MAX_BYTES: u64 = 1 << 20;
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Conflict,
    Limit,
    Space,
    Corrupt,
    Unsupported,
    Unavailable,
    OutcomeUnknown,
    Rejected,
}
type Result<T> = std::result::Result<T, Error>;
fn io<T, E>(r: std::result::Result<T, E>) -> Result<T> {
    r.map_err(|_| Error::Unavailable)
}
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub sequence: u64,
    pub transaction: Id,
    pub key: Id,
    pub event: Id,
    pub bytes: Vec<u8>,
}
/// Only an inserted row grants permission for a new handoff.
#[derive(Debug, PartialEq, Eq)]
pub enum Insertion {
    Inserted(u64),
    Replay(u64),
}
pub struct Journal {
    db: Database,
    record: Limit,
    operations: Limit,
}
impl Journal {
    /// Initialize an empty file in an owner-controlled directory, never replace an existing root.
    pub fn create(path: &Path, record: Limit, operations: Limit) -> Result<Self> {
        let file = io(std::fs::File::create_new(path))?;
        drop(file);
        let db = io(Database::create(path))?;
        let mut tx = io(db.begin_write())?;
        io(tx.set_durability(Durability::Immediate))?;
        {
            let mut meta = io(tx.open_table(META))?;
            io(meta.insert("version", 1))?;
            io(meta.insert("head", 0))?;
            io(tx.open_table(ITEMS))?;
            for table in [TX, KEYS, EVENTS] {
                io(tx.open_table(table))?;
            }
        }
        tx.commit().map_err(|_| Error::OutcomeUnknown)?;
        Ok(Self {
            db,
            record,
            operations,
        })
    }
    pub fn open(path: &Path, record: Limit, operations: Limit) -> Result<Self> {
        let db = io(Database::open(path))?;
        let read = io(db.begin_read())?;
        let meta = io(read.open_table(META))?;
        if io(meta.get("version"))?.ok_or(Error::Corrupt)?.value() != 1 {
            return Err(Error::Unsupported);
        }
        io(meta.get("head"))?.ok_or(Error::Corrupt)?;
        io(read.open_table(ITEMS))?;
        for table in [TX, KEYS, EVENTS] {
            io(read.open_table(table))?;
        }
        Ok(Self {
            db,
            record,
            operations,
        })
    }
    /// Admission callback accounts for free space and backend overhead. It must
    /// use an existing reservation and must not block or reenter this writer.
    pub fn insert(
        &self,
        id: Id,
        key: Id,
        event: Id,
        bytes: &[u8],
        admitted: impl FnOnce(u64) -> bool,
    ) -> Result<u64> {
        match self.insert_once(id, key, event, bytes, admitted)? {
            Insertion::Inserted(n) | Insertion::Replay(n) => Ok(n),
        }
    }
    /// Distinguish an original commit from replay under the same writer transaction.
    pub fn insert_once(
        &self,
        id: Id,
        key: Id,
        event: Id,
        bytes: &[u8],
        admitted: impl FnOnce(u64) -> bool,
    ) -> Result<Insertion> {
        self.insert_guarded(id, key, event, bytes, admitted, || true)
    }
    /// Check live permission after staging and immediately before commit.
    /// The guard runs under the writer lock and must not reenter this journal.
    /// Exact replay reads an existing receipt without invoking either callback.
    pub fn insert_guarded(
        &self,
        id: Id,
        key: Id,
        event: Id,
        bytes: &[u8],
        admitted: impl FnOnce(u64) -> bool,
        permit: impl FnOnce() -> bool,
    ) -> Result<Insertion> {
        if [id, key, event].contains(&[0; 16]) {
            return Err(Error::Invalid);
        }
        let size = HEADER.checked_add(bytes.len()).ok_or(Error::Limit)?;
        let n = u64::try_from(size).map_err(|_| Error::Limit)?;
        if n > MAX_BYTES || self.record.check(n).is_err() || self.operations.check(3).is_err() {
            return Err(Error::Limit);
        }
        let mut tx = io(self.db.begin_write())?;
        io(tx.set_durability(Durability::Immediate))?;
        let seq;
        {
            let mut meta = io(tx.open_table(META))?;
            let head = io(meta.get("head"))?.ok_or(Error::Corrupt)?.value();
            let mut items = io(tx.open_table(ITEMS))?;
            let mut ids = io(tx.open_table(TX))?;
            let mut keys = io(tx.open_table(KEYS))?;
            let mut events = io(tx.open_table(EVENTS))?;
            if let Some(old) = io(ids.get(id.as_slice()))? {
                let s = old.value();
                if s == 0 || s > head {
                    return Err(Error::Corrupt);
                }
                let row = io(items.get(s))?.ok_or(Error::Corrupt)?;
                let stored = row.value();
                if stored.len() < HEADER || stored[..16] != id {
                    return Err(Error::Corrupt);
                }
                if stored[16..32] != key || stored[32..48] != event || stored[48..] != *bytes {
                    return Err(Error::Conflict);
                }
                for (table, k) in [(&keys, key), (&events, event)] {
                    if io(table.get(k.as_slice()))?.map(|v| v.value()) != Some(s) {
                        return Err(Error::Corrupt);
                    }
                }
                return Ok(Insertion::Replay(s));
            }
            if io(keys.get(key.as_slice()))?.is_some()
                || io(events.get(event.as_slice()))?.is_some()
            {
                return Err(Error::Conflict);
            }
            seq = head.checked_add(1).ok_or(Error::Limit)?;
            if !admitted(n.checked_add(88).ok_or(Error::Limit)?) {
                return Err(Error::Space);
            }
            let mut row = Vec::new();
            row.try_reserve_exact(size).map_err(|_| Error::Limit)?;
            for part in [id, key, event] {
                row.extend_from_slice(&part)
            }
            row.extend_from_slice(bytes);
            if io(items.insert(seq, row.as_slice()))?.is_some() {
                return Err(Error::Corrupt);
            }
            io(ids.insert(id.as_slice(), seq))?;
            io(keys.insert(key.as_slice(), seq))?;
            io(events.insert(event.as_slice(), seq))?;
            io(meta.insert("head", seq))?;
        }
        if !permit() {
            return Err(Error::Rejected);
        }
        tx.commit().map_err(|_| Error::OutcomeUnknown)?;
        Ok(Insertion::Inserted(seq))
    }
    pub fn next(&self, after: u64) -> Result<Option<Entry>> {
        let read = io(self.db.begin_read())?;
        let head = io(io(read.open_table(META))?.get("head"))?
            .ok_or(Error::Corrupt)?
            .value();
        if after > head {
            return Err(Error::Invalid);
        }
        if after == head {
            return Ok(None);
        }
        let sequence = after.checked_add(1).ok_or(Error::Limit)?;
        let table = io(read.open_table(ITEMS))?;
        let guard = io(table.get(sequence))?.ok_or(Error::Corrupt)?;
        let row = guard.value();
        if row.len() < HEADER {
            return Err(Error::Corrupt);
        }
        let n = u64::try_from(row.len()).map_err(|_| Error::Limit)?;
        if n > MAX_BYTES || self.record.check(n).is_err() {
            return Err(Error::Limit);
        }
        let id = |start: usize| -> Result<Id> {
            row[start..start + 16]
                .try_into()
                .map_err(|_| Error::Corrupt)
        };
        let (transaction, key, event) = (id(0)?, id(16)?, id(32)?);
        for (index, k) in [(TX, transaction), (KEYS, key), (EVENTS, event)] {
            if k == [0; 16]
                || io(io(read.open_table(index))?.get(k.as_slice()))?.map(|v| v.value())
                    != Some(sequence)
            {
                return Err(Error::Corrupt);
            }
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(row.len() - HEADER)
            .map_err(|_| Error::Limit)?;
        bytes.extend_from_slice(&row[HEADER..]);
        Ok(Some(Entry {
            sequence,
            transaction,
            key,
            event,
            bytes,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_row_blocks_replay() {
        let db = Database::builder()
            .create_with_backend(redb::backends::InMemoryBackend::new())
            .unwrap();
        let tx = db.begin_write().unwrap();
        tx.open_table(META).unwrap().insert("head", 2).unwrap();
        tx.open_table(ITEMS).unwrap();
        tx.commit().unwrap();
        let journal = Journal {
            db,
            record: Limit::inclusive(100),
            operations: Limit::inclusive(3),
        };
        assert_eq!(journal.next(0), Err(Error::Corrupt));
        assert_eq!(journal.next(3), Err(Error::Invalid));
    }
}
