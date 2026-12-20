// components/UpdateBanner.jsx — offers a new Mythix release when one is out
import React, { useEffect, useState } from "react";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export default function UpdateBanner() {
  const [update, setUpdate] = useState(null);
  const [state, setState]   = useState("idle"); // idle | downloading | error
  const [pct, setPct]       = useState(0);

  useEffect(() => {
    // Give startup a moment, then look once. Dev builds and installs the
    // updater can't replace (e.g. a distro package) just stay quiet.
    const t = setTimeout(() => { check().then((u) => u && setUpdate(u)).catch(() => {}); }, 4000);
    return () => clearTimeout(t);
  }, []);

  if (!update) return null;

  async function install() {
    setState("downloading");
    let total = 0, done = 0;
    try {
      await update.downloadAndInstall((ev) => {
        if (ev.event === "Started") total = ev.data.contentLength || 0;
        if (ev.event === "Progress") { done += ev.data.chunkLength; if (total) setPct(Math.round(done * 100 / total)); }
      });
      await relaunch();
    } catch {
      setState("error");
    }
  }

  return (
    <div style={{
      display:"flex", alignItems:"center", gap:12, padding:"8px 16px",
      background:"var(--bg-2)", borderBottom:"1px solid var(--border)", fontSize:13,
    }}>
      <span style={{ flex:1, color:"var(--text-1)" }}>
        {state === "error"
          ? "The update couldn't be installed. You can grab it from the Releases page."
          : <>Mythix <b>{update.version}</b> is out.</>}
      </span>
      {state === "downloading"
        ? <span style={{ fontFamily:"var(--font-mono)", fontSize:11, color:"var(--lime)" }}>Downloading… {pct ? `${pct}%` : ""}</span>
        : state !== "error" && <button className="btn btn--primary btn--sm" onClick={install}>Update and restart</button>}
      <button className="btn btn--ghost btn--sm" onClick={() => setUpdate(null)}>Later</button>
    </div>
  );
}
