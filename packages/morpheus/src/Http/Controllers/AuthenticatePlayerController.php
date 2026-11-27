<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Http\Controllers;

use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Routing\Controller;
use Illuminate\Support\Facades\Hash;
use Illuminate\Validation\ValidationException;
use Mancer\Morpheus\Auth\UsernameLoginRateLimiter;
use Mancer\Morpheus\Models\Player;

class AuthenticatePlayerController extends Controller
{
    /**
     * Authenticate a player for Nyx.
     */
    public function __invoke(Request $request, UsernameLoginRateLimiter $limiter): JsonResponse
    {
        $request->validate([
            'username' => ['required', 'string'],
            'passphrase' => ['required', 'string'],
        ]);

        if ($limiter->tooManyAttempts($request)) {
            $seconds = $limiter->availableIn($request);

            throw ValidationException::withMessages([
                'username' => __('auth.throttle', [
                    'seconds' => $seconds,
                    'minutes' => (int) ceil($seconds / 60),
                ]),
            ])->status(429);
        }

        $player = Player::query()->where('username', $request->input('username'))->first();

        if (! $player instanceof Player || ! Hash::check($request->string('passphrase')->toString(), $player->passphrase)) {
            $limiter->increment($request);

            throw ValidationException::withMessages([
                'username' => __('auth.failed'),
            ]);
        }

        $limiter->clear($request);

        return response()->json([
            'player_id' => $player->id,
            'rem_id' => $player->rem_id,
        ]);
    }
}
