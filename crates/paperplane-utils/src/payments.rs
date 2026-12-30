use paperplane_client::{Bot, EditUserStarSubscription, RefundStarPayment, Request};
use paperplane_types::{LabeledPrice, SuccessfulPayment, UserId};

pub const STARS: &str = "XTR";
pub const STAR_SUBSCRIPTION_PERIOD: i64 = 2_592_000;

#[must_use]
pub fn stars(label: impl Into<String>, amount: impl Into<i64>) -> [LabeledPrice; 1] {
    [LabeledPrice::new(label, amount)]
}

pub trait SuccessfulPaymentExt {
    fn is_stars(&self) -> bool;

    fn is_subscription(&self) -> bool;

    fn refund(&self, bot: &Bot, user_id: impl Into<UserId>) -> Request<RefundStarPayment>;

    fn cancel_subscription(
        &self,
        bot: &Bot,
        user_id: impl Into<UserId>,
    ) -> Request<EditUserStarSubscription>;

    fn restore_subscription(
        &self,
        bot: &Bot,
        user_id: impl Into<UserId>,
    ) -> Request<EditUserStarSubscription>;
}

impl SuccessfulPaymentExt for SuccessfulPayment {
    fn is_stars(&self) -> bool {
        self.currency == STARS
    }

    fn is_subscription(&self) -> bool {
        self.subscription_expiration_date.is_some()
    }

    fn refund(&self, bot: &Bot, user_id: impl Into<UserId>) -> Request<RefundStarPayment> {
        bot.refund_star_payment(user_id, self.telegram_payment_charge_id.clone())
    }

    fn cancel_subscription(
        &self,
        bot: &Bot,
        user_id: impl Into<UserId>,
    ) -> Request<EditUserStarSubscription> {
        bot.edit_user_star_subscription(user_id, self.telegram_payment_charge_id.clone(), true)
    }

    fn restore_subscription(
        &self,
        bot: &Bot,
        user_id: impl Into<UserId>,
    ) -> Request<EditUserStarSubscription> {
        bot.edit_user_star_subscription(user_id, self.telegram_payment_charge_id.clone(), false)
    }
}
