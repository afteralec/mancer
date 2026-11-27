<?php

declare(strict_types=1);

namespace Mancer\Morpheus;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Laravel\Fortify\Fortify;
use Mancer\Morpheus\Contracts\ChecksPlayerPermissions;
use Mancer\Morpheus\Http\Middleware\CheckForAnyPlayerPermission;
use Mancer\Morpheus\Http\Middleware\CheckPlayerPermissions;
use RuntimeException;

class MorpheusServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        // Website login routes stay off until that flow moves into this package.
        Fortify::ignoreRoutes();

        $this->mergeConfigFrom(dirname(__DIR__).'/config/nyx.php', 'nyx');
        $this->mergeConfigFrom(dirname(__DIR__).'/config/permissions.php', 'permissions');

        $this->app->singleton(ChecksPlayerPermissions::class, function (): ChecksPlayerPermissions {
            $checker = config('permissions.checker');

            if (! is_string($checker) || ! is_a($checker, ChecksPlayerPermissions::class, true)) {
                throw new RuntimeException('No player permission checker is configured.');
            }

            $resolved = $this->app->make($checker);

            if (! $resolved instanceof ChecksPlayerPermissions) {
                throw new RuntimeException('No player permission checker is configured.');
            }

            return $resolved;
        });
    }

    public function boot(): void
    {
        $this->app->router->aliasMiddleware('permissions', CheckPlayerPermissions::class);
        $this->app->router->aliasMiddleware('permission', CheckForAnyPlayerPermission::class);

        Gate::before(function (mixed $player, string $permission): ?bool {
            if (! is_string(config('permissions.checker')) || config('permissions.checker') === '') {
                return null;
            }

            return app(ChecksPlayerPermissions::class)->allows($player, $permission);
        });

        if ($this->app->runningInConsole()) {
            $this->publishesMigrations([
                dirname(__DIR__).'/database/migrations' => database_path('migrations'),
            ], 'morpheus-migrations');

            $this->publishes([
                dirname(__DIR__).'/config/nyx.php' => config_path('nyx.php'),
            ], 'morpheus-config');
        }
    }
}
