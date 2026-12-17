#!/usr/bin/env node
// InkEscrow deterministic editorial checker. Zero dependencies.
// Usage: node check.js draft.md brief.json
// brief.json: {minWords,maxWords,requiredSections:[],minLinks,bannedPhrases:[]}
// Prints JSON report incl. sha256 draft hash (anchor this in submit()).
const fs = require("fs");
const crypto = require("crypto");

function check(draft, brief) {
  const words = draft.trim().split(/\s+/).filter(Boolean);
  // CJK chars count as words too (bilingual briefs).
  const cjk = (draft.match(/[\u4e00-\u9fff]/g) || []).length;
  const wordCount = words.length + cjk;
  const links = (draft.match(/https?:\/\/[^\s)]+/g) || []).length;
  const lower = draft.toLowerCase();
  const missing = (brief.requiredSections || []).filter(
    (s) => !lower.includes(String(s).toLowerCase())
  );
  const banned = (brief.bannedPhrases || []).filter((p) =>
    lower.includes(String(p).toLowerCase())
  );
  const checks = {
    wordRange:
      wordCount >= (brief.minWords ?? 0) &&
      wordCount <= (brief.maxWords ?? Infinity),
    sections: missing.length === 0,
    links: links >= (brief.minLinks ?? 0),
    bannedPhrases: banned.length === 0,
  };
  return {
    pass: Object.values(checks).every(Boolean),
    checks,
    wordCount,
    links,
    missingSections: missing,
    bannedFound: banned,
    draftHash: crypto.createHash("sha256").update(draft).digest("hex"),
  };
}

if (require.main === module) {
  const [draftPath, briefPath] = process.argv.slice(2);
  if (!draftPath || !briefPath) {
    console.error("usage: node check.js draft.md brief.json");
    process.exit(2);
  }
  const report = check(
    fs.readFileSync(draftPath, "utf8"),
    JSON.parse(fs.readFileSync(briefPath, "utf8"))
  );
  console.log(JSON.stringify(report, null, 2));
  process.exit(report.pass ? 0 : 1);
}
module.exports = { check };
