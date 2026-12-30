use std::any::type_name;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;
use std::task::Poll;

use paperplane_types::{CallbackData, CallbackQuery};

use super::{Filter, FilterExpr, FilterOutcome, FilterResult};
use crate::{Context, Extensions};

type Predicate<T> = Arc<dyn Fn(&T) -> bool + Send + Sync>;

pub struct TypedCallback<T> {
    predicates: Vec<Predicate<T>>,
    marker: PhantomData<fn() -> T>,
}

impl<T> fmt::Debug for TypedCallback<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TypedCallback")
            .field("callback_type", &type_name::<T>())
            .field("predicates", &self.predicates.len())
            .finish()
    }
}

impl<T> Clone for TypedCallback<T> {
    fn clone(&self) -> Self {
        Self {
            predicates: self.predicates.clone(),
            marker: PhantomData,
        }
    }
}

pub fn callback<T: CallbackData>() -> FilterExpr<TypedCallback<T>> {
    FilterExpr::new(TypedCallback {
        predicates: Vec::new(),
        marker: PhantomData,
    })
}

impl<T: CallbackData> FilterExpr<TypedCallback<T>> {
    #[must_use = "the returned filter includes the predicate"]
    pub fn when(mut self, predicate: impl Fn(&T) -> bool + Send + Sync + 'static) -> Self {
        self.filter.predicates.push(Arc::new(predicate));
        self
    }
}

impl<T: CallbackData> Filter<CallbackQuery> for TypedCallback<T> {
    fn check(
        &self,
        event: &CallbackQuery,
        _: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            Poll::Ready((|| {
                let Some(data) = event.data.as_deref() else {
                    return Ok(FilterOutcome::Rejected);
                };
                let Some(parsed) = T::unpack(data)? else {
                    return Ok(FilterOutcome::Rejected);
                };
                if !self.predicates.iter().all(|predicate| predicate(&parsed)) {
                    return Ok(FilterOutcome::Rejected);
                }
                let mut extensions = Extensions::default();
                extensions.insert(parsed);
                Ok(FilterOutcome::Matched(extensions))
            })())
        })
    }
}
