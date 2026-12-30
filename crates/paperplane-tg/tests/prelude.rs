use paperplane::prelude::*;

fn propagate(error: impl std::error::Error + Send + Sync + 'static) -> paperplane::Result<()> {
    Err::<(), _>(error)?;
    Ok(())
}

#[test]
fn result_preserves_environment_io_and_client_error_types() {
    let environment = propagate(std::env::VarError::NotPresent).unwrap_err();
    assert!(environment.is::<std::env::VarError>());
    let io = propagate(std::io::Error::other("failed to open catalog")).unwrap_err();
    assert!(io.is::<std::io::Error>());
    let client = propagate(Error::MissingResult { method: "getMe" }).unwrap_err();
    assert!(client.is::<Error>());
}

#[cfg(feature = "dispatch")]
#[test]
fn result_preserves_dispatcher_errors() {
    let error = propagate(DispatcherError::NoBots).unwrap_err();
    assert!(error.is::<DispatcherError>());
}
