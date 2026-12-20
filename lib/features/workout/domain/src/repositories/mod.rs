use crate::entities::*;
pub trait Repository: Copy + Send + Sync + 'static {
    fn execute(
        self,
        revision: u64,
        action: Action,
    ) -> impl std::future::Future<Output = Result<Book>>;
}
