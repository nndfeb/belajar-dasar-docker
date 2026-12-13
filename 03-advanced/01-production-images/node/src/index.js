import express from 'express';
import { MongoClient } from 'mongodb';
import { createClient } from 'redis';

const PORT = process.env.PORT || 3000;
const CACHE_KEY = 'products:all';

const mongo = new MongoClient(process.env.MONGO_URL);
const redis = createClient({ url: process.env.REDIS_URL });
redis.on('error', (err) => console.error('Redis error:', err.message));

await mongo.connect();
await redis.connect();
const products = mongo.db().collection('products'); // nama DB diambil dari MONGO_URL

const app = express();
app.use(express.json());

app.get('/health', async (req, res) => {
  try {
    await mongo.db().command({ ping: 1 });
    await redis.ping();
    res.json({ status: 'ok' });
  } catch (err) {
    res.status(503).json({ status: 'error', error: err.message });
  }
});

// GET dengan cache Redis 30 detik
app.get('/products', async (req, res) => {
  const cached = await redis.get(CACHE_KEY);
  if (cached) return res.set('X-Cache', 'HIT').json(JSON.parse(cached));

  const data = await products.find().limit(100).toArray();
  await redis.set(CACHE_KEY, JSON.stringify(data), { EX: 30 });
  res.set('X-Cache', 'MISS').json(data);
});

app.post('/products', async (req, res) => {
  const { name, price } = req.body ?? {};
  if (!name || typeof price !== 'number') {
    return res.status(422).json({ error: 'name (string) dan price (number) wajib' });
  }
  const doc = { name, price, createdAt: new Date() };
  await products.insertOne(doc);
  await redis.del(CACHE_KEY); // invalidasi cache
  res.status(201).json(doc);
});

const server = app.listen(PORT, '0.0.0.0', () => console.log(`Node catalog di port ${PORT}`));

// Graceful shutdown: `docker stop` mengirim SIGTERM, beri waktu menutup koneksi
const shutdown = async (signal) => {
  console.log(`${signal} diterima, shutting down...`);
  server.close();
  await Promise.allSettled([mongo.close(), redis.quit()]);
  process.exit(0);
};
process.on('SIGTERM', shutdown);
process.on('SIGINT', shutdown);
