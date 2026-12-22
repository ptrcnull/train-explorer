use std::error::Error;

use crate::types::stop::Stop;

#[allow(async_fn_in_trait)]
pub trait ApiClient<E: Error> {
    async fn stops(&self, search: &str) -> Result<Vec<Stop>, E>;
}
