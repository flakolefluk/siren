use laravel::console::{Console, command};

use crate::actions;
use crate::models::User;

#[command("auth:issue-token")]
pub async fn issue_token(
    /// The user's email address.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(user) = User::query().filter(User::email.eq(email.as_str())).first().await? else {
        return Err(laravel::Error::msg(format!("user `{email}` not found")));
    };

    let token = actions::tokens::issue(user).await?;

    console.success(format!("Bearer token: {token}"));

    Ok(())
}
