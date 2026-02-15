use crate::features::donation::errors::donation_history_admin_repository_errors::GetDonationTransactionsError;
use crate::features::donation::errors::donation_history_service_errors::GetDonationTransactionHistoryError;
use crate::features::donation::models::donation_dto::DonationHistoryDTO;
use crate::features::donation::models::donation_filter::DonationFilter;
use crate::features::donation::repositories::DonationHistoryAdminRepository;
use async_trait::async_trait;
use masjid_app_api_library::features::donation::services::services::DonationServiceImpl;
use mockall::automock;

#[automock]
#[async_trait]
pub trait DonationHistoryService: Send + Sync {
    async fn get_donation_transaction_history(
        &self,
        donation_filter: DonationFilter,
    ) -> Result<Vec<DonationHistoryDTO>, GetDonationTransactionHistoryError>;
}

#[async_trait]
impl DonationHistoryService for DonationServiceImpl<dyn DonationHistoryAdminRepository> {
    async fn get_donation_transaction_history(
        &self,
        donation_filter: DonationFilter,
    ) -> Result<Vec<DonationHistoryDTO>, GetDonationTransactionHistoryError> {
        let donation_transactions = self
            .in_memory_repository
            .get_donation_transactions(&donation_filter)
            .await
            .or(self
                .repository
                .get_donation_transactions(&donation_filter)
                .await)
            .map_err(map_repository_error_to_service_error)?;

        Ok(donation_transactions)
    }
}
#[inline]
fn map_repository_error_to_service_error(
    err: GetDonationTransactionsError,
) -> GetDonationTransactionHistoryError {
    match err {
        GetDonationTransactionsError::NotFound => {
            GetDonationTransactionHistoryError::NoRecordsFound
        }
        GetDonationTransactionsError::UnableToFetchDonationTransactions => {
            GetDonationTransactionHistoryError::UnableToFetchRecordsFromRepository
        }
        GetDonationTransactionsError::MappingFromDatabaseTableToDTOFailed => todo!(),
    }
}

#[cfg(test)]
mod tests {

    //#[tokio::test]
    /*    async fn test_get_donation_transaction_history() {
            struct TestCase {
                description: &'static str,
                email: Option<String>,
                phone_number: Option<String>,
                donation_cause: Option<String>,
                expected_in_memory_repository_result:
                    Result<Vec<DonationHistoryDTO>, GetDonationTransactionsError>,
                expected_repository_result:
                    Option<Result<Vec<DonationHistoryDTO>, GetDonationTransactionsError>>,
                expected_result: Result<Vec<DonationHistoryDTO>, GetDonationTransactionHistoryError>,
            }
            let test_cases = [
                // in-memory: Ok => service: Ok (repo is still called because `.or(self.repository...await)` evaluates RHS)
                TestCase {
                    description: "in-memory Ok; repository Ok; service returns Ok (from in-memory)",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Ok(vec![]),
                    expected_repository_result: Some(Ok(vec![])),
                    expected_result: Ok(vec![]),
                },
                TestCase {
                    description: "in-memory Ok; repository NotFound; service returns Ok (from in-memory)",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Ok(vec![]),
                    expected_repository_result: Some(Err(GetDonationTransactionsError::NotFound)),
                    expected_result: Ok(vec![]),
                },
                TestCase {
                    description: "in-memory Ok; repository UnableToFetchDonationTransactions; service returns Ok (from in-memory)",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Ok(vec![]),
                    expected_repository_result: Some(Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    )),
                    expected_result: Ok(vec![]),
                },
                // in-memory: NotFound => service depends on repository result
                TestCase {
                    description: "in-memory NotFound; repository Ok; service returns Ok (from repository)",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(GetDonationTransactionsError::NotFound),
                    expected_repository_result: Some(Ok(vec![])),
                    expected_result: Ok(vec![]),
                },
                TestCase {
                    description: "in-memory NotFound; repository NotFound; service returns NoRecordsFound",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(GetDonationTransactionsError::NotFound),
                    expected_repository_result: Some(Err(GetDonationTransactionsError::NotFound)),
                    expected_result: Err(GetDonationTransactionHistoryError::NoRecordsFound),
                },
                TestCase {
                    description: "in-memory NotFound; repository UnableToFetchDonationTransactions; service returns UnableToFetchRecordsFromRepository",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(GetDonationTransactionsError::NotFound),
                    expected_repository_result: Some(Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    )),
                    expected_result: Err(
                        GetDonationTransactionHistoryError::UnableToFetchRecordsFromRepository,
                    ),
                },
                // in-memory: UnableToFetchDonationTransactions => service depends on repository result
                TestCase {
                    description: "in-memory UnableToFetchDonationTransactions; repository Ok; service returns Ok (from repository)",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    ),
                    expected_repository_result: Some(Ok(vec![])),
                    expected_result: Ok(vec![]),
                },
                TestCase {
                    description: "in-memory UnableToFetchDonationTransactions; repository NotFound; service returns NoRecordsFound",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    ),
                    expected_repository_result: Some(Err(GetDonationTransactionsError::NotFound)),
                    expected_result: Err(GetDonationTransactionHistoryError::NoRecordsFound),
                },
                TestCase {
                    description: "in-memory UnableToFetchDonationTransactions; repository UnableToFetchDonationTransactions; service returns UnableToFetchRecordsFromRepository",
                    email: None,
                    phone_number: None,
                    donation_cause: None,
                    expected_in_memory_repository_result: Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    ),
                    expected_repository_result: Some(Err(
                        GetDonationTransactionsError::UnableToFetchDonationTransactions,
                    )),
                    expected_result: Err(
                        GetDonationTransactionHistoryError::UnableToFetchRecordsFromRepository,
                    ),
                },
            ];
            for test_case in test_cases {
                eprintln!("{}", test_case.description);
                let mut mock_in_memory_repository = MockDonationHistoryAdminRepository::new();
                let mut mock_repository = MockDonationHistoryAdminRepository::new();

                mock_in_memory_repository
                    .expect_get_donation_transactions()
                    .return_once(|_| test_case.expected_in_memory_repository_result);

                if let Some(expected_repository_result) = test_case.expected_repository_result {
                    mock_repository
                        .expect_get_donation_transactions()
                        .return_once(|_| expected_repository_result);
                }

                let donation_service = DonationServiceImpl::<dyn DonationHistoryAdminRepository> {
                    payment_service: Arc::new(MockPaymentService::new()),
                    repository: Arc::new(mock_repository),
                    in_memory_repository: Arc::new((mock_in_memory_repository)),
                };
                let actual_result = donation_service
                    .get_donation_transaction_history(
                        test_case.email,
                        test_case.phone_number,
                        test_case.donation_cause,
                    )
                    .await;
                assert!(matches!(test_case.expected_result, actual_result));
            }
        }
    */
}
