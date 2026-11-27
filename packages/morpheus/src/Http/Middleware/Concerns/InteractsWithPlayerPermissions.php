<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Http\Middleware\Concerns;

use Illuminate\Auth\AuthenticationException;
use Illuminate\Http\Request;
use Mancer\Morpheus\Contracts\ChecksPlayerPermissions;

trait InteractsWithPlayerPermissions
{
    protected function player(Request $request): mixed
    {
        $player = $request->user();

        if ($player === null) {
            throw new AuthenticationException;
        }

        return $player;
    }

    protected function grants(mixed $player, string $permission): bool
    {
        $checker = config('permissions.checker');

        if (! is_string($checker) || $checker === '') {
            return false;
        }

        return app(ChecksPlayerPermissions::class)->allows($player, $permission);
    }
}
