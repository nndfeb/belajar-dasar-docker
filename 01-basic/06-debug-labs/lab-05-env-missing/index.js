import http from 'node:http';

const secret = process.env.API_SECRET;
if (!secret || secret.length < 8) {
  console.error('FATAL: Environment variable API_SECRET wajib diisi (minimal 8 karakter)!');
  process.exit(1);
}

const port = Number(process.env.PORT || 3000);
http
  .createServer((req, res) => {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ ok: true, secretLength: secret.length }));
  })
  .listen(port, '0.0.0.0', () => console.log(`Lab 05 jalan di port ${port}`));
