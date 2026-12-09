//! Differential tests for `engine_typed::ai::combat_utilities` (55 functions, `009a64d0`..`009a9f20`)
//! against `engine_fallout_ai::units::fallout_ai::combatutilities`.

use engine as _;

#[path = "typed_ai_combat_utilities/facing.rs"]
mod facing;
#[path = "typed_ai_combat_utilities/los.rs"]
mod los;
#[path = "typed_ai_combat_utilities/projection.rs"]
mod projection;
#[path = "typed_ai_combat_utilities/sectors.rs"]
mod sectors;
