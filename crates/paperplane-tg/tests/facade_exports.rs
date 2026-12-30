use std::any::TypeId;

use paperplane::client;
use paperplane::prelude::*;

fn same_type<A: 'static, B: 'static>() -> bool {
    TypeId::of::<A>() == TypeId::of::<B>()
}

#[test]
fn the_root_names_every_client_type_a_public_signature_returns() {
    assert!(same_type::<paperplane::BotBuilder, client::BotBuilder>());
    assert!(same_type::<paperplane::DraftWatch, client::DraftWatch>());
    assert!(same_type::<
        paperplane::CallbackAnswerWatch,
        client::CallbackAnswerWatch,
    >());
    assert!(same_type::<paperplane::InvalidToken, client::InvalidToken>());
    assert!(same_type::<
        paperplane::BotFromEnvError,
        client::BotFromEnvError,
    >());
    assert!(same_type::<paperplane::Environment, client::Environment>());
}

#[test]
fn the_prelude_names_the_same_client_types_as_the_root() {
    assert!(same_type::<Bot, paperplane::Bot>());
    assert!(same_type::<BotBuilder, paperplane::BotBuilder>());
    assert!(same_type::<
        CallbackAnswerWatch,
        paperplane::CallbackAnswerWatch,
    >());
}

#[test]
fn the_prelude_leaves_the_standard_result_in_place() {
    let parsed: Result<i64, std::num::ParseIntError> = "42".parse();
    assert_eq!(parsed.unwrap(), 42);
    let aliased: paperplane::Result<i64> = "42".parse::<i64>().map_err(Into::into);
    assert_eq!(aliased.unwrap(), 42);
}

#[cfg(feature = "throttle")]
#[test]
fn the_prelude_names_the_throttle_types_as_the_root() {
    assert!(same_type::<Throttle, paperplane::Throttle>());
    assert!(same_type::<Rate, paperplane::Rate>());
    assert!(same_type::<InvalidRate, paperplane::InvalidRate>());
    assert!(Rate::per_second(5).is_ok());
}

#[cfg(feature = "i18n")]
#[test]
fn the_prelude_names_the_i18n_argument_as_the_root() {
    assert!(same_type::<Argument, paperplane::Argument>());
    assert_eq!(Argument::from("Иван"), Argument::from("Иван".to_owned()));
}

#[cfg(feature = "fsm")]
#[test]
fn the_root_names_the_broadcast_types_as_the_prelude() {
    assert!(same_type::<paperplane::Broadcast, Broadcast>());
    assert!(same_type::<paperplane::BroadcastError, BroadcastError>());
    assert!(same_type::<paperplane::BroadcastFailure, BroadcastFailure>());
    assert!(same_type::<paperplane::BroadcastReport, BroadcastReport>());
}

#[cfg(feature = "fsm")]
#[derive(Debug, PartialEq, Eq)]
enum Signup {
    Name,
}

#[cfg(feature = "fsm")]
impl States for Signup {
    fn group_name() -> &'static str {
        "Signup"
    }

    fn state_name(&self) -> &'static str {
        "Name"
    }

    fn from_state_name(name: &str) -> Option<Self> {
        (name == "Name").then_some(Self::Name)
    }
}

#[cfg(feature = "fsm")]
fn group_name_of<S: States>() -> &'static str {
    S::group_name()
}

#[cfg(feature = "fsm")]
#[test]
fn the_prelude_exposes_the_states_trait_next_to_its_derive() {
    assert_eq!(group_name_of::<Signup>(), "Signup");
    assert_eq!(Signup::from_state_name("Name"), Some(Signup::Name));
    assert_eq!(Signup::Name.state_name(), "Name");
}

#[cfg(feature = "utils")]
fn pays_in_stars<P: paperplane::SuccessfulPaymentExt>(payment: &P) -> bool {
    payment.is_stars()
}

#[cfg(feature = "utils")]
#[test]
fn the_root_exposes_the_guest_module_and_the_payment_extension() {
    let answer = paperplane::guest::text("Ответ гостя");
    let answer = serde_json::to_value(answer).unwrap();
    assert_eq!(answer["title"], "Ответ гостя");
    let payment: SuccessfulPayment = serde_json::from_value(serde_json::json!({
        "currency": "XTR",
        "total_amount": 100,
        "invoice_payload": "donate:100",
        "telegram_payment_charge_id": "charge-1",
        "provider_payment_charge_id": "provider-1"
    }))
    .unwrap();
    assert!(pays_in_stars(&payment));
}
