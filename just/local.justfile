set working-directory := ".."

# The rem project in ./local.

# Create the rem project in ./local. MANCER_ROOT points it at this checkout.
fresh:
    MANCER_ROOT="{{ justfile_directory() }}" cargo run -p mancer -- new rem --path local

# Replace the rem project in ./local.
refresh:
    -test -f local/mancer/docker/compose.local.yaml && ids="$(docker compose -f local/mancer/docker/compose.local.yaml ps -aq)" && test -n "$ids" && docker compose -f local/mancer/docker/compose.local.yaml down
    -test -f local/mancer/server/compose.sail.yaml && WWWUSER="$(id -u)" WWWGROUP="$(id -g)" sh -c 'ids=$(docker compose -p server -f local/mancer/server/compose.sail.yaml ps -aq); test -n "$ids" && docker compose -p server -f local/mancer/server/compose.sail.yaml down -v'
    -docker network rm mancer
    -docker volume rm server_sail-pgsql
    rm -rf ./local
    just local::fresh

# Start the rem project. Extra args go to Sail and Compose, for example `just local::up --build`.
up *args:
    docker network inspect mancer >/dev/null 2>&1 || docker network create mancer
    cd local/mancer/server && ./vendor/bin/sail up -d {{ args }}
    docker compose -f local/mancer/docker/compose.local.yaml up -d --remove-orphans {{ args }}

# Stop the rem project.
down:
    docker compose -f local/mancer/docker/compose.local.yaml down
    cd local/mancer/server && ./vendor/bin/sail down
    docker network inspect mancer >/dev/null 2>&1 && docker network rm mancer

# Seed the rem database. Sail must already be up, and install has migrated.
seed:
    cd local/mancer/server && ./vendor/bin/sail artisan db:seed --force --no-interaction
