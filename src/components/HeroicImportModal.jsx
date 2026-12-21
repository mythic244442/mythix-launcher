// components/HeroicImportModal.jsx — add games installed through Heroic (GOG, Epic, Amazon)
import React, { useEffect, useState } from "react";
import { api } from "../tauri.js";

const STORE_LABEL = { gog: "GOG", egs: "Epic", amazon: "Amazon" };
const mono = (color = "var(--text-2)") => ({ fontFamily:"var(--font-mono)", fontSize:10, color });

export default function HeroicImportModal({ onImported, onClose, toast }) {
  const [games, setGames]   = useState(null);
  const [tools, setTools]   = useState([]);
  const [tool, setTool]     = useState("");
  const [busy, setBusy]     = useState(null);
  const [err, setErr]       = useState("");

  async function load() {
    setErr("");
    try {
      const [g, t] = await Promise.all([api.scanHeroic(), api.getCompatTools()]);
      setGames(g); setTools(t);
      if (t.length > 0 && !tool) setTool(t[0].path);
    } catch (e) { setErr(String(e)); setGames([]); }
  }
  useEffect(() => { load(); }, []);

  async function add(g) {
    setBusy(`${g.store}:${g.app_name}`); setErr("");
    try {
      await api.importHeroicGame(g, tool || null);
      toast?.(`Imported ${g.title}`, "success");
      onImported?.();
      await load();
    } catch (e) { setErr(String(e)); }
    finally { setBusy(null); }
  }

  return (
    <div className="modal-backdrop" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <div className="modal">
        <div className="modal__header">
          <span className="modal__title">Import from Heroic</span>
          <button className="modal__close" onClick={onClose} data-nav-close>✕</button>
        </div>

        {tools.length > 0 && (
          <div className="form-group">
            <label className="form-label">Compatibility tool</label>
            <select className="form-select" value={tool} onChange={(e) => setTool(e.target.value)}>
              {tools.map((t) => <option key={t.path} value={t.path}>[{t.kind}] {t.name}</option>)}
            </select>
          </div>
        )}

        {games === null
          ? <p style={mono()}>Reading Heroic's library…</p>
          : games.length === 0
            ? <p style={{ fontSize:13, color:"var(--text-2)" }}>
                No installed Windows games found in Heroic (GOG, Epic or Amazon).
              </p>
            : <div style={{ display:"flex", flexDirection:"column", gap:6, maxHeight:360, overflowY:"auto", marginBottom:12 }}>
                {games.map((g) => {
                  const key = `${g.store}:${g.app_name}`;
                  return (
                    <div key={key} style={{ display:"flex", alignItems:"center", gap:10,
                      background:"var(--bg-2)", border:"1px solid var(--border)", borderRadius:"var(--r-md)", padding:"8px 12px" }}>
                      <div style={{ flex:1, minWidth:0 }}>
                        <div style={{ fontWeight:700, fontSize:13, color:"var(--text-0)" }}>
                          {g.title} <span style={{ ...mono(), marginLeft:6 }}>{STORE_LABEL[g.store] ?? g.store}</span>
                        </div>
                        <div style={{ ...mono(g.exe ? "var(--text-3)" : "var(--amber)"), overflow:"hidden", textOverflow:"ellipsis", whiteSpace:"nowrap" }}>
                          {g.exe ? g.exe : "No exe listed by Heroic, I'll look for one in the folder"}
                          {g.prefix_reusable ? " · keeps Heroic's prefix" : " · fresh prefix"}
                        </div>
                      </div>
                      {g.in_library
                        ? <span style={mono("var(--lime)")}>IN LIBRARY</span>
                        : <button className="btn btn--primary btn--sm" disabled={!!busy} onClick={() => add(g)}>
                            {busy === key ? "Adding…" : "＋ Add"}
                          </button>}
                    </div>
                  );
                })}
              </div>}

        {err && <p style={{ color:"var(--coral)", fontSize:12, marginBottom:12 }}>{err}</p>}
        <div className="modal__footer">
          <button type="button" className="btn btn--ghost" onClick={onClose}>Close</button>
        </div>
      </div>
    </div>
  );
}
