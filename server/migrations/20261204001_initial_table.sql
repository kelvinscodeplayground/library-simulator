-- SQLite flavor migration scripts

create table if not exists books (
    uuid text primary key not null,
    isbn text not null,
    title text not null,
    author text not null,
    published_year integer not null
);
