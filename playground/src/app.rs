use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use alpukatmentega_laravel::AlpukatmentegaServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(AlpukatmentegaServiceProvider);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create() -> Application {
        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
            .create()
    }

    #[test]
    fn the_application_builds() {
        let _app = create();
    }
}
