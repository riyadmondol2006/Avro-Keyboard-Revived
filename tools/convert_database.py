#!/usr/bin/env python3
"""Convert the legacy Avro Database.db3 (SQLite) into plain-text data files
embedded by avro-core at compile time.

Usage: python3 tools/convert_database.py assets/Database.db3 crates/avro-core/data
"""
import sqlite3
import sys
from pathlib import Path

TABLES = ['A', 'AA', 'I', 'II', 'U', 'UU', 'RRI', 'E', 'OI', 'O', 'OU', 'B', 'BH',
          'C', 'CH', 'D', 'Dd', 'Dh', 'Ddh', 'G', 'Gh', 'H', 'J', 'JH', 'K', 'KH',
          'L', 'M', 'N', 'NYA', 'NGA', 'NN', 'P', 'PH', 'R', 'RR', 'RRH', 'S', 'SH',
          'SS', 'T', 'TT', 'TH', 'TTH', 'Y', 'Z', 'Khandatta']


def main():
    db, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(f'file:{db}?mode=ro', uri=True)
    with open(out / 'dictionary.txt', 'w', encoding='utf-8', newline='\n') as f:
        f.write('# Avro Phonetic word list (from the original Avro Keyboard database, MPL-2.0)\n')
        for t in TABLES:
            words = [r[0].strip() for r in con.execute(f'SELECT Words FROM "{t}"') if r[0] and r[0].strip()]
            f.write(f'@{t}\n')
            for w in words:
                f.write(w + '\n')
    with open(out / 'suffix.txt', 'w', encoding='utf-8', newline='\n') as f:
        f.write('# English suffix -> Bangla suffix\n')
        for en, bn in con.execute('SELECT English, Bangla FROM Suffix'):
            if en and bn:
                f.write(f'{en.strip()} {bn.strip()}\n')


if __name__ == '__main__':
    main()
