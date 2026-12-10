import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { chunk, main, map, reduce } from "./excersise";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

let ballots: string, candidates: string, districts: string;
beforeAll(async () => {
  [ballots, candidates, districts] = (await Promise.all(
    ["ballots", "candidates", "districts"].map((name) =>
      Bun.file(
        new URL(`./data/election/${name}.jsonl`, import.meta.url),
      ).text(),
    ),
  )) as [string, string, string];
});

const files = {
  ballots: new URL("./data/election/ballots.jsonl", import.meta.url),
  candidates: new URL("./data/election/candidates.jsonl", import.meta.url),
  districts: new URL("./data/election/districts.jsonl", import.meta.url),
};

// Materialize custom inputs; the production main owns the entire pipeline.
async function fixtureFiles(ballots: string, candidates: string, districts: string) {
  const directory = await mkdtemp(join(tmpdir(), "election-"));
  directories.push(directory);
  const paths = {
    ballots: join(directory, "ballots.jsonl"),
    candidates: join(directory, "candidates.jsonl"),
    districts: join(directory, "districts.jsonl"),
  };
  await Promise.all([
    Bun.write(paths.ballots, ballots),
    Bun.write(paths.candidates, candidates),
    Bun.write(paths.districts, districts),
  ]);
  return paths;
}

const directories: string[] = [];
afterAll(async () => {
  await Promise.all(directories.map(path => rm(path, { recursive: true, force: true })));
});

const expected = {
  Bangkok: { winner: "Anan", party: "Forward", counts: 57 },
  "Chiang Mai": { winner: "Chai", party: "Forward", counts: 92 },
};

describe("election internals", () => {
  test("chunks stay province-specific and retain every candidate count", () => {
    const chunks = [...chunk(ballots, districts, 3)];
    expect(chunks.every(part => part.ballots.length > 0 && part.ballots.length <= 3)).toBe(true);
    expect(chunks.filter(part => part.province === "Bangkok").length).toBeGreaterThan(1);
    const provinces = new Map(districts.trim().split(/\r?\n/).map(line => {
      const district = JSON.parse(line);
      return [district.district_id, district.province];
    }));
    for (const part of chunks)
      expect(part.ballots.every(ballot => provinces.get(ballot.district_id) === part.province)).toBe(true);
    const partials = chunks.map(map);
    expect(reduce(partials, candidates)).toEqual(expected);
    expect(reduce(partials.reverse(), candidates)).toEqual(expected);
    expect(() => [...chunk(ballots, districts, 0)]).toThrow("chunkSize must be a positive integer");
  });

  test("merges losing candidates across chunks before selecting a winner", () => {
    expect(reduce([
      { province: "Bangkok", counts: { C1: 30, C2: 20 } },
      { province: "Bangkok", counts: { C1: 10, C2: 40 } },
    ], candidates)).toEqual({
      Bangkok: { winner: "Bua", party: "Unity", counts: 60 },
    });
  });
});

describe("election pipeline", () => {
  test("returns winners keyed by province using defaults", async () => {
    expect(await main(files)).toEqual(expected);
  });

  test("keeps interleaved districts together and rejects only a final tie", async () => {
    const districtRows = [
      { district_id: "D1", province: "Bangkok" },
      { district_id: "D2", province: "Bangkok" },
    ]
      .map((row) => JSON.stringify(row))
      .join("\n");
    const ballotRows = [
      ["C2", "D1"],
      ["C1", "D1"],
      ["C1", "D2"],
      ["C2", "D2"],
    ]
      .map(([candidate_id, district_id], index) =>
        JSON.stringify({
          ballot_id: `T${index}`,
          time: "2026-02-08T08:00:00+07:00",
          candidate_id,
          district_id,
        }),
      )
      .join("\n");
    const tiedFiles = await fixtureFiles(ballotRows, candidates, districtRows);
    await expect(main(tiedFiles, 2, 2)).rejects.toThrow("tied winner in province: Bangkok");
    const extraVote = JSON.stringify({ ballot_id: "T5", time: "now", candidate_id: "C1", district_id: "D2" });
    const winningFiles = await fixtureFiles(`${ballotRows}\n${extraVote}`, candidates, districtRows);
    for (const workers of [1, 2, 8]) {
      expect(await main(winningFiles, workers, 2)).toEqual({
        Bangkok: { winner: "Anan", party: "Forward", counts: 3 },
      });
    }
  });

  test("results do not depend on worker count", async () => {
    for (const workers of [1, 2, 8]) expect(await main(files, workers)).toEqual(expected);
    await expect(main(files, 0)).rejects.toThrow("workers must be a positive integer");
  });

  test("rejects missing candidate and district references", async () => {
    await expect(main(await fixtureFiles(ballots, "", districts))).rejects.toThrow(
      "unknown candidate:",
    );
    await expect(main(await fixtureFiles(ballots, candidates, ""))).rejects.toThrow(
      "unknown district:",
    );
  });

  test("handles empty input, blank lines, and CRLF", async () => {
    expect(await main(await fixtureFiles("", candidates, districts))).toEqual({});
    expect(await main(await fixtureFiles("\n  \n", candidates, districts))).toEqual({});
    expect(
      await main(await fixtureFiles(ballots.replaceAll("\n", "\r\n"), candidates, districts)),
    ).toEqual(expected);
  });

  test("rejects malformed JSON and invalid field types", async () => {
    await expect(main(await fixtureFiles("not JSON", candidates, districts))).rejects.toThrow(
      "line 1:",
    );
    await expect(
      main(await fixtureFiles('{"ballot_id":42}', candidates, districts)),
    ).rejects.toThrow("expected string fields");
    await expect(main(await fixtureFiles(ballots, "not JSON", districts))).rejects.toThrow(
      "line 1:",
    );
  });
});
