//! Synthetic consumer boundary only. A public view cannot grant execution.
#![forbid(unsafe_code)]
pub type Key = [u8; 16];
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct AgentId {
    pub workspace: Key,
    pub assignment: Key,
    pub principal: Key,
    pub instance: Key,
    pub epoch: u64,
}
pub struct ManifestView<'a> {
    pub role: &'a str,
    pub digest: [u8; 32],
    pub model: Key,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lifecycle {
    Registered,
    Ready,
    Busy,
    Suspended,
    Draining,
    Stopped,
}
pub struct StateView {
    pub id: AgentId,
    pub revision: u64,
    pub lifecycle: Lifecycle,
}
pub enum AgentError {
    CapabilityDenied,
    InvalidRole,
    MailboxFull,
    AgentStopped,
    DelegationLimit,
    LeaseLost,
    Cancelled,
    UnsupportedModel,
    Conflict,
    OutcomeUnknown,
}
pub struct GrantRef(Key);
impl GrantRef {
    pub fn reference(&self) -> &Key {
        &self.0
    }
}
pub struct TaskRef(pub Key);
pub struct ReceiptRef(pub Key);
pub trait Dispatch: Send + Sync {
    fn dispatch(
        &self,
        agent: AgentId,
        expected_revision: u64,
        task: TaskRef,
        grant: &GrantRef,
    ) -> Result<ReceiptRef, AgentError>;
}
mod mailbox {
    #[allow(dead_code)]
    pub(crate) struct Mailbox;
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Session {
        owner: AgentId,
        model: Key,
        marker: u8,
    }
    impl Session {
        fn query(&self, caller: AgentId, epoch: u64, model: Key) -> Option<u8> {
            (self.owner == caller && caller.epoch == epoch && self.model == model)
                .then_some(self.marker)
        }
    }
    #[test]
    fn context() {
        let model = [7; 16];
        let a = AgentId {
            workspace: [1; 16],
            assignment: [2; 16],
            principal: [3; 16],
            instance: [4; 16],
            epoch: 1,
        };
        let b = AgentId {
            instance: [5; 16],
            ..a
        };
        let sessions = [
            Session {
                owner: a,
                model,
                marker: 10,
            },
            Session {
                owner: b,
                model,
                marker: 20,
            },
        ];
        std::thread::scope(|s| {
            for (caller, marker) in [(a, 10), (b, 20)] {
                let cache = &sessions;
                s.spawn(move || {
                    let query = |epoch| {
                        cache
                            .iter()
                            .filter_map(|entry| entry.query(caller, epoch, model))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(query(1), [marker]);
                    assert!(query(2).is_empty());
                });
            }
        });
    }
    #[test]
    fn permissions() {
        for revoke_first in [false, true] {
            let mut epoch = 1;
            let mut intent = None;
            let mut calls = 0;
            let claim = |epoch: u64, requested: u8, intent: &mut Option<u64>, calls: &mut usize| {
                let approved = 0b01;
                if epoch != 1 || requested & !approved != 0 || intent.is_some() {
                    return false;
                }
                *intent = Some(1);
                *calls += 1;
                true
            };
            assert!(!claim(epoch, 0b11, &mut intent, &mut calls));
            if revoke_first {
                epoch += 1
            }
            assert_eq!(claim(epoch, 1, &mut intent, &mut calls), !revoke_first);
            if !revoke_first {
                epoch += 1
            }
            assert!(!claim(epoch, 1, &mut intent, &mut calls));
            assert_eq!(calls, usize::from(!revoke_first));
            assert_eq!(intent, (!revoke_first).then_some(1));
        }
    }
}
