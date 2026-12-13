-- File di /docker-entrypoint-initdb.d/ dieksekusi otomatis oleh image postgres
-- HANYA saat volume data masih kosong (pertama kali dibuat).
CREATE TABLE IF NOT EXISTS todos (
  id         SERIAL PRIMARY KEY,
  title      TEXT        NOT NULL,
  done       BOOLEAN     NOT NULL DEFAULT false,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO todos (title) VALUES
  ('Belajar Docker Compose'),
  ('Pahami healthcheck'),
  ('Coba hot reload');
