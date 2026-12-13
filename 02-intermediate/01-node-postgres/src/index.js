import express from 'express';
import pg from 'pg';

const app = express();
app.use(express.json());

// Konfigurasi dibaca dari environment variable (diisi docker compose dari file .env)
const pool = new pg.Pool({
  host: process.env.DB_HOST,       // = nama service di compose: "postgres"
  port: Number(process.env.DB_PORT || 5432),
  user: process.env.DB_USER,
  password: process.env.DB_PASSWORD,
  database: process.env.DB_NAME,
});

app.get('/health', async (req, res) => {
  try {
    await pool.query('SELECT 1');
    res.json({ status: 'ok', db: 'connected' });
  } catch (err) {
    res.status(503).json({ status: 'error', db: err.message });
  }
});

app.get('/todos', async (req, res) => {
  const { rows } = await pool.query('SELECT * FROM todos ORDER BY id');
  res.json(rows);
});

app.post('/todos', async (req, res) => {
  const { title } = req.body ?? {};
  if (!title) return res.status(422).json({ error: 'title wajib diisi' });
  const { rows } = await pool.query(
    'INSERT INTO todos (title) VALUES ($1) RETURNING *',
    [title],
  );
  res.status(201).json(rows[0]);
});

app.patch('/todos/:id/done', async (req, res) => {
  const { rows } = await pool.query(
    'UPDATE todos SET done = true WHERE id = $1 RETURNING *',
    [req.params.id],
  );
  if (!rows.length) return res.status(404).json({ error: 'tidak ditemukan' });
  res.json(rows[0]);
});

const PORT = process.env.PORT || 3000;
app.listen(PORT, '0.0.0.0', () => console.log(`API jalan di port ${PORT}`));
