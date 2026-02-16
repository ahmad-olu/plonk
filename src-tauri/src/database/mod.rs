// Copyright (C) 2025 Olukotun Ahmad
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Result};

pub fn init_db() -> Result<Connection> {
    let db_path = dirs::data_dir()
        .unwrap()
        .join("blocker-app")
        .join("data.db");

    std::fs::create_dir_all(db_path.parent().unwrap()).unwrap(); //TODO: catch this gracefully
    let conn = Connection::open(db_path)?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS blocked_sites (
            id INTEGER PRIMARY KEY,
            domain TEXT NOT NULL UNIQUE,
            category TEXT,
            added_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            is_active BOOLEAN DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS block_attempts (
            id INTEGER PRIMARY KEY,
            domain TEXT NOT NULL,
            timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            user_note TEXT
        );

        CREATE TABLE IF NOT EXISTS accountability_partners (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT,
            phone TEXT,
            notify_on_attempt BOOLEAN DEFAULT 1,
            notify_on_disable BOOLEAN DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS streak_data (
            id INTEGER PRIMARY KEY,
            date DATE NOT NULL UNIQUE,
            clean_day BOOLEAN DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS urge_logs (
            id INTEGER PRIMARY KEY,
            timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            intensity INTEGER CHECK(intensity BETWEEN 1 AND 10),
            trigger TEXT,
            coping_action TEXT
        );

        CREATE TABLE IF NOT EXISTS habits (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            completed_at TIMESTAMP
        );
        ",
    )?;

    Ok(conn)
}
