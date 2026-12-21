#![forbid(unsafe_code)]
//! Validated projection of normalized configuration for the local journal.
use foundation::limits::Limit;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unknown,
    Duplicate,
    Missing,
    Invalid,
    Denied,
    Oversize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalConfig {
    record: Limit,
    operations: Limit,
    queue: Limit,
    offline: bool,
}
impl JournalConfig {
    /// Caller supplies the observed layer size and the previously authorized bound.
    pub fn resolve(
        fields: &[(&str, u64)],
        layer_bytes: u64,
        cap: Limit,
        mandatory_offline: bool,
    ) -> Result<Self, Error> {
        cap.check(layer_bytes).map_err(|_| Error::Oversize)?;
        let mut values = [None; 4];
        for &(field, value) in fields {
            let index = match field {
                "storage.max_record_bytes" => 0,
                "storage.max_transaction_operations" => 1,
                "events.max_subscriber_queue_items" => 2,
                "offline" => 3,
                _ => return Err(Error::Unknown),
            };
            if values[index].replace(value).is_some() {
                return Err(Error::Duplicate);
            }
        }
        let [Some(record), Some(ops), Some(queue), offline] = values else {
            return Err(Error::Missing);
        };
        if record == 0 || ops == 0 || queue == 0 {
            return Err(Error::Invalid);
        }
        let offline = match offline {
            Some(0) => false,
            Some(1) | None => true,
            _ => return Err(Error::Invalid),
        };
        if mandatory_offline && !offline {
            return Err(Error::Denied);
        }
        Ok(Self {
            record: Limit::inclusive(record),
            operations: Limit::inclusive(ops),
            queue: Limit::inclusive(queue),
            offline,
        })
    }
    pub fn record(self) -> Limit {
        self.record
    }
    pub fn operations(self) -> Limit {
        self.operations
    }
    pub fn queue(self) -> Limit {
        self.queue
    }
    pub fn offline(self) -> bool {
        self.offline
    }
    /// Stable numeric projection for digesting by the composition root.
    pub fn canonical(self) -> [u8; 25] {
        let mut out = [0; 25];
        for (slot, value) in out[..24].as_chunks_mut::<8>().0.iter_mut().zip([
            self.record,
            self.operations,
            self.queue,
        ]) {
            *slot = value.ceiling().to_be_bytes();
        }
        out[24] = u8::from(self.offline);
        out
    }
}
