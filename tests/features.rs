use app::features;
use laravel::feature;
use laravel::testing::prelude::*;

#[laravel::test]
async fn feature_flags_resolve_with_their_defaults(_app: Application) -> laravel::Result<()> {
    assert!(feature::active(features::hybrid_search).await?);
    assert!(feature::active(features::new_status_page).await?);
    assert!(!feature::active(features::sms_notifications).await?);
    assert!(!feature::active(features::ai_incident_summary).await?);
    assert!(!feature::active(features::custom_domains).await?);

    Ok(())
}
