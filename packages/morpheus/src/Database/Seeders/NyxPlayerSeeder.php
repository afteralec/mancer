<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\Hash;
use Mancer\Morpheus\Models\Player;

class NyxPlayerSeeder extends Seeder
{
    /**
     * Create the Nyx service player and store the hash of NYX_TOKEN.
     *
     * Nyx sends that same value as SMITHY_TOKEN.
     */
    public function run(): void
    {
        $username = config('nyx.username');
        if (! is_string($username) || $username === '') {
            return;
        }

        $player = Player::query()->where('username', $username)->first();

        if (! $player instanceof Player) {
            $player = $this->createPlayer($username);
            if (! $player instanceof Player) {
                return;
            }
        }

        $this->syncToken($player);
    }

    private function createPlayer(string $username): ?Player
    {
        $passphrase = config('nyx.passphrase');
        if (! is_string($passphrase) || $passphrase === '') {
            return null;
        }

        $data = [
            'username' => $username,
            'name' => config('nyx.name'),
            'passphrase' => Hash::make($passphrase),
        ];

        if (config('nyx.email')) {
            $data['email'] = config('nyx.email');
            $data['email_verified_at'] = now();
        }

        return Player::query()->create($data);
    }

    private function syncToken(Player $player): void
    {
        $plain = config('nyx.token');
        if (! is_string($plain) || $plain === '') {
            return;
        }

        $player->tokens()->updateOrCreate(
            ['name' => config('nyx.token_name')],
            [
                'token' => hash('sha256', $plain),
                'abilities' => config('nyx.token_abilities'),
            ],
        );
    }
}
