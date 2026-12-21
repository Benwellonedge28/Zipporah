pub struct CapabilityDescriptor<'a> {
    pub name: &'a crate::identity::namespace::Namespace,
    pub version: crate::types::version::Version,
}
impl CapabilityDescriptor<'_> {
    pub fn supports(&self, requested: &Self) -> bool {
        self.name.as_str() == requested.name.as_str()
            && self.version.major == requested.version.major
            && self.version.minor >= requested.version.minor
    }
}
