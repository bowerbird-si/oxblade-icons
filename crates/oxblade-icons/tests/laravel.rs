//! Test package-owned Blade registration inside a Laravel application.
#![cfg(feature = "laravel")]

use laravel::{Application, testing::MakesConsoleRequests, view::view};
use oxblade_icons::{
    IconSet, Icons,
    laravel::{IconsConfig, IconsServiceProvider},
};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

#[tokio::test]
async fn provider_supplies_the_configured_registry_to_blade_and_the_container()
-> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views)?;
    std::fs::write(
        views.join("page.blade.html"),
        "<x-demo-dot />|{{ svg('demo-dot') }}",
    )?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_config(|config, _| {
            config.set(IconsConfig {
                class: "from-config".into(),
                ..IconsConfig::default()
            });
        })
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(IconsServiceProvider::new().set(IconSet::from_static(
                "demo",
                "demo",
                &[("dot", "<svg/>")],
            )));
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let html = app
        .scope(async || view("page", ()).render().map(|value| value.into_string()))
        .await
        .map_err(|error| error.to_string())?;
    assert_eq!(html, "<svg class=\"from-config\"/>|<svg class=\"from-config\"/>");
    let registry = app.resolve::<Icons>().await;
    assert_eq!(
        registry.icon("demo-dot")?.to_html(),
        "<svg class=\"from-config\"/>"
    );
    app.command("icons:list")
        .await
        .assert_successful()
        .assert_output_contains("demo-dot");
    app.command("icons:check demo-dot").await.assert_successful();
    app.command("icons:check demo-unavailable")
        .await
        .assert_failed()
        .assert_output_contains("not found");
    app.command("icons:licenses").await.assert_successful();
    Ok(())
}
