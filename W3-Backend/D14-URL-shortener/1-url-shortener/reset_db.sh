#!/bin/bash

# chmod +x reset_db.sh


# Exit on error
set -e

# Load .env file (containing PGUSER, PGPASSWORD, PGDATABASE, etc.)
source .env

echo "Terminating all connections to database: $PGDATABASE"
psql -h 127.0.0.1 -U "$PGUSER" -d postgres -c "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '$PGDATABASE';"

echo "Dropping database: $PGDATABASE"
psql -h 127.0.0.1 -U "$PGUSER" -d postgres -c "DROP DATABASE IF EXISTS $PGDATABASE;"

echo "Creating database: $PGDATABASE"
psql -h 127.0.0.1 -U "$PGUSER" -d postgres -c "CREATE DATABASE $PGDATABASE;"

echo "Running migrations with sqlx"
sqlx migrate run

echo "Done ✔️"