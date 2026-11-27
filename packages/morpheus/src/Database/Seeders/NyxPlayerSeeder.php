<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Support\Str;
use Mancer\Morpheus\Models\Player;
use RuntimeException;

class NyxPlayerSeeder extends Seeder
{
    /**
     * Create the Nyx service player and write its Sanctum token to the key file.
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
        }

        $this->syncToken($player);
    }

    private function createPlayer(string $username): Player
    {
        $data = [
            'username' => $username,
            'name' => config('nyx.name'),
            'passphrase' => Str::password(),
        ];

        if (config('nyx.email')) {
            $data['email'] = config('nyx.email');
            $data['email_verified_at'] = now();
        }

        return Player::query()->create($data);
    }

    private function syncToken(Player $player): void
    {
        $name = config('nyx.token_name');
        if (! is_string($name) || $name === '') {
            $name = 'nyx';
        }

        $abilities = config('nyx.token_abilities');
        if (! is_array($abilities)) {
            $abilities = ['nyx:player:auth'];
        }

        $player->tokens()->where('name', $name)->delete();
        $issued = $player->createToken($name, $abilities);
        $this->writeKey($issued->plainTextToken);
    }

    private function writeKey(string $plain): void
    {
        $path = config('nyx.key');
        if (! is_string($path) || $path === '') {
            throw new RuntimeException('The Nyx key path is missing.');
        }

        $directory = dirname($path);
        if (! is_dir($directory) && ! mkdir($directory, 0700, true) && ! is_dir($directory)) {
            throw new RuntimeException("Unable to create {$directory}.");
        }

        if (file_put_contents($path, $plain) === false) {
            throw new RuntimeException("Unable to write the Nyx key to {$path}.");
        }

        chmod($path, 0600);
    }
}
