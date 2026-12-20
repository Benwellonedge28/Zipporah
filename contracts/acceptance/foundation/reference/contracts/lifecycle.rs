pub enum Phase {
    Created,
    Ready,
    Running,
    Draining,
    Stopped,
    Failed,
}
impl Phase {
    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Stopped | Self::Failed)
    }
}
