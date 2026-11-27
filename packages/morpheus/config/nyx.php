<?php

declare(strict_types=1);

return [
    /*
    |--------------------------------------------------------------------------
    | Nyx Service User
    |--------------------------------------------------------------------------
    |
    | Sanctum credentials for the Nyx proxy. Nyx sends `token` as SMITHY_TOKEN.
    |
    */

    'token_name' => env('NYX_TOKEN_NAME', 'nyx'),

    'token' => env('NYX_TOKEN'),

    'token_abilities' => [
        'nyx:player:auth',
    ],

    'username' => env('NYX_USERNAME', 'mancer_nyx'),

    'name' => env('NYX_NAME', 'Nyx'),

    'email' => env('NYX_EMAIL'),

    'passphrase' => env('NYX_PASSPHRASE'),
];
