<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Database\Seeders;

use Illuminate\Database\Seeder;

class DatabaseSeeder extends Seeder
{
    /**
     * Seed the Nyx service player and the local test player.
     */
    public function run(): void
    {
        $this->call([
            NyxPlayerSeeder::class,
            TestPlayerSeeder::class,
        ]);
    }
}
