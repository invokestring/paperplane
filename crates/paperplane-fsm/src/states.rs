#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an FSM state group",
    note = "implement States for the state enum or derive States with the macros and fsm features"
)]
pub trait States: Sized + Send + Sync + 'static {
    fn group_name() -> &'static str;

    fn state_name(&self) -> &'static str;

    fn from_state_name(name: &str) -> Option<Self>;
}
