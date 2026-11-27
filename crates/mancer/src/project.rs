mod init;
mod scaffold;

pub use init::{init, Error as InitError};
pub use scaffold::{scaffold, Error};

use crate::templates::{Error as TemplatesError, Template, Templates};

const TEMPLATES: &[Template] = &[
    // ============================================================================
    // Generated project scaffold templates
    //
    // These templates are compiled into the binary and emitted when a new
    // Mancer project is scaffolded.
    // ============================================================================

    // --------------------------------------------------
    // Dotfiles and configs
    // --------------------------------------------------
    Template::new(
        "project:Cargo.toml",
        include_str!("../templates/Cargo.toml.jinja"),
    ),
    Template::new(
        "project:secrets:.gitignore",
        include_str!("../templates/secrets/.gitignore.jinja"),
    ),
    Template::new(
        "project:secrets:keys:.gitignore",
        include_str!("../templates/secrets/keys/.gitignore.jinja"),
    ),
    Template::new(
        "project:.dockerignore",
        include_str!("../templates/.dockerignore.jinja"),
    ),
    Template::new(
        "data:assets:title.txt",
        include_str!("../templates/data/assets/title.txt.jinja"),
    ),
    Template::new(
        "data:assets:logo.txt",
        include_str!("../templates/data/assets/logo.txt.jinja"),
    ),
    // --------------------------------------------------
    // Mancer core code templates
    // --------------------------------------------------

    // Docker templates
    Template::new(
        "docker:compose.yaml",
        include_str!("../templates/docker/compose.yaml.jinja"),
    ),
    Template::new(
        "docker:compose.local.yaml",
        include_str!("../templates/docker/compose.local.yaml.jinja"),
    ),
    Template::new(
        "docker:engine:Dockerfile",
        include_str!("../templates/docker/engine/Dockerfile.jinja"),
    ),
    Template::new(
        "docker:engine:Dockerfile.local",
        include_str!("../templates/docker/engine/Dockerfile.local.jinja"),
    ),
    Template::new(
        "docker:proxy:Dockerfile",
        include_str!("../templates/docker/proxy/Dockerfile.jinja"),
    ),
    Template::new(
        "docker:proxy:Dockerfile.local",
        include_str!("../templates/docker/proxy/Dockerfile.local.jinja"),
    ),
    Template::new(
        "docker:server:Dockerfile",
        include_str!("../templates/docker/server/Dockerfile.jinja"),
    ),
    Template::new(
        "docker:server:entrypoint.sh",
        include_str!("../templates/docker/server/entrypoint.sh.jinja"),
    ),
    Template::new(
        "docker:server:supervisor:supervisor.conf",
        include_str!("../templates/docker/server/supervisor/supervisor.conf.jinja"),
    ),
    Template::new(
        "docker:server:crontab",
        include_str!("../templates/docker/server/crontab.jinja"),
    ),
    Template::new(
        "docker:server:8.5:Dockerfile",
        include_str!("../templates/docker/server/8.5/Dockerfile.jinja"),
    ),
    Template::new(
        "docker:server:8.5:php.ini",
        include_str!("../templates/docker/server/8.5/php.ini.jinja"),
    ),
    Template::new(
        "docker:server:8.5:supervisord.conf",
        include_str!("../templates/docker/server/8.5/supervisord.conf.jinja"),
    ),
    Template::new(
        "docker:server:8.5:start-container",
        include_str!("../templates/docker/server/8.5/start-container.jinja"),
    ),
    Template::new(
        "docker:server:pgsql:create-testing-database.sql",
        include_str!("../templates/docker/server/pgsql/create-testing-database.sql.jinja"),
    ),
    // Engine templates
    Template::new(
        "engine:Cargo.toml",
        include_str!("../templates/engine/Cargo.toml.jinja"),
    ),
    Template::new(
        "engine:src:main.rs",
        include_str!("../templates/engine/src/main.rs.jinja"),
    ),
    // Proxy templates
    Template::new(
        "proxy:Cargo.toml",
        include_str!("../templates/proxy/Cargo.toml.jinja"),
    ),
    Template::new(
        "proxy:src:main.rs",
        include_str!("../templates/proxy/src/main.rs.jinja"),
    ),
    // Server templates
    Template::new(
        "server:artisan",
        include_str!("../templates/server/artisan.jinja"),
    ),
    Template::new(
        "server:composer.json",
        include_str!("../templates/server/composer.json.jinja"),
    ),
    Template::new(
        "server:.gitignore",
        include_str!("../templates/server/.gitignore.jinja"),
    ),
    Template::new(
        "server:.env",
        include_str!("../templates/server/.env.jinja"),
    ),
    Template::new(
        "server:bootstrap:app.php",
        include_str!("../templates/server/bootstrap/app.php.jinja"),
    ),
    Template::new(
        "server:bootstrap:providers.php",
        include_str!("../templates/server/bootstrap/providers.php.jinja"),
    ),
    Template::new(
        "server:bootstrap:cache:.gitignore",
        include_str!("../templates/server/bootstrap/cache/.gitignore.jinja"),
    ),
    Template::new(
        "server:app:Providers:AppServiceProvider.php",
        include_str!("../templates/server/app/Providers/AppServiceProvider.php.jinja"),
    ),
    Template::new(
        "server:config:auth.php",
        include_str!("../templates/server/config/auth.php.jinja"),
    ),
    Template::new(
        "server:routes:api.php",
        include_str!("../templates/server/routes/api.php.jinja"),
    ),
    Template::new(
        "server:routes:web.php",
        include_str!("../templates/server/routes/web.php.jinja"),
    ),
    Template::new(
        "server:routes:console.php",
        include_str!("../templates/server/routes/console.php.jinja"),
    ),
    Template::new(
        "server:database:factories:.gitkeep",
        include_str!("../templates/server/database/factories/.gitkeep.jinja"),
    ),
    Template::new(
        "server:database:seeders:DatabaseSeeder.php",
        include_str!("../templates/server/database/seeders/DatabaseSeeder.php.jinja"),
    ),
    Template::new(
        "server:public:index.php",
        include_str!("../templates/server/public/index.php.jinja"),
    ),
    Template::new(
        "server:public:.htaccess",
        include_str!("../templates/server/public/.htaccess.jinja"),
    ),
    Template::new(
        "server:storage:app:.gitignore",
        include_str!("../templates/server/storage/app/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:app:private:.gitignore",
        include_str!("../templates/server/storage/app/private/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:app:public:.gitignore",
        include_str!("../templates/server/storage/app/public/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:.gitignore",
        include_str!("../templates/server/storage/framework/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:cache:.gitignore",
        include_str!("../templates/server/storage/framework/cache/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:cache:data:.gitignore",
        include_str!("../templates/server/storage/framework/cache/data/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:sessions:.gitignore",
        include_str!("../templates/server/storage/framework/sessions/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:testing:.gitignore",
        include_str!("../templates/server/storage/framework/testing/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:framework:views:.gitignore",
        include_str!("../templates/server/storage/framework/views/.gitignore.jinja"),
    ),
    Template::new(
        "server:storage:logs:.gitignore",
        include_str!("../templates/server/storage/logs/.gitignore.jinja"),
    ),
    Template::new(
        "server:compose.sail.yaml",
        include_str!("../templates/server/compose.sail.yaml.jinja"),
    ),
];

/// Builds an environment and registers every template in `TEMPLATES` under its id.
///
/// # Errors
///
/// Returns an error when the syntax configuration is invalid or a template fails to parse.
pub fn templates() -> Result<Templates, TemplatesError> {
    Templates::new(TEMPLATES)
}
