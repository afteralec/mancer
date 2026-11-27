use crate::project::scaffold::Result;
use crate::templates::Templates;
use std::path::Path;

pub(super) const APP: &[(&str, &str)] = &[
    ("artisan", "server:artisan"),
    ("composer.json", "server:composer.json"),
    (".gitignore", "server:.gitignore"),
    ("bootstrap/app.php", "server:bootstrap:app.php"),
    ("bootstrap/providers.php", "server:bootstrap:providers.php"),
    (
        "bootstrap/cache/.gitignore",
        "server:bootstrap:cache:.gitignore",
    ),
    (
        "app/Providers/AppServiceProvider.php",
        "server:app:Providers:AppServiceProvider.php",
    ),
    ("config/auth.php", "server:config:auth.php"),
    ("routes/api.php", "server:routes:api.php"),
    ("routes/web.php", "server:routes:web.php"),
    ("routes/console.php", "server:routes:console.php"),
    (
        "database/factories/.gitkeep",
        "server:database:factories:.gitkeep",
    ),
    (
        "database/seeders/DatabaseSeeder.php",
        "server:database:seeders:DatabaseSeeder.php",
    ),
    ("public/index.php", "server:public:index.php"),
    ("public/.htaccess", "server:public:.htaccess"),
    ("storage/app/.gitignore", "server:storage:app:.gitignore"),
    (
        "storage/app/private/.gitignore",
        "server:storage:app:private:.gitignore",
    ),
    (
        "storage/app/public/.gitignore",
        "server:storage:app:public:.gitignore",
    ),
    (
        "storage/framework/.gitignore",
        "server:storage:framework:.gitignore",
    ),
    (
        "storage/framework/cache/.gitignore",
        "server:storage:framework:cache:.gitignore",
    ),
    (
        "storage/framework/cache/data/.gitignore",
        "server:storage:framework:cache:data:.gitignore",
    ),
    (
        "storage/framework/sessions/.gitignore",
        "server:storage:framework:sessions:.gitignore",
    ),
    (
        "storage/framework/testing/.gitignore",
        "server:storage:framework:testing:.gitignore",
    ),
    (
        "storage/framework/views/.gitignore",
        "server:storage:framework:views:.gitignore",
    ),
    ("storage/logs/.gitignore", "server:storage:logs:.gitignore"),
    ("compose.sail.yaml", "server:compose.sail.yaml"),
];

pub(super) const DOCKER: &[(&str, &str)] = &[
    ("server/Dockerfile", "docker:server:Dockerfile"),
    ("server/entrypoint.sh", "docker:server:entrypoint.sh"),
    (
        "server/supervisor/supervisor.conf",
        "docker:server:supervisor:supervisor.conf",
    ),
    ("server/crontab", "docker:server:crontab"),
    ("server/8.5/Dockerfile", "docker:server:8.5:Dockerfile"),
    ("server/8.5/php.ini", "docker:server:8.5:php.ini"),
    (
        "server/8.5/supervisord.conf",
        "docker:server:8.5:supervisord.conf",
    ),
    (
        "server/8.5/start-container",
        "docker:server:8.5:start-container",
    ),
    (
        "server/pgsql/create-testing-database.sql",
        "docker:server:pgsql:create-testing-database.sql",
    ),
];

/// Writes the server application and its Dockerfiles.
///
/// # Errors
///
/// Returns an error when a directory cannot be created, a template cannot be rendered, a file cannot be written, or the env symlink cannot be created.
pub(super) fn server(
    server_dir: &Path,
    docker_dir: &Path,
    templates: &Templates,
    context: &minijinja::Value,
    wrote: &mut dyn FnMut(),
) -> Result<()> {
    templates.write(server_dir, APP, context, wrote)?;
    templates.write(docker_dir, DOCKER, context, wrote)?;
    std::os::unix::fs::symlink("../../.env", server_dir.join(".env"))?;
    wrote();
    Ok(())
}
