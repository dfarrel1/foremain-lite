/* The unschmuckify checkers, ported line for line to JavaScript so they run in the browser.
 *
 *   skills/unschmuckify-writing/scripts/check              -> Unschmuck.checkText(text)
 *   skills/unschmuckify-generated/scripts/check-generated  -> Unschmuck.checkGenerated(text, kind, diffLines)
 *
 * The patterns are not copied by hand: tools/build_unschmuckify_page.py reads them out of the Python scripts
 * into rules.js, so a rule changed in Python changes here on the next build. tools/test_unschmuckify_parity.py
 * runs both versions over the test corpus and the fixtures and requires the same hits.
 * Markdown and plain text only; the Python checker's HTML mode is not ported.
 */
(function (root) {
  "use strict";
  const FAIL = "FAIL", WARN = "WARN";
  let R = null;      // rules.js, read on first use
  let W = null;      // compiled writing rules
  let G = null;      // compiled generated-checker patterns

  // ------------------------------------------------------------ helpers that behave like Python's re

  function rx(src, flags) { return new RegExp(src, flags || ""); }
  const cache = new Map();
  function variant(re, extra) {            // the same pattern with extra flags, compiled once
    const key = re.source + "/" + re.flags + "+" + extra;
    let v = cache.get(key);
    if (!v) {
      const f = Array.from(new Set((re.flags.replace(/[gy]/g, "") + extra).split(""))).join("");
      v = new RegExp(re.source, f);
      cache.set(key, v);
    }
    return v;
  }
  function pmatch(re, s) {                 // re.match: anchored at the start
    const v = variant(re, "y"); v.lastIndex = 0; return v.exec(s);
  }
  function psearch(re, s) {                // re.search
    const v = variant(re, ""); return v.exec(s);
  }
  function pfinditer(re, s) {              // re.finditer, with group indices
    const v = variant(re, "gd"); v.lastIndex = 0; return Array.from(s.matchAll(v));
  }
  function pfindall(re, s) { return pfinditer(re, s).map(m => m[0]); }
  function psubAll(re, repl, s) { return s.replace(variant(re, "g"), repl); }
  function psub1(re, repl, s) {            // a ^-anchored re.sub replaces at most once
    return s.replace(variant(re, ""), repl);
  }
  function splitlines(text) {              // str.splitlines()
    const parts = text.split(new RegExp("\\r\\n|[\\n\\r\\v\\f\\x1c\\x1d\\x1e\\x85\\u2028\\u2029]"));
    if (parts.length && parts[parts.length - 1] === "" && text.length) parts.pop();
    return text.length ? parts : [];
  }
  const strip = s => s.replace(/^\s+|\s+$/g, "");
  const lstripChars = (s, chars) => { let i = 0; while (i < s.length && chars.includes(s[i])) i++; return s.slice(i); };
  const count = (s, sub) => s.split(sub).length - 1;
  const cp = s => Array.from(s);           // code points, as Python counts them
  function cut60(s) { const a = cp(s); return a.length <= 60 ? s : a.slice(0, 57).join("") + "..."; }
  function cmp(a, b) {                     // Python tuple ordering
    for (let i = 0; i < Math.min(a.length, b.length); i++) {
      if (a[i] === b[i]) continue;
      if (typeof a[i] === "boolean") return (a[i] ? 1 : 0) - (b[i] ? 1 : 0);
      return a[i] < b[i] ? -1 : 1;
    }
    return a.length - b.length;
  }

  function load() {
    if (R) return;
    R = root.UNSCH_RULES;
    if (!R) throw new Error("rules.js is not loaded");
    const wr = R.writing;
    W = {
      rules: wr.rules.map(([id, sev, src, flags, hint]) => [id, sev, rx(src, flags), hint]),
      hedges: rx(wr.hedges, ""),
      words: wr.words.map(([src, flags, plain]) => [rx(src, flags), plain]),
      known: new Set(wr.known),
      cap: wr.warnCap,
    };
    G = { rx: {}, T: R.generated.T, hint: {}, known: new Set(R.generated.known), cap: R.generated.maxWarn };
    for (const [name, [src, flags]] of Object.entries(R.generated.rx)) G.rx[name] = rx(src, flags);
    for (const [id, , , hint] of R.generated.rules) G.hint[id] = hint;
  }

  // ------------------------------------------------------------ writing: scripts/check

  function textParagraphs(text) {
    const paras = [];
    let cur = [], start = null, fence = null;
    const lines = splitlines(text);
    let skipTo = 0;
    if (lines.length && strip(lines[0]) === "---") {
      skipTo = 0;
      for (let i = 1; i < lines.length; i++) if (strip(lines[i]) === "---") { skipTo = i + 1; break; }
    }
    const flush = () => { if (cur.length) paras.push([start, cur.join("\n")]); cur = []; start = null; };
    for (let idx = 0; idx < lines.length; idx++) {
      const n = idx + 1, raw = lines[idx];
      if (n <= skipTo) continue;
      const s = strip(raw);
      const s3 = s.slice(0, 3);
      if (s3 === "```" || s3 === "~~~") {
        fence = fence === s3 ? null : (fence || s3);
        flush();
        continue;
      }
      if (fence) continue;
      if (!s) { flush(); continue; }
      let body = s.replace(/^(?:[-*+]|\d+\.)\s+/, "");
      body = body.replace(/^(?:\*\*|_)/, "");
      if (s.startsWith(">") || /^(?:Bad|Before)\b\s*:/.test(body)) { flush(); continue; }
      let line = raw.replace(/`[^`]*`/g, "CODE");
      line = line.replace(/<!--(?!\s*unschmuck-ok).*?-->/g, " ");
      line = line.replace(/<(?!!--)[^>]+>/g, " ");
      const newblock = /^\s*(?:[-*+]\s|\d+\.\s|#|\|)/.test(raw);
      if (newblock) flush();
      if (start === null) start = n;
      cur.push(line);
      if (newblock && (s.startsWith("#") || s.startsWith("|"))) flush();
    }
    flush();
    return paras;
  }

  const SENT_END = /(?<=[.!?])["')\]]*\s+(?=[A-Z0-9"'(\[])|\n(?=\s*(?:[-*+]|\d+\.)\s)/g;
  function sentences(para) {
    const out = [];
    let pos = 0;
    SENT_END.lastIndex = 0;
    for (const m of para.matchAll(SENT_END)) { out.push([pos, para.slice(pos, m.index)]); pos = m.index + m[0].length; }
    if (pos < para.length) out.push([pos, para.slice(pos)]);
    return out;
  }

  function exemptPara(para, offset, rid) {
    const ls = offset > 0 ? para.lastIndexOf("\n", offset - 1) + 1 : 0;
    const le = para.indexOf("\n", offset);
    const line = para.slice(ls, le >= 0 ? le : undefined);
    const m = /unschmuck-ok:\s*([\w ,-]+)/.exec(line);
    return !!m && (m[1].split(/[\s,]+/).includes(rid) || m[1].includes("all"));
  }

  function checkParagraph(para) {
    const hits = [];  // [offset, sev, rid, match, hint, end, span]
    for (const [rid, sev, re, hint] of W.rules) {
      const named = re.source.includes("(?<h>");
      for (const m of pfinditer(re, para)) {
        const useH = named && m.groups && m.groups.h;
        const text = useH ? m.groups.h : m[0];
        const st = useH ? m.indices.groups.h[0] : m.index;
        const en = useH ? m.indices.groups.h[1] : m.index + m[0].length;
        const lead = text.length - lstripChars(text, ".!?;:( \n").length;
        hits.push([st + lead, sev, rid, strip(text.slice(lead)), hint, en, null]);
      }
    }
    for (const [re, plain] of W.words) {
      for (const m of pfinditer(re, para)) hits.push([m.index, WARN, "jargon", m[0], plain, m.index + m[0].length, null]);
    }
    let shorts = 0;
    for (const [off, s] of sentences(para)) {
      const st = s.replace(/^\s+/, "");
      const probe = st.startsWith("May ") ? st : st.slice(0, 1).toLowerCase() + st.slice(1);
      const found = pfindall(W.hedges, probe);
      if (found.length >= 2) {
        hits.push([off, FAIL, "hedge-stack", found.join(", "),
          "keep at most one qualifier; say what would settle the uncertainty", off, strip(s)]);
      }
      const dashes = count(s, "—") + count(s, " -- ");
      if (dashes >= 2) {
        hits.push([off, FAIL, "em-dash", cp(strip(s)).slice(0, 60).join(""),
          "two dashes in one sentence: split it, or use commas or parentheses", off, strip(s)]);
      } else if (dashes === 1) {
        hits.push([off, WARN, "em-dash", cp(strip(s)).slice(0, 60).join(""), "use a comma, colon or full stop instead", off, strip(s)]);
      }
      const n = (s.match(/[A-Za-z']+/g) || []).length;
      if (n > 0 && n <= 3 && strip(s).endsWith(".")) {
        shorts += 1;
        if (shorts >= 3) {
          hits.push([off, FAIL, "staccato", strip(s),
            "three fragments in a row read as a slogan; write one sentence with the facts", off, strip(s)]);
        }
      } else {
        shorts = 0;
      }
    }
    hits.sort((a, b) => cmp([a[1] !== FAIL, a[0], -a[5]], [b[1] !== FAIL, b[0], -b[5]]));
    const out = [], spans = [];
    for (const h of hits) {
      const start = h[0], end = Math.max(h[5], h[0] + 1);
      if (exemptPara(para, start, h[2])) continue;
      const whole = h[2] === "hedge-stack" || h[2] === "em-dash" || h[2] === "staccato";
      if (spans.some(([s, e, r, sev]) => (r === h[2] && start < e && end > s)
          || (sev === FAIL && s <= start && end <= e && !whole))) continue;
      spans.push([start, end, h[2], h[1]]);
      out.push(h);
    }
    out.sort((a, b) => cmp(a.slice(0, 5), b.slice(0, 5)));
    return out;
  }

  const TOKEN = /[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9]|[A-Za-z0-9]/g;
  const CODE = /^[A-Za-z]{1,2}-?[0-9]{1,4}$/;
  const isUp = c => c >= "A" && c <= "Z";
  const isDig = c => c >= "0" && c <= "9";

  function checkReferences(paras) {
    const acronyms = new Map(), codes = new Map(), defined = new Set();
    for (const [line, para] of paras) {
      for (const m of para.matchAll(/\(([A-Z][A-Z0-9]{1,5})s?\)|\b([A-Z][A-Z0-9]{1,5})s? \(/g)) defined.add(m[1] || m[2]);
      for (const tok of (para.match(TOKEN) || [])) {
        if (tok === "CODE") continue;
        if (CODE.test(tok) && !("vV".includes(tok[0]) && tok.length > 1 && /^\d+$/.test(tok.slice(1))) && !W.known.has(tok)) {
          if (!codes.has(tok)) codes.set(tok, line);
          continue;
        }
        for (const part of tok.split("-")) {
          if (part.length >= 2 && part.length <= 6 && isUp(part[0])
              && cp(part).every(c => isUp(c) || isDig(c))
              && cp(part).filter(isUp).length >= 2 && !W.known.has(part)) {
            if (!acronyms.has(part)) acronyms.set(part, line);
          }
        }
      }
    }
    const hits = [];
    for (const [tok, line] of acronyms) {
      if (!defined.has(tok) && !defined.has(tok.replace(/s+$/, ""))) {
        hits.push([line, WARN, "undefined-acronym", tok, "spell it out once, or use the plain words"]);
      }
    }
    for (const [tok, line] of codes) hits.push([line, WARN, "unexplained-code", tok, "say what it names beside it, or drop the code"]);
    return hits;
  }

  function listicle(paras) {
    const hits = [];
    let run = [];
    const close = () => {
      if (run.length >= 6) {
        hits.push([run[0], WARN, "listicle", `${run.length} fragment items`,
          "a run of fragments hides how the items relate; write the sentences"]);
      }
    };
    for (const [line, para] of paras) {
      if (/^\s*(?:[-*+]|\d+\.)\s/.test(para) && (para.match(/[A-Za-z']+/g) || []).length <= 4) { run.push(line); continue; }
      close();
      run = [];
    }
    close();
    return hits;
  }

  /* -> {hits: [[line, sev, rid, match, hint, span]], words}. span is text to highlight in the source. */
  function checkText(text) {
    load();
    const paras = textParagraphs(text);
    let hits = [];
    for (const [line, para] of paras) {
      for (const h of checkParagraph(para)) {
        const [off, sev, rid, match, hint, end, sent] = h;
        hits.push([line + count(para.slice(0, off), "\n"), sev, rid, match, hint, sent || para.slice(off, end)]);
      }
    }
    hits = hits.concat(checkReferences(paras).map(h => h.concat([h[3]])));
    hits = hits.concat(listicle(paras).map(h => h.concat([null])));
    hits.sort((a, b) => cmp([a[0], a[1] !== FAIL], [b[0], b[1] !== FAIL]));
    const words = paras.reduce((t, [, p]) => t + (p.match(/[A-Za-z']+/g) || []).length, 0);
    return { hits, words };
  }

  function report(path, res, strict) {   // the lines `check` prints
    const out = [];
    const fails = res.hits.filter(h => h[1] === FAIL).length, warns = res.hits.length - fails;
    let shown = 0;
    for (const [line, sev, rid, match, hint] of res.hits) {
      if (sev === WARN && ++shown > W.cap) continue;
      out.push(`${path}:${line}: ${sev} ${rid} "${cut60(match)}" -> ${hint}`);
    }
    if (warns > W.cap) out.push(`... ${warns - W.cap} more WARN (--all to show)`);
    const verdict = fails || (strict && warns) ? "FAIL" : "PASS";
    out.push(`check: ${verdict} ${path}: ${fails} fail, ${warns} warn, ${res.words} words checked`);
    return { lines: out, fails, warns, verdict };
  }

  // ------------------------------------------------------------ generated: scripts/check-generated

  function readLines(text) {
    const X = G.rx, out = [];
    let fence = null;
    const lines = splitlines(text);
    let skip = 0;
    if (lines.length && strip(lines[0]) === "---") {
      for (let i = 1; i < lines.length; i++) if (strip(lines[i]) === "---") { skip = i + 1; break; }
    }
    lines.forEach((raw, idx) => {
      const n = idx + 1, s = strip(raw);
      if (n <= skip) { out.push([n, raw, "", "fence"]); return; }
      const s3 = s.slice(0, 3);
      if (s3 === "```" || s3 === "~~~") { fence = fence === s3 ? null : (fence || s3); out.push([n, raw, "", "fence"]); return; }
      if (fence || (raw.startsWith("    ") && !pmatch(X.BULLET, raw))) { out.push([n, raw, "", "fence"]); return; }
      let clean = raw.replace(/`[^`]*`/g, "CODE");
      clean = clean.replace(/<!--(?!\s*unschmuck-ok).*?-->/g, " ");
      clean = clean.replace(/\]\([^)]*\)/g, "]");
      const body = psub1(X.BULLET, "", s);
      let k;
      if (!s) k = "blank";
      else if (s.startsWith(">")) k = "quote";
      else if (/^(?:\*\*)?(?:Bad|Before)\b\s*:/.test(body)) k = "bad";
      else if (s.startsWith("#") || /^\*\*[^*]{1,60}\*\*:?$/.test(s) || /^[A-Z][\w /&-]{1,40}:$/.test(s)) k = "head";
      else if (pmatch(X.BULLET, raw)) k = "bullet";
      else if (s.startsWith("|")) k = "table";
      else k = "text";
      out.push([n, raw, clean, k]);
    });
    return out;
  }

  function proseSentences(lines) {
    const sents = [];
    let para = [], start = null;
    const flush = () => {
      if (para.length) {
        const joined = para.join(" ");
        let pos = 0;
        const ms = pfinditer(G.rx.SENT_END, joined);
        for (const m of ms.concat([null])) {
          const end = m ? m.index : joined.length;
          const s = strip(joined.slice(pos, end));
          if (s) sents.push([start, s]);
          if (m) pos = m.index + m[0].length;
        }
      }
      para = []; start = null;
    };
    for (const [n, raw, clean, k] of lines) {
      if (k === "text" && !/^\s*(?:signed-off-by|co-authored-by|reviewed-by|change-id|fixes|closes|refs?)\s*:/i.test(raw)) {
        if (start === null) start = n;
        para.push(strip(clean));
      } else flush();
    }
    flush();
    return sents;
  }

  function guessKind(path, text) {
    const name = (path.split("/").pop() || "").toLowerCase();
    if (name.includes("changelog") || name === "changes.md" || name.includes("history")) return "changelog";
    if (name.includes("release")) return "release";
    if (name.includes("status") || name.includes("report") || name.includes("standup")) return "status";
    if (name.includes("commit") || name.endsWith(".commit")) return "commit";
    if (/^#{1,3}\s*\[?v?\d+\.\d+(?:\.\d+)?\]?(?:\s*-\s*\d{4}-\d\d-\d\d)?\s*$/m.test(text)) return "changelog";
    const tl = splitlines(strip(text));
    const first = strip(text) ? tl[0] : "";
    const all = splitlines(text);
    if (/^(?:[a-z]+(?:\([^)]*\))?!?: |\S.{0,71}$)/.test(first) && (all.length < 2 || !strip(all[1]))) {
      if (!first.startsWith("#")) return "commit";
    }
    return "pr";
  }

  function exemptRaw(raw, rid) {
    const m = /unschmuck-ok:\s*([\w ,-]+)/.exec(raw);
    return !!m && (m[1].split(/[\s,]+/).includes(rid) || m[1].includes("all"));
  }
  const cut = s => cut60(strip(s.replace(/\s+/g, " ")));

  /* -> {hits: [[line, sev, rid, match, hint]], words}, as check() in check-generated. */
  function checkGeneratedOnly(text, kind, diffLines) {
    load();
    const X = G.rx, T = G.T;
    const lines = readLines(text);
    const byN = new Map(lines.map(([n, raw]) => [n, raw]));
    const hits = [];
    const hit = (n, sev, rid, match) => { if (!exemptRaw(byN.get(n) || "", rid)) hits.push([n, sev, rid, cut(match), G.hint[rid]]); };
    const checked = lines.filter(l => !["fence", "quote", "bad", "blank"].includes(l[3]));
    const sents = proseSentences(lines);
    const bullets = lines.filter(l => l[3] === "bullet").map(([n, raw, clean]) => [n, raw, clean]);
    const words = lines.reduce((t, [, raw, , k]) => t + (k !== "fence" ? (raw.match(/[A-Za-z0-9']+/g) || []).length : 0), 0);

    if (kind === "commit" && checked.length && (checked[0][3] === "text" || checked[0][3] === "head")) {
      const [n0, , clean0] = checked[0];
      if (!sents.length || sents[0][0] !== n0) sents.unshift([n0, strip(clean0)]);
    }

    // no-orientation
    if (["pr", "commit", "release", "status"].includes(kind)) {
      if (!sents.length) {
        const n = checked.length ? checked[0][0] : 1;
        hit(n, FAIL, "no-orientation", checked.length ? "no opening sentence" : "empty");
      } else {
        const [n, first] = sents[0];
        if (pmatch(X.OPENER_FAIL, first)) hit(n, FAIL, "no-orientation", first);
        else if (kind !== "commit" && !sents.slice(0, 2).some(([, s]) => psearch(X.EFFECT, s))) hit(n, WARN, "no-orientation", first);
      }
    }
    const headLines = lines.filter(l => l[3] === "head").map(([n, raw]) => [n, raw]);
    if (kind === "pr" && headLines.length && headLines[0][0] === (checked.length ? checked[0][0] : 0)) {
      const [n, raw] = headLines[0];
      if (/^#+\s*(?:summary|what|changes|overview|description)\s*:?\s*$/i.test(strip(raw))) hit(n, FAIL, "no-orientation", strip(raw));
    }

    // file-dump
    let rows = bullets.map(([n, raw]) => [n, psub1(X.BULLET, "", strip(raw))]);
    rows = rows.concat(lines.filter(([, raw, , k]) => k === "table" && !/^\|?\s*:?-{3,}/.test(strip(raw)))
      .map(([n, raw]) => [n, strip(strip(raw).replace(/^\|+|\|+$/g, "").split("|")[0])]));
    const pathy = rows.filter(([, r]) => pmatch(X.PATH, r));
    if (rows.length >= T.file_dump_min && pathy.length > T.file_dump_share * rows.length) {
      hit(pathy[0][0], FAIL, "file-dump", `${pathy.length} of ${rows.length} bullets start with a path`);
    }

    // line-restatement
    const restate = bullets.map(([n, raw]) => [n, psub1(X.BULLET, "", strip(raw))])
      .filter(([, r]) => pmatch(X.RESTATE, r) && !psearch(X.REASON, r));
    if (restate.length > T.restate_fail) hit(restate[0][0], FAIL, "line-restatement", `${restate.length} bullets restate the diff`);
    else if (restate.length > T.restate_warn) hit(restate[0][0], WARN, "line-restatement", `${restate.length} bullets restate the diff`);

    // insider-reference
    const refs = new Map();
    for (const [n, raw, , k] of lines) {
      if (k === "quote" || k === "bad" || k === "fence" || exemptRaw(raw, "insider-reference")) continue;
      if (/^\s*(?:(?:fixes|closes|refs?|reverts?|link)\s*:|(?:fixes|closes|resolves) #\d|\(?cherry picked from commit)/i.test(raw)) continue;
      for (const which of ["SHA", "TICKET", "SHORT"]) {
        for (const m of pfinditer(X[which], raw)) {
          const tok = m[0];
          if (G.known.has(tok.toUpperCase()) || G.known.has(tok)) continue;
          if (which === "SHORT" && !pmatch(X.SHORT_CASE, tok) && !/^(?:lane|track|wave|phase|group|row)/i.test(tok)) continue;
          if (which === "SHORT" && /^[A-Z]\d/.test(tok) && tok !== tok.toUpperCase()) continue;
          const end = m.index + tok.length;
          const after = raw.slice(end, end + 3);
          if (/^\s?\(\s?["'A-Za-z]/.test(after) && !/^\s?\((?:squash|harness|head)\b/.test(raw.slice(end, end + 10))) continue;
          if (!refs.has(tok)) refs.set(tok, n);
        }
      }
    }
    if (refs.size > T.insider_fail) hit(Math.min(...refs.values()), FAIL, "insider-reference", Array.from(refs.keys()).slice(0, 6).join(", "));
    else if (refs.size > T.insider_warn) hit(Math.min(...refs.values()), WARN, "insider-reference", Array.from(refs.keys()).join(", "));

    // emoji-headers
    checked.forEach(([n, raw, , k], i) => {
      if ((k === "head" || (kind === "commit" && i === 0)) && psearch(X.EMOJI, raw)) hit(n, FAIL, "emoji-headers", strip(raw));
    });

    // this-pr-boilerplate
    const seq = lines.map(([n, raw, , k]) => [n, raw, k]);
    seq.forEach(([n, raw, k], i) => {
      if (k !== "head") return;
      let title = strip(strip(raw).replace(/^#+\s*|\*\*|:$/g, ""));
      title = strip(psubAll(X.EMOJI, "", title));
      if (!pmatch(X.TEMPLATE_HEADS, title)) return;
      const body = [];
      for (const [, raw2, k2] of seq.slice(i + 1)) {
        if (k2 === "head") break;
        if (strip(raw2)) body.push(strip(raw2));
      }
      const content = body.filter(b => !pmatch(X.EMPTY_BODY, strip(psub1(X.BULLET, "", b))));
      if (!content.length) hit(n, FAIL, "this-pr-boilerplate", strip(raw));
    });
    for (const [n, s] of sents.slice(1)) {
      if (/^this (?:pr|pull request|commit|change|patch)\b/i.test(s)) hit(n, WARN, "this-pr-boilerplate", s);
    }

    // test-plan-theater
    lines.forEach(([n, raw, clean, k], i) => {
      if (["fence", "quote", "bad", "blank"].includes(k)) return;
      const m = psearch(X.THEATER, clean);
      if (!m) return;
      const end = m.index + m[0].length;
      const near = clean.slice(end) + " " + lines.slice(i + 1, i + 2).map(p => p[1]).join(" ");
      if (!psearch(X.EVIDENCE, near) && !psearch(X.EVIDENCE, clean.slice(0, m.index))) hit(n, FAIL, "test-plan-theater", strip(raw));
    });

    // length-mismatch
    if (diffLines !== null && diffLines !== undefined && words > T.length_per_line * diffLines + T.length_base) {
      hit(1, WARN, "length-mismatch", `${words} words for ${diffLines} changed lines`);
    }

    // commits-not-effects
    if (kind === "changelog" || kind === "release") {
      const entries = bullets.map(([, raw]) => psub1(X.BULLET, "", strip(raw)));
      const commitish = entries.filter(e => pmatch(X.COMMIT_ENTRY, e.replace(/^`?[0-9a-f]{7,40}`?\s*[-:]?\s*/, "")) || psearch(X.SHA, e));
      if (entries.length >= T.commits_min && commitish.length > T.commits_share * entries.length) {
        hit(bullets[0][0], FAIL, "commits-not-effects", `${commitish.length} of ${entries.length} entries are commits`);
      }
    }

    // vague-improvements, inflated-verbs, generated-footer
    checked.forEach(([n, , clean], i) => {
      const m = psearch(X.VAGUE, clean);
      if (m) hit(n, FAIL, "vague-improvements", m[0]);
      else if (kind === "commit" && i === 0 && pmatch(X.VAGUE_SUBJECT, strip(clean))) hit(n, FAIL, "vague-improvements", strip(clean));
      for (const mm of pfinditer(X.INFLATED, clean)) hit(n, WARN, "inflated-verbs", mm[0]);
    });
    for (const [n, raw, , k] of lines) if (k !== "fence" && psearch(X.FOOTER, raw)) hit(n, WARN, "generated-footer", strip(raw));

    // buried-breaking
    const firstPara = sents.length ? sents.filter(([n]) => n === sents[0][0]).map(([, s]) => s) : [];
    let early = firstPara.slice(0, T.breaking_sentences).join(" ");
    early += " " + checked.slice(0, 1).map(l => l[1]).join(" ");
    for (const [n, raw, clean, k] of checked) {
      if (psearch(X.BREAKING, clean) && !psearch(X.BREAKING, early) && !/breaking changes?:?\s*none/i.test(clean)) {
        if (pmatch(X.TEMPLATE_HEADS, strip(strip(raw).replace(/^#+\s*|\*\*|:$/g, ""))) && k === "head") continue;
        hit(n, FAIL, "buried-breaking", strip(raw));
        break;
      }
    }

    // changelog-no-version
    if (kind === "changelog") {
      const vheads = lines.filter(([, raw, , k]) => k === "head" && pmatch(X.VERSION_HEAD, strip(raw))).map(([n, raw]) => [n, raw]);
      if (!vheads.length) hit(checked.length ? checked[0][0] : 1, WARN, "changelog-no-version", "no version heading");
      for (const [n, raw] of vheads) {
        if (!psearch(X.DATE, raw) && !raw.toLowerCase().includes("unreleased")) hit(n, WARN, "changelog-no-version", strip(raw));
      }
    }

    // status-no-word
    if (kind === "status" && !psearch(X.STATUS, checked.map(l => l[2]).join(" "))) {
      hit(checked.length ? checked[0][0] : 1, WARN, "status-no-word", checked.length ? strip(checked[0][1]) : "empty");
    }

    hits.sort((a, b) => cmp([a[0], a[1] !== FAIL], [b[0], b[1] !== FAIL]));
    return { hits, words };
  }

  /* check-generated as its main() runs it: its own rules plus the prose checker's FAIL hits. */
  function checkGenerated(text, kind, diffLines) {
    const res = checkGeneratedOnly(text, kind, diffLines);
    const prose = checkText(text).hits.filter(h => h[1] === FAIL)
      .map(([line, sev, rid, match, hint, span]) => [line, sev, "prose:" + rid, cut(match), hint, span]);
    const hits = res.hits.concat(prose);
    hits.sort((a, b) => cmp([a[0], a[1] !== FAIL], [b[0], b[1] !== FAIL]));
    return { hits, words: res.words, kind };
  }

  function reportGenerated(path, res, strict) {
    const fails = res.hits.filter(h => h[1] === FAIL), warns = res.hits.filter(h => h[1] === WARN);
    const shownW = warns.slice(0, G.cap);
    const out = fails.concat(shownW).sort((a, b) => cmp([a[0], a[1] !== FAIL], [b[0], b[1] !== FAIL]))
      .map(([line, sev, rid, match, hint]) => `${path}:${line}: ${sev} ${rid} "${match}" -> ${hint}`);
    if (warns.length > shownW.length) out.push(`... ${warns.length - shownW.length} more WARN (--all to show)`);
    const verdict = fails.length || (strict && warns.length) ? "FAIL" : "PASS";
    out.push(`check: ${verdict} ${path} (kind ${res.kind}): ${fails.length} fail, ${warns.length} warn, ${res.words} words`);
    return { lines: out, fails: fails.length, warns: warns.length, verdict };
  }

  const api = { checkText, report, checkGenerated, checkGeneratedOnly, reportGenerated, guessKind, FAIL, WARN };
  root.Unschmuck = api;
  if (typeof module !== "undefined" && module.exports) module.exports = api;
})(typeof window !== "undefined" ? window : globalThis);
