<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Models;

use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Str;
use Laravel\Sanctum\HasApiTokens;
use Mancer\Morpheus\Database\Factories\PlayerFactory;

/**
 * @property string $rem_id
 */
#[Fillable(['username', 'name', 'email', 'passphrase'])]
#[Hidden(['passphrase', 'remember_token'])]
class Player extends Authenticatable
{
    /** @use HasFactory<PlayerFactory> */
    use HasApiTokens, HasFactory;

    protected static function newFactory(): PlayerFactory
    {
        return PlayerFactory::new();
    }

    protected static function booted(): void
    {
        static::creating(function (Player $player): void {
            if (! is_string($player->rem_id) || $player->rem_id === '') {
                $player->rem_id = (string) Str::uuid7();
            }
        });
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'passphrase' => 'hashed',
        ];
    }

    public function getAuthPassword(): string
    {
        return $this->passphrase;
    }
}
