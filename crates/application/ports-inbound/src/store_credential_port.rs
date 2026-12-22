use crate::{ReviewApplicationError, StoreCredentialRequest, StoreCredentialResponse};

pub trait StoreCredentialPort {
    fn execute(
        &self,
        request: StoreCredentialRequest,
    ) -> Result<StoreCredentialResponse, ReviewApplicationError>;
}
