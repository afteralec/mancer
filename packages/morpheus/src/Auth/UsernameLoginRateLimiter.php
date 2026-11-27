<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Auth;

use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Laravel\Fortify\LoginRateLimiter;

class UsernameLoginRateLimiter extends LoginRateLimiter
{
    /**
     * Key the lock on the username. Nyx is the only caller, so the request IP is the proxy.
     */
    protected function throttleKey(Request $request): string
    {
        return Str::transliterate(Str::lower($request->string('username')->toString()));
    }
}
