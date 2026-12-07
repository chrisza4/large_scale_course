import { Database } from "bun:sqlite";
import { RedisClient } from "bun";

export interface User {
  id: string;
  name: string;
}

export class UserRepository {
  constructor(private db: Database) {}

  async getUser(id: string): Promise<User | null> {
    return this.db
      .query<User, [string]>("SELECT * FROM users WHERE id = ?")
      .get(id);
  }
}

function setupDatabase(): Database {
  const db = new Database(`cache-read.db`);
  db.run("CREATE TABLE IF NOT EXISTS users (id TEXT PRIMARY KEY, name TEXT)");
  db.run("INSERT OR IGNORE INTO users (id, name) VALUES ('1', 'Alice')");
  return db;
}

async function main() {
  const db = setupDatabase();
  const redis = new RedisClient("redis://localhost:6379");

  const repository = new UserRepository(db);

  // Read-aside: the caller checks and populates the cache.
  const id = "1";
  const cacheKey = `user:${id}`;
  const cached = await redis.get(cacheKey);
  if (cached) {
    console.log(`[cache hit] user ${id}`);
    console.log(JSON.parse(cached));
  } else {
    console.log(`[cache miss] user ${id}`);
    const user = await repository.getUser(id);
    if (user) {
      await redis.set(cacheKey, JSON.stringify(user), "EX", 60);
    }
    console.log(user);
  }

  redis.close();
  db.close();
}

main();
