CREATE TABLE instances
(
    id               INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    name             TEXT    UNIQUE NOT NULL,
    factorio_version TEXT    NOT NULL
)
