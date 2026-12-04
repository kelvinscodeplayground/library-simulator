-- SQLite flavor migration scripts

create table if not exists books (
    uuid text primary key not null,
    isbn text not null unique,
    title text not null,
    author text not null,
    published_year integer not null
);

CREATE INDEX IF NOT EXISTS idx_book_isbn ON books(isbn);

CREATE TABLE IF NOT EXISTS students (
    uuid TEXT PRIMARY KEY UNIQUE,
    student_id TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_student_student_id ON students(student_id);

CREATE TABLE IF NOT EXISTS borrow_records (
    uuid TEXT PRIMARY KEY UNIQUE,
    student_uuid TEXT NOT NULL,
    book_uuid TEXT NOT NULL,
    borrow_date DATETIME DEFAULT CURRENT_TIMESTAMP,
    return_date DATETIME,
    duration INTEGER, -- Duration in days, represeting how long the book shall be borrowed
    FOREIGN KEY (student_uuid) REFERENCES students(uuid),
    FOREIGN KEY (book_uuid) REFERENCES books(uuid)
);

CREATE INDEX IF NOT EXISTS idx_borrow_record_student_uuid ON borrow_records(student_uuid);
