use crate::features::donation::models::get_donation_history_request::GetDonationHistoryRequest;

#[derive(Default)]
pub struct DonationFilter {
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub donation_cause: Option<String>,
}

impl From<GetDonationHistoryRequest> for DonationFilter {
    fn from(request: GetDonationHistoryRequest) -> Self {
        Self {
            email: request.email,
            phone_number: request.phone_number,
            donation_cause: request.donation_cause,
        }
    }
}
