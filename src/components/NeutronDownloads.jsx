// components/NeutronDownloads.jsx — install Mythix Neutron builds from GitHub releases
import React, { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../tauri.js";

const label = {
  fontFamily:"var(--font-mono)",fontSize:10,fontWeight:700,letterSpacing:"0.12em",
  color:"var(--text-3)",textTransform:"uppercase",marginBottom:12,
};
const mono = (color = "var(--text-3)") => ({ fontFamily:"var(--font-mono)",fontSize:10,color });

function formatSize(bytes) {
  if (!bytes) return "";
  const mb = bytes / 1048576;
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${Math.round(mb)} MB`;
}

export default function NeutronDownloads({ onInstalled }) {
  const [builds, setBuilds]     = useState([]);
  const [loading, setLoading]   = useState(true);
  const [error, setError]       = useState(null);
  const [busy, setBusy]         = useState(null);   // asset being installed
  const [progress, setProgress] = useState(null);
  const [dest, setDest]         = useState("");

  async function reload() {
    setLoading(true); setError(null);
    try {
      const [list, dir] = await Promise.all([api.listNeutronBuilds(), api.neutronInstallDir()]);
      setBuilds(list); setDest(dir);
    } catch (e) {
      setError(String(e));
    } finally { setLoading(false); }
  }

  useEffect(() => {
    reload();
    const un = listen("neutron:progress", (ev) => setProgress(ev.payload));
    return () => { un.then((f) => f()); };
  }, []);

  async function install(build) {
    setBusy(build.asset); setProgress(null); setError(null);
    try {
      await api.installNeutronBuild(build);
      await reload();
      onInstalled?.();
    } catch (e) {
      setError(String(e));
    } finally { setBusy(null); }
  }

  return (
    <div>
      <div style={{display:"flex",alignItems:"center",marginBottom:12}}>
        <div style={{...label,marginBottom:0}}>Neutron downloads</div>
        <div style={{flex:1}}/>
        <button className="btn btn--secondary btn--sm" onClick={reload} disabled={loading || !!busy}>↻ Check</button>
      </div>
      {dest && <div style={{...mono(),marginBottom:8}}>Installs into {dest}</div>}

      {loading
        ? <div style={mono()}>Checking for builds…</div>
        : builds.length === 0 && !error
          ? <div style={{padding:16,background:"var(--bg-2)",border:"1px solid var(--border)",borderRadius:"var(--r-lg)",color:"var(--text-3)",fontSize:13}}>
              No Neutron builds have been published yet.
            </div>
          : <div style={{display:"flex",flexDirection:"column",gap:8}}>
              {builds.map((b) => {
                const installed = !!b.installed_path;
                const mine = busy === b.asset;
                const p = mine && progress && progress.asset === b.asset ? progress : null;
                return (
                  <div key={b.asset} style={{
                    background:"var(--bg-2)",border:"1px solid var(--border)",
                    borderLeft: installed ? "3px solid var(--neutron)" : "3px solid var(--border)",
                    borderRadius:"var(--r-lg)",padding:"12px 16px",
                  }}>
                    <div style={{display:"flex",alignItems:"center",gap:12}}>
                      <div style={{flex:1,minWidth:0}}>
                        <div style={{fontFamily:"var(--font-display)",fontWeight:700,fontSize:14,color:"var(--text-0)",marginBottom:3}}>
                          {b.build_name}{b.prerelease && <span style={{...mono("var(--amber)"),marginLeft:8}}>PRE-RELEASE</span>}
                        </div>
                        <div style={mono()}>
                          {b.title}{b.published_at && ` · ${b.published_at.slice(0, 10)}`}{b.size ? ` · ${formatSize(b.size)}` : ""}
                          {!b.checksum_url && <span style={{color:"var(--amber)"}}> · no checksum</span>}
                        </div>
                      </div>
                      {installed
                        ? <span style={mono("var(--neutron)")}>INSTALLED</span>
                        : <button className="btn btn--primary btn--sm" disabled={!!busy} onClick={() => install(b)}>
                            {mine ? "Installing…" : "↓ Install"}
                          </button>}
                    </div>
                    {p && (
                      <div style={{marginTop:10}}>
                        <div style={{height:4,background:"var(--bg-4)",borderRadius:2,overflow:"hidden",position:"relative"}}>
                          {p.percent < 0
                            ? <div style={{position:"absolute",height:"100%",width:"35%",background:"var(--neutron)",borderRadius:2,animation:"indeterminate 1.4s ease infinite"}}/>
                            : <div style={{height:"100%",width:`${p.percent}%`,background:"var(--neutron)",borderRadius:2,transition:"width 0.3s ease"}}/>}
                        </div>
                        {p.detail && <div style={{...mono(),marginTop:4}}>{p.detail}</div>}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>}

      {error && <div style={{fontFamily:"var(--font-mono)",fontSize:11,color:"var(--coral)",padding:"8px 12px",background:"rgba(255,95,95,0.08)",border:"1px solid rgba(255,95,95,0.2)",borderRadius:"var(--r-md)",marginTop:8}}>{error}</div>}
    </div>
  );
}
