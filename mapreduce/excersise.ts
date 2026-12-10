import {
  Worker,
  isMainThread,
  parentPort,
  workerData,
} from "node:worker_threads";

interface Ballot {
  ballot_id: string;
  time: string;
  candidate_id: string;
  district_id: string;
}
interface Candidate {
  candidate_id: string;
  name: string;
  party: string;
}
interface District {
  district_id: string;
  province: string;
}
export interface Winner {
  winner: string;
  party: string;
  counts: number;
}
export type ElectionResult = Record<string, Winner>;
interface ProvinceChunk {
  province: string;
  ballots: Ballot[];
}
// Candidate ID → vote count; records cross worker boundaries, maps merge totals.
export type CandidateVoteCounts = Record<string, number>;
type CandidateVoteTally = Map<string, number>;

export interface PartialResult {
  province: string;
  counts: CandidateVoteCounts;
}

export function parseLines<T>(input: string, fields: readonly string[]): T[] {
  return input.split(/\r?\n/).flatMap((line, index) => {
    if (!line.trim()) return [];
    try {
      const value = JSON.parse(line);
      if (
        !value ||
        typeof value !== "object" ||
        fields.some((field) => typeof value[field] !== "string")
      ) {
        throw new Error(`expected string fields: ${fields.join(", ")}`);
      }
      return [value as T];
    } catch (error) {
      throw new Error(
        `line ${index + 1}: ${error instanceof Error ? error.message : error}`,
      );
    }
  });
}

// # Chunk — bounded tasks containing ballots from only one province.
export function* chunk(
  input: string,
  districtInput: string,
  chunkSize = 1000,
): Generator<ProvinceChunk> {
  if (!Number.isSafeInteger(chunkSize) || chunkSize <= 0)
    throw new Error("chunkSize must be a positive integer");
  const districts = new Map(
    parseLines<District>(districtInput, ["district_id", "province"]).map(
      (district) => [district.district_id, district.province],
    ),
  );
  const partitions = new Map<string, Ballot[]>();
  for (const ballot of parseLines<Ballot>(input, [
    "ballot_id",
    "time",
    "candidate_id",
    "district_id",
  ])) {
    const province = districts.get(ballot.district_id);
    if (province === undefined)
      throw new Error(`unknown district: ${ballot.district_id}`);
    if (!partitions.has(province)) partitions.set(province, []);
    const ballots = partitions.get(province)!;
    ballots.push(ballot);
    if (ballots.length === chunkSize) {
      yield { province, ballots };
      partitions.delete(province);
    }
  }
  for (const [province, ballots] of partitions) yield { province, ballots };
}

// Worker entry point: reuse this file rather than introducing another module.
if (!isMainThread) {
  parentPort!.postMessage(map(workerData));
  parentPort!.close();
}

// # Work — bounded batches of real workers. Results retain chunk order.
export async function work(
  chunks: Iterable<ProvinceChunk>,
  workers = 2,
): Promise<PartialResult[]> {
  if (!Number.isSafeInteger(workers) || workers <= 0)
    throw new Error("workers must be a positive integer");
  const results: PartialResult[] = [];
  const iterator = chunks[Symbol.iterator]();
  let done = false;
  while (!done) {
    const active: Worker[] = [];
    const batch: Promise<PartialResult>[] = [];
    try {
      for (let index = 0; index < workers; index++) {
        const next = iterator.next();
        if (next.done) {
          done = true;
          break;
        }
        batch.push(
          new Promise((resolve, reject) => {
            const worker = new Worker(new URL(import.meta.url), {
              workerData: next.value,
            });
            active.push(worker);
            let received = false;
            worker.once("message", (value: PartialResult) => {
              received = true;
              resolve(value);
            });
            worker.once("error", reject);
            worker.once("exit", (code: number) => {
              if (!received)
                reject(
                  new Error(
                    `map worker exited without a result (code ${code})`,
                  ),
                );
            });
          }),
        );
      }
      results.push(...(await Promise.all(batch)));
    } finally {
      await Promise.all(active.map((worker) => worker.terminate()));
    }
  }
  return results;
}

// # Map — guarantee to have data of one single province
// But one province can be map to multiple workers
export function map(input: ProvinceChunk): PartialResult {
  const counts: CandidateVoteCounts = Object.create(null);
  for (const ballot of input.ballots)
    counts[ballot.candidate_id] = (counts[ballot.candidate_id] ?? 0) + 1;
  return { province: input.province, counts };
}

export function reduce(
  results: PartialResult[],
  candidateInput: string,
): ElectionResult {
  const candidates = new Map(
    parseLines<Candidate>(candidateInput, [
      "candidate_id",
      "name",
      "party",
    ]).map((candidate) => [candidate.candidate_id, candidate]),
  );
  const totals = new Map<string, CandidateVoteTally>();
  for (const { province, counts } of results) {
    if (!totals.has(province)) totals.set(province, new Map());
    const tally = totals.get(province)!;
    for (const [id, count] of Object.entries(counts)) {
      if (!candidates.has(id)) throw new Error(`unknown candidate: ${id}`);
      tally.set(id, (tally.get(id) ?? 0) + count);
    }
  }
  const winners: ElectionResult = Object.create(null);
  for (const [province, tally] of totals) {
    const ranked = [...tally].sort((a, b) => b[1] - a[1]);
    if (!ranked.length) continue;
    const [id, counts] = ranked[0]!;
    if (ranked[1]?.[1] === counts)
      throw new Error(`tied winner in province: ${province}`);
    const candidate = candidates.get(id)!;
    winners[province] = { winner: candidate.name, party: candidate.party, counts };
  }
  return winners;
}

export async function main(
  files: {
    ballots: string | URL;
    candidates: string | URL;
    districts: string | URL;
  },
  workers = 2,
  chunkSize = 1000,
): Promise<ElectionResult> {
  const [ballots, candidates, districts] = await Promise.all([
    Bun.file(files.ballots).text(),
    Bun.file(files.candidates).text(),
    Bun.file(files.districts).text(),
  ]);
  return reduce(
    await work(chunk(ballots, districts, chunkSize), workers),
    candidates,
  );
}

if (isMainThread && import.meta.main) {
  const results = await main({
    ballots: new URL("./data/election/ballots.jsonl", import.meta.url),
    candidates: new URL("./data/election/candidates.jsonl", import.meta.url),
    districts: new URL("./data/election/districts.jsonl", import.meta.url),
  });
  console.log(JSON.stringify(results, null, 2));
}
