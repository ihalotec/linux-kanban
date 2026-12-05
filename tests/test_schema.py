import sqlite3
import tempfile
import unittest
from pathlib import Path

MIGRATION = (
    Path(__file__).resolve().parents[1] / "migrations" / "0001_local_board.sql"
).read_text(encoding="utf-8")


class LocalBoardSchema(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name) / "board.sqlite"
        self.db = self.open_db()
        self.addCleanup(self.db.close)
        self.db.executescript(MIGRATION)
        with self.db:
            self.db.executemany("INSERT INTO projects VALUES (?, ?)", [(1, "A"), (2, "B")])
            self.db.executemany(
                "INSERT INTO lanes VALUES (?, ?, ?, ?)",
                [(11, 1, "To Do", 0), (12, 1, "Doing", 1), (21, 2, "To Do", 0)],
            )
            self.db.execute("INSERT INTO cards VALUES (1, 1, 11, 'Test', 0)")

    def open_db(self):
        db = sqlite3.connect(self.path)
        db.execute("PRAGMA foreign_keys = ON")
        return db

    def test_rejects_cross_project_move(self):
        with self.assertRaises(sqlite3.IntegrityError), self.db:
            self.db.execute("UPDATE cards SET lane_id=21 WHERE id=1")
        self.assertEqual(self.db.execute("SELECT lane_id FROM cards").fetchone(), (11,))

    def test_move_and_event_survive_reopen(self):
        with self.db:
            self.db.execute("UPDATE cards SET lane_id=12 WHERE id=1")
            self.db.execute("INSERT INTO card_events VALUES (1, 1, 'move', '{}', 1000)")
        with self.open_db() as reopened:
            self.addCleanup(reopened.close)
            self.assertEqual(reopened.execute("SELECT lane_id FROM cards").fetchone(), (12,))
            self.assertEqual(reopened.execute("SELECT kind FROM card_events").fetchone(), ("move",))

    def test_failed_event_rolls_back_move(self):
        with self.assertRaises(sqlite3.IntegrityError), self.db:
            self.db.execute("UPDATE cards SET lane_id=12 WHERE id=1")
            self.db.execute("INSERT INTO card_events VALUES (1, 1, 'move', 'invalid JSON', 1000)")
        self.assertEqual(self.db.execute("SELECT lane_id FROM cards").fetchone(), (11,))
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM card_events").fetchone(), (0,))
