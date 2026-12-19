pub mod recovery_codes;
pub mod setup;
pub mod verify;

use crate::models::settings::ServerSettings;
use crate::models::user::User;

pub fn setup_required(user: &User, settings: &ServerSettings) -> bool {
    !user.has_two_factor() && settings.two_factor_requirement.applies_to(user.is_admin)
}
