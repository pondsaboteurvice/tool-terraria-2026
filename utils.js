// tool-terraria-2026 — state dump (pb28-23bed4)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[pb28-23bed4]", list.join(", ")));
// 8wpv-f691
