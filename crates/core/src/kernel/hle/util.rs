use crate::Psp;

// TODO: various shit like x/o assignment for confirm/cancel
pub fn get_system_parameter(_psp: &mut Psp, id: u32) -> u32 {
    tracing::error!("unknown system parameter: {}", id);
    0
}
