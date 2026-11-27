<?php

declare(strict_types=1);

namespace Mancer\Morpheus\Contracts;

interface ChecksPlayerPermissions
{
    public function allows(mixed $player, string $permission): bool;
}
