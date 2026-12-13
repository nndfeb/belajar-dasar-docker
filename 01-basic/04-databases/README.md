# 🗄️ Database di Container (Basic)

Semua database di bawah dijalankan dalam satu network `db-net`, masing-masing
dengan **named volume** agar datanya tidak hilang.

```bash
docker network create db-net
```

> Password di sini hanya untuk belajar. Jangan pakai di production.

---

## 1. PostgreSQL (cocok untuk Laravel, Node, Rust)
```bash
docker run -d --name postgres --network db-net \
  -e POSTGRES_USER=app \
  -e POSTGRES_PASSWORD=secret \
  -e POSTGRES_DB=appdb \
  -v pgdata:/var/lib/postgresql/data \
  -p 5432:5432 \
  postgres:17-alpine

docker logs -f postgres     # tunggu "database system is ready to accept connections"

docker exec -it postgres psql -U app -d appdb
```
Di dalam `psql`:
```sql
CREATE TABLE users (id SERIAL PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO users (name) VALUES ('Anoa'), ('Budi');
SELECT * FROM users;
\q
```
**Uji persistensi:**
```bash
docker rm -f postgres
# jalankan ulang perintah `docker run` di atas (volume pgdata sama)
docker exec -it postgres psql -U app -d appdb -c "SELECT * FROM users;"   # data masih ada ✅
```

## 2. MySQL (default favorit Laravel)
```bash
docker run -d --name mysql --network db-net \
  -e MYSQL_ROOT_PASSWORD=rootsecret \
  -e MYSQL_DATABASE=appdb \
  -e MYSQL_USER=app \
  -e MYSQL_PASSWORD=secret \
  -v mysqldata:/var/lib/mysql \
  -p 3306:3306 \
  mysql:8.4

docker exec -it mysql mysql -u app -psecret appdb
```
```sql
CREATE TABLE products (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(100));
INSERT INTO products (name) VALUES ('Kopi'), ('Teh');
SELECT * FROM products;
exit
```

## 3. Redis (cache, session, queue)
```bash
docker run -d --name redis --network db-net \
  -v redisdata:/data \
  redis:7-alpine redis-server --appendonly yes

docker exec -it redis redis-cli
```
```
SET pesan "halo redis"
GET pesan
INCR visitor
EXPIRE pesan 60
TTL pesan
exit
```
> Perhatikan: argumen setelah nama image (`redis-server --appendonly yes`)
> **menimpa `CMD`** bawaan image.

## 4. MongoDB (populer di ekosistem JavaScript)
```bash
docker run -d --name mongo --network db-net \
  -e MONGO_INITDB_ROOT_USERNAME=root \
  -e MONGO_INITDB_ROOT_PASSWORD=secret \
  -v mongodata:/data/db \
  -p 27017:27017 \
  mongo:8

docker exec -it mongo mongosh -u root -p secret
```
```js
use toko
db.products.insertOne({ name: "Kopi", price: 15000 })
db.products.find()
exit
```

## 5. Adminer — GUI database via browser
```bash
docker run -d --name adminer --network db-net -p 8081:8080 adminer
```
Buka http://localhost:8081 dan login:

| System | Server | User | Password | Database |
|--------|--------|------|----------|----------|
| PostgreSQL | `postgres` | app | secret | appdb |
| MySQL | `mysql` | app | secret | appdb |

> Kolom **Server** diisi **nama container**, bukan `localhost`, karena Adminer
> berada di network `db-net` yang sama. 💡

## 6. Koneksi dari aplikasi di laptop (tanpa container)
Karena port di-publish (`-p 5432:5432`), aplikasi yang berjalan langsung di
laptop bisa konek ke `localhost:5432`. Contoh string koneksi:
```
postgres://app:secret@localhost:5432/appdb
mysql://app:secret@localhost:3306/appdb
redis://localhost:6379        # (tambahkan -p 6379:6379 dulu)
mongodb://root:secret@localhost:27017
```

## 🧹 Bersih-bersih
```bash
docker rm -f postgres mysql redis mongo adminer
docker network rm db-net
docker volume ls
docker volume rm pgdata mysqldata redisdata mongodata   # data hilang permanen!
```

## 🤔 Refleksi
Mengetik perintah `docker run` panjang untuk tiap service itu **melelahkan dan
rawan salah**, kan? Itulah alasan kita butuh **Docker Compose** di Level 2. 🚀
