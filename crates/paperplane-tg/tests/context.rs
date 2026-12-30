#![cfg(feature = "dispatch")]

use paperplane::{Context, Ctx, Data, Extensions, FromContext, Rejection, dispatch};

fn extractor_name<T: FromContext>() -> &'static str {
    std::any::type_name::<T>()
}

#[test]
fn the_dispatch_feature_exposes_the_same_context_types_through_the_facade() {
    let data: dispatch::Data<u32> = Data::new(7);
    let mut extensions: dispatch::Extensions = Extensions::default();
    extensions.insert(*data);
    assert_eq!(extensions.get::<u32>(), Some(&7));
    assert_eq!(
        extractor_name::<Context>(),
        std::any::type_name::<dispatch::Context>()
    );
    assert_eq!(
        extractor_name::<Ctx<Data<u32>>>(),
        std::any::type_name::<dispatch::Ctx<dispatch::Data<u32>>>()
    );
    let rejection: dispatch::Rejection = Rejection::MissingData { data_type: "u32" };
    assert!(rejection.to_string().contains("Dispatcher::data"));
}
