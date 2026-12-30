/// Contains information about the affiliate that received a commission via this transaction.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct AffiliateInfo {
    /// _Optional_. The bot or the user that received an affiliate commission if it was received by a bot or a user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_user: Option<crate::User>,
    /// _Optional_. The chat that received an affiliate commission if it was received by a chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_chat: Option<crate::Chat>,
    /// The number of Telegram Stars received by the affiliate for each 1000 Telegram Stars received by the bot from referred users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
    pub commission_per_mille: i64,
    /// Integer amount of Telegram Stars received by the affiliate from the transaction, rounded to 0; can be negative for refunds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
    pub amount: i64,
    /// _Optional_. The number of 1/1000000000 shares of Telegram Stars received by the affiliate; from -999999999 to 999999999; can be negative for refunds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#affiliateinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}
/// This object contains basic information about an invoice.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Invoice {
    /// Product name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
    pub title: String,
    /// Product description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
    pub description: String,
    /// Unique bot deep-linking parameter that can be used to generate this invoice
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
    pub start_parameter: String,
    /// Three-letter ISO 4217 [currency](https://core.telegram.org/bots/payments#supported-currencies) code, or “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
    pub currency: String,
    /// Total price in the _smallest units_ of the currency (integer, **not** float/double). For example, for a price of `US$ 1.45`, `total_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#invoice)
    pub total_amount: i64,
}
/// This object represents a portion of the price for goods or services.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct LabeledPrice {
    /// Portion label
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
    pub label: String,
    /// Price of the product in the _smallest units_ of the [currency](https://core.telegram.org/bots/payments#supported-currencies) (integer, **not** float/double). For example, for a price of `US$ 1.45` pass `amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
    pub amount: i64,
}
impl LabeledPrice {
    /// This object represents a portion of the price for goods or services.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
    #[must_use]
    pub fn new(label: impl Into<String>, amount: impl Into<i64>) -> Self {
        Self {
            label: label.into(),
            amount: amount.into(),
        }
    }
    /// Portion label
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
    #[must_use]
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }
    /// Price of the product in the _smallest units_ of the [currency](https://core.telegram.org/bots/payments#supported-currencies) (integer, **not** float/double). For example, for a price of `US$ 1.45` pass `amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#labeledprice)
    #[must_use]
    pub fn amount(mut self, value: impl Into<i64>) -> Self {
        self.amount = value.into();
        self
    }
}
/// This object represents information about an order.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#orderinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct OrderInfo {
    /// _Optional_. User name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#orderinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// _Optional_. User's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#orderinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// _Optional_. User email
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#orderinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// _Optional_. User shipping address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#orderinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<crate::ShippingAddress>,
}
/// This object contains information about a paid media purchase.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaPurchased {
    /// User who purchased the media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
    pub from: crate::User,
    /// Bot-specified paid media payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
    pub paid_media_payload: String,
}
/// This object contains information about an incoming pre-checkout query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PreCheckoutQuery {
    /// Unique query identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    pub id: String,
    /// User who sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    pub from: crate::User,
    /// Three-letter ISO 4217 [currency](https://core.telegram.org/bots/payments#supported-currencies) code, or “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    pub currency: String,
    /// Total price in the _smallest units_ of the currency (integer, **not** float/double). For example, for a price of `US$ 1.45`, `total_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    pub total_amount: i64,
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    pub invoice_payload: String,
    /// _Optional_. Identifier of the shipping option chosen by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// _Optional_. Order information provided by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<crate::OrderInfo>,
}
/// This object contains basic information about a refunded payment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RefundedPayment {
    /// Three-letter ISO 4217 [currency](https://core.telegram.org/bots/payments#supported-currencies) code, or “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90). Currently, always “XTR”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
    pub currency: String,
    /// Total refunded price in the _smallest units_ of the currency (integer, **not** float/double). For example, for a price of `US$ 1.45`, `total_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
    pub total_amount: i64,
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
    pub invoice_payload: String,
    /// Telegram payment identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
    pub telegram_payment_charge_id: String,
    /// _Optional_. Provider payment identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundedpayment)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_payment_charge_id: Option<String>,
}
/// This object describes the state of a revenue withdrawal operation. Currently, it can be one of
///
/// - [RevenueWithdrawalStatePending](https://core.telegram.org/bots/api#revenuewithdrawalstatepending)
///  - [RevenueWithdrawalStateSucceeded](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
///  - [RevenueWithdrawalStateFailed](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstate)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RevenueWithdrawalState {
    /// The withdrawal is in progress.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatepending)
    Pending(Box<crate::RevenueWithdrawalStatePending>),
    /// The withdrawal succeeded.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
    Succeeded(Box<crate::RevenueWithdrawalStateSucceeded>),
    /// The withdrawal failed and the transaction was refunded.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed)
    Failed(Box<crate::RevenueWithdrawalStateFailed>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for RevenueWithdrawalState {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl RevenueWithdrawalState {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("failed") => serde_json::from_value(value).map(Self::Failed),
            Some("pending") => serde_json::from_value(value).map(Self::Pending),
            Some("succeeded") => serde_json::from_value(value).map(Self::Succeeded),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::RevenueWithdrawalStatePending> for RevenueWithdrawalState {
    fn from(value: crate::RevenueWithdrawalStatePending) -> Self {
        Self::Pending(Box::new(value))
    }
}
impl From<crate::RevenueWithdrawalStateSucceeded> for RevenueWithdrawalState {
    fn from(value: crate::RevenueWithdrawalStateSucceeded) -> Self {
        Self::Succeeded(Box::new(value))
    }
}
impl From<crate::RevenueWithdrawalStateFailed> for RevenueWithdrawalState {
    fn from(value: crate::RevenueWithdrawalStateFailed) -> Self {
        Self::Failed(Box::new(value))
    }
}
/// The withdrawal failed and the transaction was refunded.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RevenueWithdrawalStateFailed {
    /// Type of the state, always “failed”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed)
    #[serde(rename = "type")]
    pub kind: String,
}
/// The withdrawal is in progress.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatepending)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RevenueWithdrawalStatePending {
    /// Type of the state, always “pending”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatepending)
    #[serde(rename = "type")]
    pub kind: String,
}
/// The withdrawal succeeded.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RevenueWithdrawalStateSucceeded {
    /// Type of the state, always “succeeded”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
    #[serde(rename = "type")]
    pub kind: String,
    /// Date the withdrawal was completed in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
    pub date: crate::UnixTime,
    /// An HTTPS URL that can be used to see transaction details
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded)
    pub url: String,
}
/// This object represents a shipping address.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ShippingAddress {
    /// Two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) country code
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub country_code: String,
    /// State, if applicable
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub state: String,
    /// City
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub city: String,
    /// First line for the address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub street_line1: String,
    /// Second line for the address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub street_line2: String,
    /// Address post code
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingaddress)
    pub post_code: String,
}
/// This object represents one shipping option.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ShippingOption {
    /// Shipping option identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    pub id: String,
    /// Option title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    pub title: String,
    /// List of price portions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    pub prices: Vec<crate::LabeledPrice>,
}
impl ShippingOption {
    /// This object represents one shipping option.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            prices: prices.into_iter().map(Into::into).collect(),
        }
    }
    /// Shipping option identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Option title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// List of price portions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingoption)
    #[must_use]
    pub fn prices(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        self.prices = value.into_iter().map(Into::into).collect();
        self
    }
}
/// This object contains information about an incoming shipping query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ShippingQuery {
    /// Unique query identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    pub id: String,
    /// User who sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    pub from: crate::User,
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    pub invoice_payload: String,
    /// User-specified shipping address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    pub shipping_address: crate::ShippingAddress,
}
/// Describes a Telegram Star transaction. Note that if the buyer initiates a chargeback with the payment provider from whom they acquired Stars (e.g., Apple, Google) following this transaction, the refunded Stars will be deducted from the bot's balance. This is outside of Telegram's control.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StarTransaction {
    /// Unique identifier of the transaction. Coincides with the identifier of the original transaction for refund transactions. Coincides with _`SuccessfulPayment`.`telegram_payment_charge_id`_ for successful incoming payments from users.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    pub id: String,
    /// Integer amount of Telegram Stars transferred by the transaction
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    pub amount: i64,
    /// _Optional_. The number of 1/1000000000 shares of Telegram Stars transferred by the transaction; from 0 to 999999999
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
    /// Date the transaction was created in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    pub date: crate::UnixTime,
    /// _Optional_. Source of an incoming transaction (e.g., a user purchasing goods or services, Fragment refunding a failed withdrawal). Only for incoming transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<crate::TransactionPartner>,
    /// _Optional_. Receiver of an outgoing transaction (e.g., a user for a purchase refund, Fragment for a withdrawal). Only for outgoing transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransaction)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver: Option<crate::TransactionPartner>,
}
/// Contains a list of Telegram Star transactions.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#startransactions)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StarTransactions {
    /// The list of transactions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#startransactions)
    #[serde(default)]
    pub transactions: Vec<crate::StarTransaction>,
}
/// This object contains basic information about a successful payment. Note that if the buyer initiates a chargeback with the relevant payment provider following this transaction, the funds may be debited from your balance. This is outside of Telegram's control.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuccessfulPayment {
    /// Three-letter ISO 4217 [currency](https://core.telegram.org/bots/payments#supported-currencies) code, or “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    pub currency: String,
    /// Total price in the _smallest units_ of the currency (integer, **not** float/double). For example, for a price of `US$ 1.45`, `total_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    pub total_amount: i64,
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    pub invoice_payload: String,
    /// _Optional_. Expiration date of the subscription, in Unix time; for recurring payments only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_expiration_date: Option<crate::UnixTime>,
    /// _Optional_. _True_, if the payment is a recurring payment for a subscription
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_recurring: bool,
    /// _Optional_. _True_, if the payment is the first payment for a subscription
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_first_recurring: bool,
    /// _Optional_. Identifier of the shipping option chosen by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// _Optional_. Order information provided by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<crate::OrderInfo>,
    /// Telegram payment identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    pub telegram_payment_charge_id: String,
    /// Provider payment identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#successfulpayment)
    pub provider_payment_charge_id: String,
}
/// This object describes the source of a transaction, or its recipient for outgoing transactions. Currently, it can be one of
///
/// - [TransactionPartnerUser](https://core.telegram.org/bots/api#transactionpartneruser)
///  - [TransactionPartnerChat](https://core.telegram.org/bots/api#transactionpartnerchat)
///  - [TransactionPartnerAffiliateProgram](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
///  - [TransactionPartnerFragment](https://core.telegram.org/bots/api#transactionpartnerfragment)
///  - [TransactionPartnerTelegramAds](https://core.telegram.org/bots/api#transactionpartnertelegramads)
///  - [TransactionPartnerTelegramApi](https://core.telegram.org/bots/api#transactionpartnertelegramapi)
///  - [TransactionPartnerOther](https://core.telegram.org/bots/api#transactionpartnerother)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartner)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum TransactionPartner {
    /// Describes a transaction with a user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    User(Box<crate::TransactionPartnerUser>),
    /// Describes a transaction with a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerchat)
    Chat(Box<crate::TransactionPartnerChat>),
    /// Describes the affiliate program that issued the affiliate commission received via this transaction.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
    AffiliateProgram(Box<crate::TransactionPartnerAffiliateProgram>),
    /// Describes a withdrawal transaction with Fragment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerfragment)
    Fragment(Box<crate::TransactionPartnerFragment>),
    /// Describes a withdrawal transaction to the Telegram Ads platform.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramads)
    TelegramAds(Box<crate::TransactionPartnerTelegramAds>),
    /// Describes a transaction with payment for [paid broadcasting](https://core.telegram.org/bots/api#paid-broadcasts).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramapi)
    TelegramApi(Box<crate::TransactionPartnerTelegramApi>),
    /// Describes a transaction with an unknown source or recipient.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerother)
    Other(Box<crate::TransactionPartnerOther>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for TransactionPartner {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl TransactionPartner {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("affiliate_program") => serde_json::from_value(value).map(Self::AffiliateProgram),
            Some("chat") => serde_json::from_value(value).map(Self::Chat),
            Some("fragment") => serde_json::from_value(value).map(Self::Fragment),
            Some("other") => serde_json::from_value(value).map(Self::Other),
            Some("telegram_ads") => serde_json::from_value(value).map(Self::TelegramAds),
            Some("telegram_api") => serde_json::from_value(value).map(Self::TelegramApi),
            Some("user") => serde_json::from_value(value).map(Self::User),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::TransactionPartnerUser> for TransactionPartner {
    fn from(value: crate::TransactionPartnerUser) -> Self {
        Self::User(Box::new(value))
    }
}
impl From<crate::TransactionPartnerChat> for TransactionPartner {
    fn from(value: crate::TransactionPartnerChat) -> Self {
        Self::Chat(Box::new(value))
    }
}
impl From<crate::TransactionPartnerAffiliateProgram> for TransactionPartner {
    fn from(value: crate::TransactionPartnerAffiliateProgram) -> Self {
        Self::AffiliateProgram(Box::new(value))
    }
}
impl From<crate::TransactionPartnerFragment> for TransactionPartner {
    fn from(value: crate::TransactionPartnerFragment) -> Self {
        Self::Fragment(Box::new(value))
    }
}
impl From<crate::TransactionPartnerTelegramAds> for TransactionPartner {
    fn from(value: crate::TransactionPartnerTelegramAds) -> Self {
        Self::TelegramAds(Box::new(value))
    }
}
impl From<crate::TransactionPartnerTelegramApi> for TransactionPartner {
    fn from(value: crate::TransactionPartnerTelegramApi) -> Self {
        Self::TelegramApi(Box::new(value))
    }
}
impl From<crate::TransactionPartnerOther> for TransactionPartner {
    fn from(value: crate::TransactionPartnerOther) -> Self {
        Self::Other(Box::new(value))
    }
}
/// Describes the affiliate program that issued the affiliate commission received via this transaction.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerAffiliateProgram {
    /// Type of the transaction partner, always “`affiliate_program`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
    #[serde(rename = "type")]
    pub kind: String,
    /// _Optional_. Information about the bot that sponsored the affiliate program
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sponsor_user: Option<crate::User>,
    /// The number of Telegram Stars received by the bot for each 1000 Telegram Stars received by the affiliate program sponsor from referred users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram)
    pub commission_per_mille: i64,
}
/// Describes a transaction with a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerchat)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerChat {
    /// Type of the transaction partner, always “chat”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerchat)
    #[serde(rename = "type")]
    pub kind: String,
    /// Information about the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerchat)
    pub chat: crate::Chat,
    /// _Optional_. The gift sent to the chat by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<crate::Gift>,
}
/// Describes a withdrawal transaction with Fragment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerfragment)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerFragment {
    /// Type of the transaction partner, always “fragment”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerfragment)
    #[serde(rename = "type")]
    pub kind: String,
    /// _Optional_. State of the transaction if the transaction is outgoing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerfragment)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawal_state: Option<crate::RevenueWithdrawalState>,
}
/// Describes a transaction with an unknown source or recipient.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerother)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerOther {
    /// Type of the transaction partner, always “other”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnerother)
    #[serde(rename = "type")]
    pub kind: String,
}
/// Describes a withdrawal transaction to the Telegram Ads platform.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramads)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerTelegramAds {
    /// Type of the transaction partner, always “`telegram_ads`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramads)
    #[serde(rename = "type")]
    pub kind: String,
}
/// Describes a transaction with payment for [paid broadcasting](https://core.telegram.org/bots/api#paid-broadcasts).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramapi)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerTelegramApi {
    /// Type of the transaction partner, always “`telegram_api`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramapi)
    #[serde(rename = "type")]
    pub kind: String,
    /// The number of successful requests that exceeded regular limits and were therefore billed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartnertelegramapi)
    pub request_count: i64,
}
/// Describes a transaction with a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TransactionPartnerUser {
    /// Type of the transaction partner, always “user”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(rename = "type")]
    pub kind: String,
    /// Type of the transaction, currently one of “`invoice_payment`” for payments via invoices, “`paid_media_payment`” for payments for paid media, “`gift_purchase`” for gifts sent by the bot, “`premium_purchase`” for Telegram Premium subscriptions gifted by the bot, “`business_account_transfer`” for direct transfers from managed business accounts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    pub transaction_type: crate::TransactionPartnerUserTransactionType,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    pub user: crate::User,
    /// _Optional_. Information about the affiliate that received a commission via this transaction. Can be available only for “`invoice_payment`” and “`paid_media_payment`” transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate: Option<crate::AffiliateInfo>,
    /// _Optional_. Bot-specified invoice payload. Can be available only for “`invoice_payment`” transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_payload: Option<String>,
    /// _Optional_. The duration of the paid subscription. Can be available only for “`invoice_payment`” transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// _Optional_. Information about the paid media bought by the user; for “`paid_media_payment`” transactions only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paid_media: Vec<crate::PaidMedia>,
    /// _Optional_. Bot-specified paid media payload. Can be available only for “`paid_media_payment`” transactions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media_payload: Option<String>,
    /// _Optional_. The gift sent to the user by the bot; for “`gift_purchase`” transactions only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<crate::Gift>,
    /// _Optional_. Number of months the gifted Telegram Premium subscription will be active for; for “`premium_purchase`” transactions only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_duration: Option<i64>,
}
/// Type of the transaction, currently one of “`invoice_payment`” for payments via invoices, “`paid_media_payment`” for payments for paid media, “`gift_purchase`” for gifts sent by the bot, “`premium_purchase`” for Telegram Premium subscriptions gifted by the bot, “`business_account_transfer`” for direct transfers from managed business accounts
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#transactionpartneruser)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TransactionPartnerUserTransactionType {
    BusinessAccountTransfer,
    GiftPurchase,
    InvoicePayment,
    PaidMediaPayment,
    PremiumPurchase,
    Unknown(String),
}
impl AsRef<str> for TransactionPartnerUserTransactionType {
    fn as_ref(&self) -> &str {
        match self {
            Self::BusinessAccountTransfer => "business_account_transfer",
            Self::GiftPurchase => "gift_purchase",
            Self::InvoicePayment => "invoice_payment",
            Self::PaidMediaPayment => "paid_media_payment",
            Self::PremiumPurchase => "premium_purchase",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for TransactionPartnerUserTransactionType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for TransactionPartnerUserTransactionType {
    fn from(value: &str) -> Self {
        match value {
            "business_account_transfer" => Self::BusinessAccountTransfer,
            "gift_purchase" => Self::GiftPurchase,
            "invoice_payment" => Self::InvoicePayment,
            "paid_media_payment" => Self::PaidMediaPayment,
            "premium_purchase" => Self::PremiumPurchase,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for TransactionPartnerUserTransactionType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "business_account_transfer" => Self::BusinessAccountTransfer,
            "gift_purchase" => Self::GiftPurchase,
            "invoice_payment" => Self::InvoicePayment,
            "paid_media_payment" => Self::PaidMediaPayment,
            "premium_purchase" => Self::PremiumPurchase,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for TransactionPartnerUserTransactionType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for TransactionPartnerUserTransactionType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for TransactionPartnerUserTransactionType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
