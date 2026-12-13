import express from 'express';

const app = express();
const PORT = 3000;

app.get('/', (req, res) => {
  res.json({ status: 'fixed', message: 'Berhasil diakses dari luar container!' });
});

// BUG SENGAJA: cek alamat host tempat server listen!
app.listen(PORT, '127.0.0.1', () => {
  console.log(`Server berjalan di port ${PORT}`);
});
