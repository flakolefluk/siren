use laravel::console::{Console, command};

use crate::workflows::SpikeProbe;

#[command("spike:probe")]
pub async fn probe(
    /// A label for the external-effect probe row.
    #[arg(default_value = "manual")]
    label: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let run_id = SpikeProbe { label }.start().await?;

    console.success(format!("Started spike probe {run_id}"));

    Ok(())
}
