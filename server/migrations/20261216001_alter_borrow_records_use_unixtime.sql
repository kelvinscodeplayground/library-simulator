-- SQLite flavor sql syntax

-- Change data type of the `borrow_date` and `return_date` column from datetime to integer (Unix timestamp)
ALTER TABLE borrow_records
    RENAME TO borrow_records_old;

CREATE TABLE borrow_records (
    uuid TEXT PRIMARY KEY UNIQUE,
    student_uuid TEXT NOT NULL,
    book_uuid TEXT NOT NULL,
    borrow_date INTEGER DEFAULT (strftime('%s', 'now')),
    return_date INTEGER,
    duration INTEGER, -- Duration in days, representing how long the book shall be borrowed
    FOREIGN KEY (student_uuid) REFERENCES students(uuid),
    FOREIGN KEY (book_uuid) REFERENCES books(uuid)
);

INSERT INTO borrow_records (uuid, student_uuid, book_uuid, borrow_date, return_date, duration)
SELECT uuid, student_uuid, book_uuid, strftime('%s', borrow_date), strftime('%s', return_date), duration FROM borrow_records_old;
