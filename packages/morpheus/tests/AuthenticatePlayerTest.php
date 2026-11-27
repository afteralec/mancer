<?php

declare(strict_types=1);

use Mancer\Morpheus\Database\Seeders\NyxPlayerSeeder;
use Mancer\Morpheus\Models\Player;
use Mancer\Morpheus\Tests\TestCase;

test('player can authenticate with valid credentials', function () {
    /** @var TestCase $this */
    $token = Player::factory()->create()->createToken('test-token', ['nyx:player:auth']);
    $player = Player::factory()->create();

    $response = $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'password',
        ]);

    $player->refresh();

    $response->assertOk()
        ->assertJson([
            'player_id' => $player->id,
            'rem_id' => $player->rem_id,
        ]);
});

test('authentication fails with invalid credentials', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();
    $token = $player->createToken('test-token', ['nyx:player:auth']);

    $response = $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'wrong-passphrase',
        ]);

    $response->assertStatus(422)
        ->assertJsonValidationErrors(['username']);
});

test('authentication fails without sanctum token', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();

    $response = $this->postJson('/api/login', [
        'username' => $player->username,
        'passphrase' => 'password',
    ]);

    $response->assertUnauthorized();
});

test('authentication fails with missing credentials', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();
    $token = $player->createToken('test-token', ['nyx:player:auth']);

    $response = $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', []);

    $response->assertStatus(422)
        ->assertJsonValidationErrors(['username', 'passphrase']);
});

test('configured nyx token authenticates player login', function () {
    /** @var TestCase $this */
    $key = tempnam(sys_get_temp_dir(), 'nyx');
    config([
        'nyx.key' => $key,
        'nyx.username' => 'mancer_nyx',
        'nyx.token_name' => 'nyx',
        'nyx.token_abilities' => ['nyx:player:auth'],
    ]);

    $player = Player::factory()->create();

    $this->seed(NyxPlayerSeeder::class);

    $plain = file_get_contents($key);
    $response = $this->withToken(is_string($plain) ? $plain : '')->postJson('/api/login', [
        'username' => $player->username,
        'passphrase' => 'password',
    ]);

    $player->refresh();

    $response->assertOk()
        ->assertJson([
            'player_id' => $player->id,
            'rem_id' => $player->rem_id,
        ]);
});

test('authentication fails without required ability', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();
    $token = $player->createToken('test-token', ['other:ability']);

    $response = $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'password',
        ]);

    $response->assertForbidden();
});

test('authentication locks after five failed attempts for that username', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();
    $token = $player->createToken('test-token', ['nyx:player:auth']);

    for ($attempt = 0; $attempt < 5; $attempt++) {
        $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
            ->postJson('/api/login', [
                'username' => $player->username,
                'passphrase' => 'wrong-passphrase',
            ])
            ->assertStatus(422)
            ->assertJsonValidationErrors(['username']);
    }

    $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'password',
        ])
        ->assertTooManyRequests()
        ->assertJsonValidationErrors(['username']);
});

test('a locked username does not lock a different player', function () {
    /** @var TestCase $this */
    $locked = Player::factory()->create();
    $other = Player::factory()->create();
    $token = $locked->createToken('test-token', ['nyx:player:auth']);

    for ($attempt = 0; $attempt < 5; $attempt++) {
        $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
            ->postJson('/api/login', [
                'username' => $locked->username,
                'passphrase' => 'wrong-passphrase',
            ])
            ->assertStatus(422);
    }

    $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $other->username,
            'passphrase' => 'password',
        ])
        ->assertOk()
        ->assertJson([
            'player_id' => $other->id,
            'rem_id' => $other->rem_id,
        ]);
});

test('a successful login clears the username lockout', function () {
    /** @var TestCase $this */
    $player = Player::factory()->create();
    $token = $player->createToken('test-token', ['nyx:player:auth']);

    for ($attempt = 0; $attempt < 4; $attempt++) {
        $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
            ->postJson('/api/login', [
                'username' => $player->username,
                'passphrase' => 'wrong-passphrase',
            ])
            ->assertStatus(422);
    }

    $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'password',
        ])
        ->assertOk();

    for ($attempt = 0; $attempt < 5; $attempt++) {
        $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
            ->postJson('/api/login', [
                'username' => $player->username,
                'passphrase' => 'wrong-passphrase',
            ])
            ->assertStatus(422);
    }

    $this->withHeader('Authorization', 'Bearer '.$token->plainTextToken)
        ->postJson('/api/login', [
            'username' => $player->username,
            'passphrase' => 'wrong-passphrase',
        ])
        ->assertTooManyRequests();
});
