pub enum GetDonationTransactionsError {
    NotFound,
    UnableToFetchDonationTransactions,
    MappingFromDatabaseTableToDTOFailed,
}
