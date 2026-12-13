import express from 'express';

const app = express();
app.get('/', (req, res) => res.json({ version: 1 }));
app.listen(3000, '0.0.0.0', () => console.log('Lab 04 jalan di port 3000'));
