use serde::Deserialize;
use validator::Validate;

#[derive(Default, Validate, Deserialize)]
pub struct GetDonationHistoryRequest {
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(min = 10, max = 10))]
    pub phone_number: Option<String>,
    #[validate(length(min = 3, max = 25))]
    pub donation_cause: Option<String>,
}
