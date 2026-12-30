use std::fmt;

use paperplane_dispatch::filters::{FilterExpr, FilterResult};
use paperplane_dispatch::{Context, Filter, FilterOutcome, HandlerError, Rejection};

use crate::States;
use crate::extension::StorageContext;

#[derive(Clone, Copy)]
pub struct StateFilter<S> {
    state: Option<S>,
}

impl<S: States> fmt::Debug for StateFilter<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("StateFilter");
        if let Some(state) = &self.state {
            debug.field("state", &state.state_name());
        } else {
            debug.field("group", &S::group_name());
        }
        debug.finish()
    }
}

pub fn state<S: States>(state: S) -> FilterExpr<StateFilter<S>> {
    FilterExpr::new(StateFilter { state: Some(state) })
}

pub fn state_in<S: States>() -> FilterExpr<StateFilter<S>> {
    FilterExpr::new(StateFilter { state: None })
}

#[derive(Debug, Clone, Copy)]
pub struct NoStateFilter;

pub fn no_state() -> FilterExpr<NoStateFilter> {
    FilterExpr::new(NoStateFilter)
}

impl<E: Sync + ?Sized, S: States> Filter<E> for StateFilter<S> {
    async fn check(&self, _event: &E, context: &Context) -> FilterResult {
        let StateLookup::Loaded(state) = load_state(context).await? else {
            return Ok(FilterOutcome::Rejected);
        };
        let matches = match &self.state {
            Some(expected) => state.as_deref() == Some(expected.state_name()),
            None => state
                .as_deref()
                .is_some_and(|state| S::from_state_name(state).is_some()),
        };
        Ok(matches.into())
    }
}

impl<E: Sync + ?Sized> Filter<E> for NoStateFilter {
    async fn check(&self, _event: &E, context: &Context) -> FilterResult {
        Ok(matches!(load_state(context).await?, StateLookup::Loaded(None)).into())
    }
}

enum StateLookup {
    MissingIdentity,
    Loaded(Option<String>),
}

async fn load_state(context: &Context) -> Result<StateLookup, HandlerError> {
    let storage = StorageContext::registered(context)?;
    let key = match storage.key(context) {
        Ok(key) => key,
        Err(Rejection::MissingField { .. }) => return Ok(StateLookup::MissingIdentity),
        Err(error) => return Err(error.into()),
    };
    Ok(StateLookup::Loaded(storage.storage.get_state(&key).await?))
}
