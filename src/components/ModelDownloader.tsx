import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { downloadModel, listModels, WhisperModelInfo } from "../lib/tauri";
import { useLanguage } from "../LanguageContext";

type Props = {
  onReady: (selectedModelId: string) => void;
};

type ProgressPayload = {
  model_id: string;
  downloaded: number;
  total: number;
  percent: number;
};

export function ModelDownloader({ onReady }: Props) {
  const { t } = useLanguage();
  const [models, setModels] = useState<WhisperModelInfo[]>([]);
  const [selectedId, setSelectedId] = useState<string>("small");
  const [progress, setProgress] = useState(0);
  const [status, setStatus] = useState<"idle" | "downloading" | "done" | "error">("idle");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listModels().then(setModels).catch(() => {});
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen<ProgressPayload>("model-download-progress", (event) => {
      if (event.payload.model_id === selectedId) {
        setProgress(event.payload.percent);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [selectedId]);

  async function handleDownload() {
    setStatus("downloading");
    setProgress(0);
    setError(null);
    try {
      await downloadModel(selectedId);
      setStatus("done");
      setProgress(100);
      setTimeout(() => onReady(selectedId), 700);
    } catch (e: any) {
      setStatus("error");
      setError(e?.message ?? String(e));
    }
  }

  return (
    <div
    style={{
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      justifyContent: "center",
      height: "100vh",
      gap: 16,
      padding: 32,
      textAlign: "center",
    }}
    >
    <h1 style={{ margin: 0 }}>{t("modelTitle")}</h1>
    <p style={{ color: "var(--text-dim)", maxWidth: 520 }}>{t("modelDescription")}</p>

    {models.length > 0 && (
      <select
      className="btn"
      value={selectedId}
      disabled={status === "downloading"}
      onChange={(e) => setSelectedId(e.target.value)}
      >
      {models.map((m) => (
        <option key={m.id} value={m.id}>
        {m.name} (~{m.approx_size_mb} MB)
        </option>
      ))}
      </select>
    )}

    {(status === "idle" || status === "error") && (
      <button className="btn btn--primary" onClick={handleDownload}>
      {t("modelDownload")}
      </button>
    )}

    {status === "downloading" && (
      <div style={{ width: "100%", maxWidth: 400 }}>
      <div className="progress__bar">
      <div className="progress__fill" style={{ width: `${progress}%` }} />
      </div>
      <div style={{ fontSize: 12, color: "var(--text-dim)", marginTop: 8 }}>
      {t("modelDownloading")} {progress}%
      </div>
      </div>
    )}

    {status === "done" && <div style={{ color: "var(--success)" }}>{t("modelDone")}</div>}

    {error && <div className="error">⚠ {error}</div>}
    </div>
  );
}
