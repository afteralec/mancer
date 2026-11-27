<?php

declare(strict_types=1);

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Mancer\Morpheus\Contracts\ChecksPlayerPermissions;
use Mancer\Morpheus\Models\Player;

test('a permission check uses the configured checker', function () {
    config(['permissions.checker' => AllowChangelogsPublish::class]);

    expect(app(ChecksPlayerPermissions::class))->toBeInstanceOf(AllowChangelogsPublish::class);
    expect(Gate::allows('changelogs.publish'))->toBeTrue();
    expect(Gate::allows('changelogs.delete'))->toBeFalse();
});

test('a permission is denied when no checker is configured', function () {
    expect(Gate::allows('changelogs.publish'))->toBeFalse();
});

test('the permissions middleware allows a player who has every permission', function () {
    /** @var Mancer\Morpheus\Tests\TestCase $this */
    config(['permissions.checker' => AllowChangelogsPublish::class]);
    Route::middleware(['api', 'permissions:changelogs.publish'])->get('/admin/changelogs', fn () => 'ok');

    $this->actingAs(Player::factory()->create())
        ->getJson('/admin/changelogs')
        ->assertOk();
});

test('the permissions middleware rejects a player who is missing one', function () {
    /** @var Mancer\Morpheus\Tests\TestCase $this */
    config(['permissions.checker' => AllowChangelogsPublish::class]);
    Route::middleware(['api', 'permissions:changelogs.publish,changelogs.delete'])->get('/admin/changelogs', fn () => 'ok');

    $this->actingAs(Player::factory()->create())
        ->getJson('/admin/changelogs')
        ->assertForbidden();
});

test('the permission middleware allows a player who has any listed permission', function () {
    /** @var Mancer\Morpheus\Tests\TestCase $this */
    config(['permissions.checker' => AllowChangelogsPublish::class]);
    Route::middleware(['api', 'permission:changelogs.delete,changelogs.publish'])->get('/admin/changelogs', fn () => 'ok');

    $this->actingAs(Player::factory()->create())
        ->getJson('/admin/changelogs')
        ->assertOk();
});

test('player permission middleware rejects a guest', function () {
    /** @var Mancer\Morpheus\Tests\TestCase $this */
    config(['permissions.checker' => AllowChangelogsPublish::class]);
    Route::middleware(['api', 'permissions:changelogs.publish'])->get('/admin/changelogs', fn () => 'ok');

    $this->getJson('/admin/changelogs')->assertUnauthorized();
});

final class AllowChangelogsPublish implements ChecksPlayerPermissions
{
    public function allows(mixed $player, string $permission): bool
    {
        return $permission === 'changelogs.publish';
    }
}
