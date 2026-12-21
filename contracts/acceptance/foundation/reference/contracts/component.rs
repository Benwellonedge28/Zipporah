pub struct ComponentDescriptor<'a> {
    pub id: &'a super::super::identity::namespace::Namespace,
    pub version: crate::types::version::Version,
    pub capabilities: &'a [super::capability::CapabilityDescriptor<'a>],
}
