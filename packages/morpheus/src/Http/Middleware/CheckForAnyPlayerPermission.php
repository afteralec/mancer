<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Http\Middleware;

use Closure;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\Request;
use Mancer\Morpheus\Http\Middleware\Concerns\InteractsWithPlayerPermissions;
use Symfony\Component\HttpFoundation\Response;

class CheckForAnyPlayerPermission
{
    use InteractsWithPlayerPermissions;

    /**
     * @param  Closure(Request): Response  $next
     */
    public function handle(Request $request, Closure $next, string ...$permissions): Response
    {
        $player = $this->player($request);

        foreach ($permissions as $permission) {
            if ($this->grants($player, $permission)) {
                return $next($request);
            }
        }

        throw new AuthorizationException;
    }
}
