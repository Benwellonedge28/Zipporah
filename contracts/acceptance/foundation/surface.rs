//! Compile-only downstream consumer. No service construction or persistence.
#![forbid(unsafe_code)]
use foundation::{
    cancellation::{CancellationSource, CancellationToken},
    contracts::{
        capability::CapabilityDescriptor,
        compatibility::{negotiate, NegotiatedVersion},
        component::ComponentDescriptor,
        lifecycle::Phase,
    },
    identity::{
        generation::{generate, UuidSource},
        namespace::{self, Namespace},
    },
    prelude::{Digest, FoundationError, IdKind, Identifier, Limit, Result, Usage},
    provenance::Provenance,
    types::{
        bounded::BoundedBytes, digest::DigestAlgorithm, duration::DurationMillis,
        quantity::Quantity, timestamp::Timestamp, version::Version,
    },
    validation::{constraints::U64Range, invariant::require},
};
use std::{fmt::Debug, future::Future, hash::Hash, pin::Pin};
use uuid::Uuid;

fn value<T: Copy + Clone + Eq + Debug + Hash>() {}
fn ordered<T: Ord>() {}
fn share<T: Send + Sync>() {}
struct Bytes;
type Count = Quantity<Bytes>;
type Wait<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;
pub fn surface<'a>() {
    value::<IdKind>();
    value::<Identifier>();
    value::<DigestAlgorithm>();
    value::<Digest>();
    value::<DurationMillis>();
    value::<Timestamp>();
    value::<Version>();
    ordered::<Timestamp>();
    ordered::<Version>();
    share::<CancellationSource>();
    share::<CancellationToken>();
    share::<FoundationError>();
    let _: fn(FoundationError) -> &'static str = FoundationError::code;
    let _: fn(IdKind, Uuid) -> Result<Identifier> = Identifier::from_uuid;
    let _: fn(IdKind, &str) -> Result<Identifier> = Identifier::parse;
    let _: fn(&Identifier) -> IdKind = Identifier::kind;
    let _: fn(&Identifier) -> &Uuid = Identifier::as_uuid;
    let _: fn(&mut dyn UuidSource, IdKind) -> Result<Identifier> = generate;
    let _: fn(&str, Limit) -> Result<Namespace> = namespace::parse;
    let _: fn(&Namespace) -> &str = Namespace::as_str;
    let _: fn([u8; 32]) -> Digest = Digest::from_sha256;
    let _: fn(&Digest) -> DigestAlgorithm = Digest::algorithm;
    let _: fn(&Digest) -> &[u8; 32] = Digest::as_bytes;
    let _: fn(&str) -> Result<Digest> = Digest::parse;
    let _: fn(&Digest, &mut [u8; 71]) = Digest::write_tagged;
    let _: fn(&[u8], Limit) -> Result<BoundedBytes> = BoundedBytes::try_copy;
    let _: fn(&BoundedBytes) -> &[u8] = BoundedBytes::as_slice;
    let _: fn(BoundedBytes) -> Vec<u8> = BoundedBytes::into_vec;
    let _: fn(i64, u32) -> Result<Timestamp> = Timestamp::from_unix_parts;
    let _: fn(Timestamp) -> (i64, u32) = Timestamp::unix_parts;
    let _: fn(u64) -> DurationMillis = DurationMillis::new;
    let _: fn(DurationMillis) -> u64 = DurationMillis::get;
    let _: fn(DurationMillis, DurationMillis) -> Result<DurationMillis> =
        DurationMillis::checked_add;
    let _: fn(DurationMillis) -> std::time::Duration = DurationMillis::as_std;
    let _: fn(u64) -> Count = Count::new;
    let _: fn(Count) -> u64 = Count::get;
    let _: fn(Count, Count) -> Result<Count> = Count::checked_add;
    let _: fn(&str) -> Result<Version> = Version::parse;
    let _: fn(Version, Version) -> Option<NegotiatedVersion> = negotiate;
    let _: fn(&CapabilityDescriptor<'a>, &CapabilityDescriptor<'a>) -> bool =
        CapabilityDescriptor::supports;
    let _: fn(&Phase) -> bool = Phase::is_terminal;
    let _: fn(u64) -> Limit = Limit::inclusive;
    let _: fn(Limit) -> u64 = Limit::ceiling;
    let _: fn(Limit, u64) -> Result<()> = Limit::check;
    let _: fn(Limit, u64) -> Result<Usage> = Usage::new;
    let _: fn(Usage) -> u64 = Usage::remaining;
    let _: fn(&mut Usage, u64) -> Result<()> = Usage::charge;
    let _: fn(u64, u64) -> Result<U64Range> = U64Range::new;
    let _: fn(&U64Range, u64) -> Result<()> = U64Range::check;
    let _: fn(bool, FoundationError) -> Result<()> = require;
    let _: fn(usize) -> CancellationSource = CancellationSource::new;
    let _: fn(&CancellationSource) -> CancellationToken = CancellationSource::token;
    let _: fn(&CancellationSource) -> Result<bool> = CancellationSource::cancel;
    let _: fn(&CancellationToken) -> Result<bool> = CancellationToken::is_cancelled;
    let _: for<'b> fn(&'b CancellationToken) -> Wait<'b> = CancellationToken::cancelled;
}
pub fn fields<'a>(descriptor: ComponentDescriptor<'a>, record: Provenance) {
    let _: (&'a Namespace, Version, &'a [CapabilityDescriptor<'a>]) =
        (descriptor.id, descriptor.version, descriptor.capabilities);
    let _: (Identifier, Digest, Timestamp) =
        (record.source, record.revision_digest, record.observed_at);
}
