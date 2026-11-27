<?php

declare(strict_types=1);

use Illuminate\Support\Facades\Route;
use Laravel\Sanctum\Http\Middleware\CheckAbilities;
use Mancer\Morpheus\Http\Controllers\AuthenticatePlayerController;

Route::post('/login', AuthenticatePlayerController::class)
    ->middleware(['auth:sanctum', CheckAbilities::class.':nyx:player:auth']);
