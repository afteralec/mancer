<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\Hash;
use Mancer\Morpheus\Models\Player;

class TestPlayerSeeder extends Seeder
{
    /**
     * Create the local test player.
     */
    public function run(): void
    {
        if (Player::query()->where('username', 'testplayer')->exists()) {
            return;
        }

        $passphrase = env('TEST_PLAYER_PASSPHRASE', 'password');
        if (! is_string($passphrase) || $passphrase === '') {
            $passphrase = 'password';
        }

        Player::factory()->create([
            'username' => 'testplayer',
            'name' => 'Test Player',
            'email' => 'test@example.com',
            'passphrase' => Hash::make($passphrase),
        ]);
    }
}
