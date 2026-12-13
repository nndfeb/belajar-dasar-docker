import express from 'express';
import pg from 'pg';

const app = express();
app.use(express.json());

// Semua nilai koneksi dibaca dari environment variable (-e saat `docker run`)
const pool = new pg.Pool({
  host: process.env.DB_HOST || 'localhost',
  port: Number(process.env.DB_PORT || 5432),
  user: process.env.DB_USER || 'app',
  password: process.env.DB_PASSWORD || 'secret',
  database: process.env.DB_NAME || 'buku_tamu',
});

// Pastikan tabel tersedia saat server mulai
await pool.query(`
  CREATE TABLE IF NOT EXISTS guests (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    message TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT now()
  )
`);

app.get('/health', async (req, res) => {
  try {
    await pool.query('SELECT 1');
    res.json({ status: 'ok', db_host: process.env.DB_HOST });
  } catch (err) {
    res.status(503).json({ status: 'error', message: err.message });
  }
});

app.get('/guests', async (req, res) => {
  const { rows } = await pool.query('SELECT * FROM guests ORDER BY id DESC');
  res.json(rows);
});

app.post('/guests', async (req, res) => {
  const { name, message } = req.body ?? {};
  if (!name || !message) {
    return res.status(422).json({ error: 'name dan message wajib diisi' });
  }
  const { rows } = await pool.query(
    'INSERT INTO guests (name, message) VALUES ($1, $2) RETURNING *',
    [name, message],
  );
  res.status(201).json(rows[0]);
});

const PORT = process.env.PORT || 3000;
app.listen(PORT, '0.0.0.0', () => {
  console.log(`Buku Tamu API jalan di port ${PORT} (DB_HOST=${process.env.DB_HOST})`);
});
