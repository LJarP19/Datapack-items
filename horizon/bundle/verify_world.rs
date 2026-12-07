fn verify_world(
    world: &std::path::Path,
    creating: bool,
) -> std::ops::ControlFlow<Result<PreparedWorld>> {
    match horizon_client::mod_content::datapack_items::check_world(world, creating) {
        Ok(()) => std::ops::ControlFlow::Continue(()),
        Err(error) => std::ops::ControlFlow::Break(Err(error.into())),
    }
}
