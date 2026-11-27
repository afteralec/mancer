<?php

declare(strict_types=1);

return [
    /*
    |--------------------------------------------------------------------------
    | Nyx Service User
    |--------------------------------------------------------------------------
    |
    | Sanctum credentials for the Nyx proxy. This is generated automatically
    | during project setup.
    */

    'key' => env('NYX_KEY', '/secrets/keys/nyx'),

    'token_name' => env('NYX_TOKEN_NAME', 'nyx'),

    'token_abilities' => [
        'nyx:player:auth',
    ],

    'username' => env('NYX_USERNAME', 'mancer_nyx'),

    'name' => env('NYX_NAME', 'Nyx'),

    'email' => env('NYX_EMAIL'),
];
