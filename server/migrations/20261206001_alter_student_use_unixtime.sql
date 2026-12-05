-- SQLite flavor sql syntax

-- Change data type of the `created_at` column from datetime to integer (Unix timestamp)
ALTER TABLE students
    RENAME TO students_old;

CREATE TABLE students (
    uuid TEXT PRIMARY KEY UNIQUE,
    student_id TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    created_at INTEGER DEFAULT (strftime('%s', 'now'))
);

INSERT INTO students (uuid, student_id, name, email, created_at)
SELECT uuid, student_id, name, email, strftime('%s', created_at) FROM students_old;

DROP TABLE students_old;
