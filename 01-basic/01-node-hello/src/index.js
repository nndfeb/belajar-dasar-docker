import express from 'express';
import os from 'node:os';

const app = express();
const PORT = process.env.PORT || 3000;
const GREETING = process.env.GREETING || 'Halo dari Docker';

app.get('/', (req, res) => {
  res.json({
    message: GREETING,
    hostname: os.hostname(), // = ID container
    node: process.version,
  });
});

app.listen(PORT, '0.0.0.0', () => {
  console.log(`Server jalan di port ${PORT}`);
});
