use laravel::feature::flag;

#[flag]
pub fn hybrid_search() -> bool {
    true
}

#[flag]
pub fn ai_incident_summary() -> bool {
    false
}

#[flag]
pub fn sms_notifications() -> bool {
    false
}

#[flag]
pub fn new_status_page() -> bool {
    true
}

#[flag]
pub fn custom_domains() -> bool {
    false
}
