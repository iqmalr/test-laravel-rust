use laravel::console::{Console, command};

use crate::http::guards::issue_token;
use crate::models::User;

/// Print a one-day JWT for a user.
#[command("jwt:issue")]
async fn issue(
    /// The ID of the user.
    id: u64,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = User::find_or_fail(id).await?;

    console.line(issue_token(user.id)?);

    Ok(())
}
